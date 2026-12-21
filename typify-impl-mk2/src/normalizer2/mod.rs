//! The second normalizer. The design is in README.md beside this file.

mod all_of;
mod any_of;
mod array;
mod debug;
mod exclusive_one_of;
mod form;
mod not;
mod object;
mod one_of;
mod string_of;
#[cfg(test)]
mod test_util;
mod yes_no;

use std::collections::{BTreeMap, BTreeSet};

use log::debug;

use crate::{
    bundler::Bundle,
    normalizer::SchemaletGraph,
    schemalet::{
        CanonicalSchemalet, CanonicalSchemaletDetails, SchemaRef, Schemalet, SchemaletDetails,
        SchemaletMetadata, SchemaletValue, SchemaletValueArray, SchemaletValueObject,
    },
    typify::Result,
};

#[derive(Debug, Default, Clone)]
pub struct Normalizer2 {
    graph: SchemaletGraph,
    observations: BTreeMap<SchemaRef, Vec<Observation>>,
}

impl Normalizer2 {
    pub(crate) fn add(&mut self, bundle: &Bundle, id: impl AsRef<str>) -> Result<SchemaRef> {
        let id = id.as_ref();

        // Add the schemalets from the bundle...
        let root_ref = self.graph.add_nodes(bundle, id)?;

        Ok(root_ref)
    }

    /// The canonical graph as JSON Schema, for the test harness, which
    /// reads it before conversion. A clone runs the loop so this one stays
    /// as it is.
    pub(crate) fn canonical_output(&self) -> String {
        let canonical = self
            .clone()
            .into_normalized_graph()
            .expect("normalization fails");
        serde_json::to_string_pretty(&debug::canonical_to_json_schema(&canonical)).unwrap()
    }

    pub(crate) fn into_normalized_graph(
        mut self,
    ) -> anyhow::Result<BTreeMap<SchemaRef, CanonicalSchemalet>> {
        let mut next = self.graph.nodes.keys().cloned().collect::<Vec<_>>();
        loop {
            // Make simplifying passes until nothing changes. The result is
            // the set of nodes that are not yet fully simplified.
            next = self.easy_passes(next);

            // If there's nothing left, then we're done.
            if next.is_empty() {
                return Ok(self.into_canonical_graph());
            }

            // Take the first "hard" transformation of the graph that can be
            // applied. If none can, then we've failed to make the graph
            // conform to the termination criteria.
            if !self.hard_step(&mut next) {
                break;
            }
        }

        println!();
        println!("done with");
        println!();

        println!(
            "{}",
            serde_json::to_string_pretty(&self.to_json_schema_graph()).unwrap()
        );

        println!("next:");
        for schema_ref in next {
            let schemalet = self.graph.get(&schema_ref);
            println!(
                "  {}: {}",
                schema_ref,
                serde_json::to_string_pretty(&self.to_json_schema(&schema_ref, schemalet)).unwrap()
            );
        }
        todo!()
    }

    /// The finished graph as canonical schemalets.
    ///
    /// Synthetic nodes that are unreachable are omitted; synthetic nodes that
    /// reduce to a simple wrapper are elided. The walk starts from input
    /// (non-synthetic nodes) and descends into its children.
    fn into_canonical_graph(self) -> BTreeMap<SchemaRef, CanonicalSchemalet> {
        let mut targets = BTreeMap::new();
        let mut target = |schema_ref: &SchemaRef| self.collapse_target(schema_ref, &mut targets);

        let mut out = BTreeMap::new();
        let mut wip = self
            .graph
            .nodes
            .keys()
            .filter(|schema_ref| !schema_ref.is_synthetic())
            .cloned()
            .collect::<Vec<_>>();
        while let Some(schema_ref) = wip.pop() {
            if out.contains_key(&schema_ref) {
                continue;
            }
            let Schemalet { metadata, details } = self.graph.get(&schema_ref);

            // Every child goes through the collapse, and is visited next.
            let mut child = |child_ref: &SchemaRef| {
                let child_ref = target(child_ref);
                wip.push(child_ref.clone());
                child_ref
            };

            let details = match details {
                SchemaletDetails::Anything => CanonicalSchemaletDetails::Anything,
                SchemaletDetails::Nothing => CanonicalSchemaletDetails::Nothing,

                SchemaletDetails::OneOf(_)
                | SchemaletDetails::AnyOf(_)
                | SchemaletDetails::AllOf { .. }
                | SchemaletDetails::IfThen(_, _)
                | SchemaletDetails::IfThenElse(_, _, _)
                | SchemaletDetails::RawRef(_)
                | SchemaletDetails::RawDynamicRef(_)
                | SchemaletDetails::StringOf(_)
                | SchemaletDetails::YesNo { .. } => unreachable!(),

                // TODO 12/20/2026
                // This needs a destination
                SchemaletDetails::Not(_) => CanonicalSchemaletDetails::Anything,

                SchemaletDetails::Constant(value) => {
                    CanonicalSchemaletDetails::Constant(value.clone())
                }
                SchemaletDetails::Value(value) => CanonicalSchemaletDetails::Value(match value {
                    SchemaletValue::Boolean => SchemaletValue::Boolean,
                    SchemaletValue::Null => SchemaletValue::Null,
                    SchemaletValue::String(s) => SchemaletValue::String(s.clone()),
                    SchemaletValue::Integer(i) => SchemaletValue::Integer(i.clone()),
                    SchemaletValue::Number(n) => SchemaletValue::Number(n.clone()),
                    SchemaletValue::Array(a) => SchemaletValue::Array(SchemaletValueArray {
                        items: a.items.as_ref().map(&mut child),
                        prefix_items: a
                            .prefix_items
                            .as_ref()
                            .map(|items| items.iter().map(&mut child).collect()),
                        ..a.clone()
                    }),
                    SchemaletValue::Object(o) => SchemaletValue::Object(SchemaletValueObject {
                        properties: o
                            .properties
                            .iter()
                            .map(|(name, r)| (name.clone(), child(r)))
                            .collect(),
                        required: o.required.clone(),
                        additional_properties: o.additional_properties.as_ref().map(&mut child),
                        property_names: o.property_names.as_ref().map(&mut child),
                        pattern_properties: o
                            .pattern_properties
                            .as_ref()
                            .map(|p| p.iter().map(|(k, r)| (k.clone(), child(r))).collect()),
                    }),
                }),
                SchemaletDetails::ExclusiveOneOf(subschemas) => {
                    assert!(subschemas.len() > 1);
                    CanonicalSchemaletDetails::ExclusiveOneOf {
                        subschemas: subschemas.iter().map(&mut child).collect(),
                    }
                }
                SchemaletDetails::ResolvedRef(target_ref)
                | SchemaletDetails::ResolvedDynamicRef(target_ref) => {
                    CanonicalSchemaletDetails::Reference(child(target_ref))
                }
                SchemaletDetails::Wrapper(target_ref) => {
                    CanonicalSchemaletDetails::Note(child(target_ref))
                }
            };
            out.insert(
                schema_ref,
                CanonicalSchemalet {
                    metadata: metadata.clone(),
                    details,
                },
            );
        }

        out
    }

    /// Where a reference ends up once the scaffolding is collapsed: through
    /// every synthetic wrapper and synthetic one-member exclusive `oneOf`
    /// that has no metadata, to the first node that is neither.
    fn collapse_target(
        &self,
        schema_ref: &SchemaRef,
        targets: &mut BTreeMap<SchemaRef, SchemaRef>,
    ) -> SchemaRef {
        if let Some(target) = targets.get(schema_ref) {
            return target.clone();
        }
        let mut current = schema_ref.clone();
        loop {
            let schemalet = self.graph.get(&current);
            let next = match &schemalet.details {
                SchemaletDetails::Wrapper(target)
                    if current.is_synthetic() && schemalet.metadata.is_empty() =>
                {
                    target
                }
                // SchemaletDetails::ExclusiveOneOf(members)
                //     if current.is_synthetic()
                //         && schemalet.metadata.is_empty()
                //         && members.len() == 1 =>
                // {
                //     &members[0]
                // }
                _ => break,
            };
            if *next == current {
                break;
            }
            current = next.clone();
        }
        targets.insert(schema_ref.clone(), current.clone());
        current
    }

    /// Easy passes over `wip` until a pass changes nothing. Returns the
    /// nodes that are not done.
    fn easy_passes(&mut self, mut next: Vec<SchemaRef>) -> Vec<SchemaRef> {
        let mut pass = 0;
        loop {
            let mut changed = false;
            pass += 1;
            println!();
            println!("simplifying... pass {pass}");
            println!();

            // TODO 6/16/2026
            // As with the first version, we're just going to look at every
            // node every time. I need to think through termination conditions.
            // TODO 12/11/2026
            // We'll be able to get smarter here. As we modify a node, we can
            // update incoming edges to notify them that they might be able
            // to simplify.
            let mut wip = next;
            next = Vec::new();

            for schema_ref in wip.drain(..) {
                let schemalet = self.graph.get(&schema_ref);

                println!("simplifying {}", schema_ref);
                let result = self.simplify2(&schema_ref, schemalet);
                println!("  result: {:?}", result);
                changed |= self.apply(schema_ref, result, &mut next);
            }
            if !changed {
                return next;
            }
        }
    }

    /// Applies the hard outcome of the first node in `next` that has one.
    /// Returns whether any node did.
    fn hard_step(&mut self, next: &mut Vec<SchemaRef>) -> bool {
        let Some(index) = next.iter().position(|schema_ref| {
            !matches!(
                self.simplify2_hard(schema_ref, self.graph.get(schema_ref)),
                Simplify2State::Stuck
            )
        }) else {
            return false;
        };
        let schema_ref = next.remove(index);
        println!("hard step on {}", schema_ref);
        let result = self.simplify2_hard(&schema_ref, self.graph.get(&schema_ref));
        println!("  result: {:?}", result);
        self.apply(schema_ref, result, next);
        true
    }

    /// The hard rewrites: the ones whose output size depends on how far the
    /// easy rewrites have already shrunk the graph. Only the combinators
    /// have one. Forms that finish on their first easy visit never reach a
    /// hard step, and forms the schema layer and `add_nodes` eliminate are
    /// never in the graph.
    fn simplify2_hard(&self, schema_ref: &SchemaRef, schemalet: &Schemalet) -> Simplify2State {
        let metadata = &schemalet.metadata;
        match &schemalet.details {
            SchemaletDetails::AnyOf(subs) => self.expand2_any_of(schema_ref, metadata, subs),
            SchemaletDetails::OneOf(subs) => self.expand2_one_of(schema_ref, metadata, subs),
            // TODO distribution and merging move here when they prove costly
            SchemaletDetails::AllOf { .. } => Simplify2State::Stuck,

            // Waiting on another node's fact or form; nothing about them is
            // costly.
            SchemaletDetails::Value(_)
            | SchemaletDetails::ExclusiveOneOf(_)
            | SchemaletDetails::YesNo { .. }
            | SchemaletDetails::StringOf(_)
            | SchemaletDetails::Not(_)
            | SchemaletDetails::ResolvedRef(_)
            | SchemaletDetails::ResolvedDynamicRef(_)
            | SchemaletDetails::Wrapper(_) => Simplify2State::Stuck,

            // Done on the first easy visit.
            SchemaletDetails::Anything
            | SchemaletDetails::Nothing
            | SchemaletDetails::Constant(_) => {
                unreachable!("{schema_ref} is done after its first easy visit: {metadata:?}")
            }

            // Resolved by add_nodes or dropped by the schema layer.
            SchemaletDetails::RawRef(_)
            | SchemaletDetails::RawDynamicRef(_)
            | SchemaletDetails::IfThen(..)
            | SchemaletDetails::IfThenElse(..) => {
                unreachable!("{schema_ref} is never in the graph: {metadata:?}")
            }
        }
    }

    /// Applies one node's outcome to the graph and the facts table. Returns
    /// whether anything changed. The node goes back onto `next` unless it
    /// is done; new nodes go there too.
    fn apply(
        &mut self,
        schema_ref: SchemaRef,
        result: Simplify2State,
        next: &mut Vec<SchemaRef>,
    ) -> bool {
        match result {
            Simplify2State::Stuck => {
                next.push(schema_ref);
                false
            }
            Simplify2State::Progress { node, referenced } => {
                next.push(schema_ref.clone());
                next.extend(referenced.iter().map(|(r, _)| r.clone()));

                self.graph.nodes.insert(schema_ref, node);
                self.graph.nodes.extend(referenced);
                true
            }
            Simplify2State::Done => {
                // Done implies Satisfiable, except for Nothing, whose form
                // already says the opposite.
                if matches!(
                    self.graph.get(&schema_ref).details,
                    SchemaletDetails::Nothing
                ) {
                    return false;
                }
                self.observe(schema_ref, Observation::Satisfiable)
            }
            Simplify2State::Observation { observations } => {
                let mut changed = false;
                for observation in observations {
                    changed |= self.observe(schema_ref.clone(), observation);
                }
                next.push(schema_ref);
                changed
            }
        }
    }

    /// Records a fact about a node. Returns whether it is new.
    fn observe(&mut self, schema_ref: SchemaRef, observation: Observation) -> bool {
        let entry = self.observations.entry(schema_ref).or_default();
        if entry.contains(&observation) {
            false
        } else {
            entry.push(observation);
            true
        }
    }

    fn simplify2(&self, schema_ref: &SchemaRef, schemalet: &Schemalet) -> Simplify2State {
        let metadata = &schemalet.metadata;
        match &schemalet.details {
            SchemaletDetails::Anything => Simplify2State::Done,
            SchemaletDetails::Nothing => Simplify2State::Done,

            SchemaletDetails::OneOf(subs) => self.simplify2_one_of(schema_ref, metadata, subs),
            SchemaletDetails::AnyOf(subs) => self.simplify2_any_of(schema_ref, metadata, subs),
            SchemaletDetails::AllOf {
                subs,
                unevaluated_properties,
                unevaluated_items,
            } => self.simplify2_all_of(
                schema_ref,
                metadata,
                subs,
                unevaluated_properties.as_ref(),
                unevaluated_items.as_ref(),
            ),
            SchemaletDetails::Not(sub) => self.simplify2_not(schema_ref, metadata, sub),
            SchemaletDetails::IfThen(if_sub, then_sub) => {
                self.simplify2_if_then(schema_ref, metadata, if_sub, then_sub)
            }
            SchemaletDetails::IfThenElse(if_sub, then_sub, else_sub) => {
                self.simplify2_if_then_else(schema_ref, metadata, if_sub, then_sub, else_sub)
            }
            SchemaletDetails::RawRef(target) => {
                self.simplify2_raw_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::RawDynamicRef(target) => {
                self.simplify2_raw_dynamic_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::Constant(value) => {
                self.simplify2_constant(schema_ref, metadata, value)
            }
            SchemaletDetails::Value(schemalet_value) => {
                self.simplify2_value(schema_ref, metadata, schemalet_value)
            }
            SchemaletDetails::ExclusiveOneOf(subs) => {
                self.simplify2_exclusive_one_of(schema_ref, metadata, subs)
            }
            SchemaletDetails::ResolvedRef(target) => {
                self.simplify2_resolved_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::ResolvedDynamicRef(target) => {
                self.simplify2_resolved_dynamic_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::YesNo { yes, no } => {
                self.simplify2_yes_no(schema_ref, metadata, yes, no)
            }
            SchemaletDetails::StringOf(sub) => self.simplify2_string_of(schema_ref, metadata, sub),
            SchemaletDetails::Wrapper(target) => {
                self.simplify2_wrapper(schema_ref, metadata, target)
            }
        }
    }

    fn simplify2_if_then(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_if_then_else(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
        else_sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_raw_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &str,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_raw_dynamic_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &str,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_constant(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        value: &serde_json::Value,
    ) -> Simplify2State {
        println!(
            "simplifying constant: {}",
            serde_json::to_string_pretty(value).unwrap()
        );
        Simplify2State::Done
    }

    fn simplify2_resolved_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Simplify2State::Done
    }

    /// A wrapper means what its target means, so it follows the target:
    /// unsatisfiable when the target is, done once the target is known to
    /// be satisfiable.
    fn simplify2_wrapper(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        match self.get_satisfiable(target) {
            Satisfiable::No => Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            },
            Satisfiable::Yes => Simplify2State::Done,
            Satisfiable::Unknown => Simplify2State::Stuck,
        }
    }

    fn simplify2_resolved_dynamic_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Simplify2State::Done
    }

    fn simplify2_value(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        schemalet_value: &SchemaletValue,
    ) -> Simplify2State {
        match schemalet_value {
            SchemaletValue::Array(array) => self.simplify2_array(schema_ref, metadata, array),
            SchemaletValue::Object(object) => self.simplify2_object(schema_ref, metadata, object),

            // TODO 12/16/2026
            // Need to look for contraditions = Never
            SchemaletValue::Boolean
            | SchemaletValue::String(_)
            | SchemaletValue::Integer(_)
            | SchemaletValue::Number(_)
            | SchemaletValue::Null => Simplify2State::Done,
        }
    }

    /// The node at the end of a chain of indirections, with its ref. Follows
    /// `ResolvedRef`, `ResolvedDynamicRef`, and `Wrapper`. The result is one
    /// of those only when the chain is a cycle, in which case it is the node
    /// where the chain first repeats; a caller reading form treats that as
    /// unknown. The metadata on the nodes passed over is dropped by design: a
    /// caller reading form wants the target's keywords, and the policy pass
    /// reads metadata from the graph.
    fn resolve<'a>(&'a self, schema_ref: &'a SchemaRef) -> (&'a SchemaRef, &'a Schemalet) {
        let mut seen = BTreeSet::new();
        let mut current = schema_ref;
        loop {
            let schemalet = self.graph.get(current);
            let target = match &schemalet.details {
                SchemaletDetails::ResolvedRef(target)
                | SchemaletDetails::ResolvedDynamicRef(target)
                | SchemaletDetails::Wrapper(target) => target,
                _ => return (current, schemalet),
            };
            if !seen.insert(current) {
                return (current, schemalet);
            }
            current = target;
        }
    }

    fn get_satisfiable(&self, schema_ref: &SchemaRef) -> Satisfiable {
        if let Schemalet {
            details: SchemaletDetails::Nothing,
            ..
        } = self.graph.get(schema_ref)
        {
            return Satisfiable::No;
        }

        self.observations
            .get(schema_ref)
            .map(|obs| {
                if obs.contains(&Observation::Satisfiable) {
                    Satisfiable::Yes
                } else {
                    Satisfiable::Unknown
                }
            })
            .unwrap_or(Satisfiable::Unknown)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Satisfiable {
    Yes,
    No,
    Unknown,
}

impl Satisfiable {
    fn is_yes(&self) -> bool {
        matches!(self, Satisfiable::Yes)
    }

    fn is_no(&self) -> bool {
        matches!(self, Satisfiable::No)
    }

    fn is_unknown(&self) -> bool {
        matches!(self, Satisfiable::Unknown)
    }
}

#[derive(Debug, Clone)]
enum Simplify2State {
    /// No progress was possible.
    Stuck,
    /// Final form
    Done,
    Progress {
        node: Schemalet,
        referenced: Vec<(SchemaRef, Schemalet)>,
    },
    Observation {
        observations: Vec<Observation>,
    },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Observation {
    Satisfiable,
}

#[cfg(test)]
mod tests {
    use super::test_util::{
        anything, constant, dynamic_reference, graph, id, reference, string, wrapper, xor,
    };
    use crate::schemalet::{SchemaRef, SchemaletDetails};

    #[test]
    fn resolve_follows_references_and_wrappers() {
        let normalizer = graph(
            [
                ("a", reference("b")),
                ("b", wrapper("c")),
                ("c", dynamic_reference("d")),
                ("d", anything()),
            ],
            &[],
        );
        let a = id("a");
        let (schema_ref, schemalet) = normalizer.resolve(&a);
        assert_eq!(*schema_ref, id("d"));
        assert!(matches!(schemalet.details, SchemaletDetails::Anything));
    }

    #[test]
    fn the_canonical_graph_collapses_synthetic_scaffolding() {
        use crate::schemalet::{CanonicalSchemaletDetails, Schemalet, SchemaletDetails};

        // An author's xor over two synthetic branches, each a wrapper with
        // no metadata, around a string and around a constant. Both collapse,
        // and a Nothing leftover nobody references is left out.
        let mut normalizer = graph(
            [
                ("root", xor(&["ignored"])),
                ("s", string()),
                ("c", constant(serde_json::json!(null))),
                ("ignored", anything()),
            ],
            &[],
        );
        let branch_s = SchemaRef::YesNo {
            yes: Box::new(id("s")),
            no: vec![id("c")],
        };
        let branch_c = SchemaRef::Merge(vec![id("c")]);
        let dead = SchemaRef::Merge(vec![id("s"), id("c")]);
        normalizer.graph.nodes.insert(
            id("root"),
            Schemalet::from_details(SchemaletDetails::ExclusiveOneOf(vec![
                branch_s.clone(),
                branch_c.clone(),
            ])),
        );
        normalizer.graph.nodes.insert(
            branch_s.clone(),
            Schemalet::from_details(SchemaletDetails::Wrapper(id("s"))),
        );
        normalizer.graph.nodes.insert(
            branch_c.clone(),
            Schemalet::from_details(SchemaletDetails::Wrapper(id("c"))),
        );
        normalizer.graph.nodes.insert(
            dead.clone(),
            Schemalet::from_details(SchemaletDetails::Nothing),
        );

        let canonical = normalizer.into_canonical_graph();
        assert!(matches!(
            &canonical[&id("root")].details,
            CanonicalSchemaletDetails::ExclusiveOneOf { subschemas, .. }
                if *subschemas == [id("s"), id("c")]
        ));
        assert!(!canonical.contains_key(&branch_s));
        assert!(!canonical.contains_key(&branch_c));
        assert!(!canonical.contains_key(&dead));
        assert!(canonical.contains_key(&id("s")));
        assert!(canonical.contains_key(&id("c")));
        // An author's node stays even when nothing points at it.
        assert!(canonical.contains_key(&id("ignored")));
    }

    #[test]
    fn resolve_stops_where_a_cycle_repeats() {
        let normalizer = graph([("a", reference("b")), ("b", reference("a"))], &[]);
        let a = id("a");
        let (schema_ref, schemalet) = normalizer.resolve(&a);
        assert_eq!(*schema_ref, a);
        assert!(matches!(
            schemalet.details,
            SchemaletDetails::ResolvedRef(_)
        ));
    }
}
