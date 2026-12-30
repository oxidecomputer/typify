//! Transform the Schemalet IR graph to its normalized form.
//!
//! ## Normalized form
//!
//! The Normalized form is a subset of what Schemalet represents:
//! - Anything
//! - Nothing
//! - Constant
//! - Value (object, array, number, string, boolean)
//! - ExclusiveOneOf
//! - A reference (ResolvedRef or ResolvedDynamicRef)
//! - Wrapper
//!
//! Everything else is eliminated via transformations described below.
//!
//! Note that a "Wrapper" is an indirection that may include additional
//! metadata, but doesn't change the constraints of the referenced node.
//!
//! While it for two schemas with the same effective constraints to have
//! multiple representations under the (ostensibly) normalized form, every
//! effort is taken to eliminate those redundancies. (Some such redundancies
//! may be unavoidable or impractical to avoid e.g. due to complex regex
//! patterns; others may be due to bugs or shortcomings that we can address.)
//!
//! ### Constant folding
//!
//! A node that represents a single value is a Constant. We attempt to fold
//! constants. Consider the following input schemas and the constants they
//! represent.
//!
//! ```json
//! {
//!   "type": "object",
//!   "properties": {
//!     "a": { "const": 42 },
//!     "b": { "const": "hello" }
//!   },
//!   "required": ["a", "b"],
//!   "additionalProperties": false
//! }
//! ```
//! Folds to the constant `{ "a": 42, "b": "hello" }`
//!
//! ```json
//! {
//!   "type": "array",
//!   "items": { "const": 42 },
//!   "minItems": 1,
//!   "maxItems": 1
//! }
//! ```
//! Folds to the constant `[42]`
//!
//! ```json
//! {
//!   "type": "integer",
//!   "minimum": 42,
//!   "maximum": 42
//! }
//! ```
//! Folds to the constant `42`
//!
//! ```json
//! {
//!   "type": "string",
//!   "maxLength": 0
//! }
//! ```
//! Folds to the constant `""`
//!
//! Constant folding is its own pass, run once every node has reached a stable
//! form. Whereas other transformations don't need to wait for child nodes to
//! stabilize, constant folding reads the form of children.
//!
//! ### Synthetic nodes collapse
//!
//! During input and transformation, the IR may include nodes named with
//! synthetic identifiers i.e. *not* those that correspond to a JSON path in
//! the input. Those synthetic nodes appear in the final **only** if it adds
//! new information; in particular, Wrapper nodes with synthetic identifiers
//! are eliminated.
//!
//! Normalization does this in an clean-up pass. Whereas the other
//! transformations modify only the node under consideration, the clean-up pass
//! modifies referring nodes (i.e. the parents).
//!
//! ### Preserving structure vs. uniqueness
//!
//! Normalization preserves salient structures and this may lead to effectively
//! equivalent schemas with multiple representations. This is intentional! The
//! eventual goal of normalization is type rendering; retaining these
//! structures allows us to interpret the intent of the input schemas. For
//! example, `additionalProperties: true` and absent confer the same
//! constraints, but imply different intent i.e. "I'm interested in the
//! additional, unexpressed properties" vs. "Other properties are permitted but
//! irrelevant".
//!
//! ## Transformation
//!
//! The primary normalization pass transforms nodes in-place. It loops over
//! candidate nodes until all reach a stable, normal form (success) or no
//! progress can be made (failure).
//!
//! There are two types of transformation:
//! - easy, involving local, straightforward transformations that retain or
//!   reduce the size of the graph
//! - hard, involving more complex, potentially non-local transformations that
//!   may expand the graph
//!
//! We attempt to apply easy transformation until no further progress is
//! possible; then we attempt a single hard transformation. If no progress can
//! be made, then the normalization fails (though we expect this to be the
//! result of a bug or condition that is not yet properly handled).
//!
//! A transformation never requires a child node to be in its final, normalized
//! form. Instead, it may inspect properties of a child node such as whether it
//! is known to be unsatisfiable (the Never variant) or satisfiable, or if it
//! is known to be of a subset of data types. Transformations preserve meaning.

mod all_of;
mod any_of;
mod array;
mod debug;
mod exclusive_one_of;
mod form;
mod graph;
mod not;
mod object;
mod one_of;
mod string_of;
#[cfg(test)]
mod test_util;
mod yes_no;

use std::collections::{BTreeMap, BTreeSet};

use graph::SchemaletGraph;

use crate::{
    bundler::Bundle,
    schemalet::{
        self, CanonicalSchemalet, CanonicalSchemaletDetails, SchemaRef, Schemalet,
        SchemaletDetails, SchemaletMetadata, SchemaletValue, SchemaletValueArray,
        SchemaletValueObject,
    },
    typify::Result,
};

#[derive(Debug, Default, Clone)]
pub struct Normalizer {
    graph: SchemaletGraph,

    /// Notes made about particular nodes.
    observations: BTreeMap<SchemaRef, Vec<Observation>>,
}

impl Normalizer {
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
        let canonical = self.clone().normalize().expect("normalization fails");
        serde_json::to_string_pretty(&debug::canonical_to_json_schema(&canonical)).unwrap()
    }

    pub(crate) fn normalize(mut self) -> anyhow::Result<BTreeMap<SchemaRef, CanonicalSchemalet>> {
        self.transform()?;

        Ok(self.finalize())
    }

    /// Main normalization transformation.
    fn transform(&mut self) -> anyhow::Result<()> {
        let mut next = self.graph.nodes.keys().cloned().collect::<Vec<_>>();
        loop {
            // Make simplifying passes until nothing changes. The result is
            // the set of nodes that are not yet fully simplified.
            self.easy_passes(&mut next);

            // If there's nothing left unsimplified, then we're done.
            if next.is_empty() {
                return Ok(());
            }

            // Take the first "hard" transformation of the graph that can be
            // applied. If none can, then we've failed to make the graph
            // conform to the termination criteria.
            if self.hard_step(&mut next).is_err() {
                break;
            }
        }

        println!();
        println!("no progress was possible");
        println!();

        println!("current graph state:");
        println!(
            "{}",
            serde_json::to_string_pretty(&self.to_json_schema_graph()).unwrap()
        );

        println!("unsimplified nodes:");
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
    // TODO 12/27/2026
    // I think this function is doing too much and might be easier to
    // understand if it were more limited; perhaps when we do constant folding
    // would be a good time to consider breaking it up.
    fn finalize(self) -> BTreeMap<SchemaRef, CanonicalSchemalet> {
        let mut collapsed = BTreeMap::new();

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
                let child_ref = self.collapse_target(child_ref, &mut collapsed);
                wip.push(child_ref.clone());
                child_ref
            };

            let details = match details {
                SchemaletDetails::Anything => CanonicalSchemaletDetails::Anything,
                SchemaletDetails::Nothing => CanonicalSchemaletDetails::Nothing,

                // Eliminated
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

    /// Produce a canonical SchemaRef for the given target.
    ///
    /// Schemalets may reduce down to a mere Wrapper, meaning that this node
    /// takes on the shape of the target node. This can have value for nodes
    /// named in the input. In some cases, normalization creates synthetic
    /// nodes to represent transformed Schemalets; when these synthetic nodes
    /// end up reducing to a Wrapper, we eliminate them from the graph by
    /// returning from here the node that they reference. This retains
    /// synthetic nodes that produce new constructions while eliminating those
    /// that are artifacts of the normalization process.
    ///
    /// We memoize these in `collapsed` to avoid repeating work.
    fn collapse_target(
        &self,
        target: &SchemaRef,
        collapsed: &mut BTreeMap<SchemaRef, SchemaRef>,
    ) -> SchemaRef {
        if let Some(found) = collapsed.get(target) {
            return found.clone();
        }
        let mut current = target.clone();
        loop {
            let schemalet = self.graph.get(&current);
            let next = match &schemalet.details {
                SchemaletDetails::Wrapper(inner) if current.is_synthetic() => {
                    // Metadata comes from the input; we shouldn't have it on
                    // synthetic nodes.
                    assert!(
                        schemalet.metadata.is_empty(),
                        "synthetic node {current} has metadata",
                    );
                    inner
                }
                _ => break,
            };
            if *next == current {
                break;
            }
            current = next.clone();
        }
        collapsed.insert(target.clone(), current.clone());
        current
    }

    /// Easy passes over `next` until a pass changes nothing, leaving in it
    /// the nodes that are not done.
    fn easy_passes(&mut self, next: &mut Vec<SchemaRef>) {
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
            for schema_ref in std::mem::take(next) {
                let Schemalet { metadata, details } = self.graph.get(&schema_ref);

                println!("simplifying {}", schema_ref);
                let result = self.simplify(&schema_ref, details);
                println!("  result: {:?}", result);
                let metadata = metadata.clone();
                changed |= self.apply(schema_ref, metadata, result, next);
            }
            if !changed {
                return;
            }
        }
    }

    /// Applies the hard outcome of the first node in `next` that has one.
    fn hard_step(&mut self, next: &mut Vec<SchemaRef>) -> anyhow::Result<()> {
        for ii in 0..next.len() {
            let schema_ref = &next[ii];
            let Schemalet { metadata, details } = self.graph.get(schema_ref);
            match self.simplify_hard(schema_ref, details) {
                Outcome::Stuck => continue,
                result => {
                    println!("took hard step on {}", schema_ref);
                    println!("  result: {:?}", result);
                    let schema_ref = next.swap_remove(ii);
                    self.apply(schema_ref, metadata.clone(), result, next);
                    return Ok(());
                }
            }
        }

        Err(anyhow::anyhow!("no hard step found"))
    }

    /// The hard rewrites: the ones whose output size depends on how far the
    /// easy rewrites have already shrunk the graph. Only the combinators
    /// have one. Forms that finish on their first easy visit never reach a
    /// hard step, and forms the schema layer and `add_nodes` eliminate are
    /// never in the graph.
    fn simplify_hard(&self, schema_ref: &SchemaRef, details: &SchemaletDetails) -> Outcome {
        match details {
            SchemaletDetails::AnyOf(subs) => self.expand_any_of(subs),
            SchemaletDetails::OneOf(subs) => self.expand_one_of(schema_ref, subs),
            // TODO distribution and merging move here when they prove costly
            SchemaletDetails::AllOf { .. } => Outcome::Stuck,

            // Waiting on another node's fact or form; nothing about them is
            // costly.
            SchemaletDetails::Value(_)
            | SchemaletDetails::ExclusiveOneOf(_)
            | SchemaletDetails::YesNo { .. }
            | SchemaletDetails::StringOf(_)
            | SchemaletDetails::Not(_)
            | SchemaletDetails::ResolvedRef(_)
            | SchemaletDetails::ResolvedDynamicRef(_)
            | SchemaletDetails::Wrapper(_) => Outcome::Stuck,

            // Done on the first easy visit.
            SchemaletDetails::Anything
            | SchemaletDetails::Nothing
            | SchemaletDetails::Constant(_) => {
                unreachable!("{schema_ref} is done after its first easy visit")
            }

            // Resolved by add_nodes or dropped by the schema layer.
            SchemaletDetails::RawRef(_)
            | SchemaletDetails::RawDynamicRef(_)
            | SchemaletDetails::IfThen(..)
            | SchemaletDetails::IfThenElse(..) => {
                unreachable!("{schema_ref} is never in the graph")
            }
        }
    }

    /// Applies one node's outcome to the graph and the facts table. Returns
    /// whether anything changed. The node goes back onto `next` unless it
    /// is done; new nodes are appended as well.
    fn apply(
        &mut self,
        schema_ref: SchemaRef,
        metadata: SchemaletMetadata,
        result: Outcome,
        next: &mut Vec<SchemaRef>,
    ) -> bool {
        match result {
            Outcome::Stuck => {
                next.push(schema_ref);
                false
            }
            Outcome::Progress {
                details,
                referenced,
            } => {
                next.push(schema_ref.clone());
                next.extend(referenced.iter().map(|(r, _)| r.clone()));

                self.graph
                    .nodes
                    .insert(schema_ref, Schemalet::new(details, metadata));
                self.graph.nodes.extend(referenced);
                true
            }
            Outcome::Done => {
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
            Outcome::Observation { observations } => {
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

    fn simplify(&self, schema_ref: &SchemaRef, details: &SchemaletDetails) -> Outcome {
        match details {
            SchemaletDetails::Anything => Outcome::Done,
            SchemaletDetails::Nothing => Outcome::Done,

            SchemaletDetails::OneOf(subs) => self.simplify_one_of(subs),
            SchemaletDetails::AnyOf(subs) => self.simplify_any_of(subs),
            SchemaletDetails::AllOf {
                subs,
                unevaluated_properties,
                unevaluated_items,
            } => self.simplify_all_of(
                subs,
                unevaluated_properties.as_ref(),
                unevaluated_items.as_ref(),
            ),
            SchemaletDetails::Not(sub) => self.simplify_not(schema_ref, sub),
            SchemaletDetails::IfThen(if_sub, then_sub) => {
                self.simplify_if_then(schema_ref, if_sub, then_sub)
            }
            SchemaletDetails::IfThenElse(if_sub, then_sub, else_sub) => {
                self.simplify_if_then_else(schema_ref, if_sub, then_sub, else_sub)
            }
            SchemaletDetails::RawRef(target) => self.simplify_raw_ref(schema_ref, target),
            SchemaletDetails::RawDynamicRef(target) => {
                self.simplify_raw_dynamic_ref(schema_ref, target)
            }
            SchemaletDetails::Constant(value) => self.simplify_constant(value),
            SchemaletDetails::Value(schemalet_value) => {
                self.simplify_value(schema_ref, schemalet_value)
            }
            SchemaletDetails::ExclusiveOneOf(subs) => {
                self.simplify_exclusive_one_of(schema_ref, subs)
            }
            SchemaletDetails::ResolvedRef(target) => self.simplify_resolved_ref(target),
            SchemaletDetails::ResolvedDynamicRef(target) => {
                self.simplify_resolved_dynamic_ref(target)
            }
            SchemaletDetails::YesNo { yes, no } => self.simplify_yes_no(schema_ref, yes, no),
            SchemaletDetails::StringOf(sub) => self.simplify_string_of(schema_ref, sub),
            SchemaletDetails::Wrapper(target) => self.simplify_wrapper(target),
        }
    }

    fn simplify_if_then(
        &self,
        schema_ref: &SchemaRef,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
    ) -> Outcome {
        todo!()
    }

    fn simplify_if_then_else(
        &self,
        schema_ref: &SchemaRef,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
        else_sub: &SchemaRef,
    ) -> Outcome {
        todo!()
    }

    fn simplify_raw_ref(&self, schema_ref: &SchemaRef, target: &str) -> Outcome {
        todo!()
    }

    fn simplify_raw_dynamic_ref(&self, schema_ref: &SchemaRef, target: &str) -> Outcome {
        todo!()
    }

    fn simplify_constant(&self, value: &serde_json::Value) -> Outcome {
        println!(
            "simplifying constant: {}",
            serde_json::to_string_pretty(value).unwrap()
        );
        Outcome::Done
    }

    fn simplify_resolved_ref(&self, target: &SchemaRef) -> Outcome {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Outcome::Done
    }

    /// A wrapper means what its target means, so it follows the target:
    /// unsatisfiable when the target is, done once the target is known to
    /// be satisfiable.
    fn simplify_wrapper(&self, target: &SchemaRef) -> Outcome {
        match self.get_satisfiable(target) {
            Satisfiable::No => Outcome::progress(SchemaletDetails::Nothing),
            Satisfiable::Yes => Outcome::Done,
            Satisfiable::Unknown => Outcome::Stuck,
        }
    }

    fn simplify_resolved_dynamic_ref(&self, target: &SchemaRef) -> Outcome {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Outcome::Done
    }

    fn simplify_value(&self, schema_ref: &SchemaRef, schemalet_value: &SchemaletValue) -> Outcome {
        match schemalet_value {
            SchemaletValue::Array(array) => self.simplify_array(schema_ref, array),
            SchemaletValue::Object(object) => self.simplify_object(schema_ref, object),

            // TODO 12/16/2026
            // Need to look for contraditions = Never
            SchemaletValue::Boolean
            | SchemaletValue::String(_)
            | SchemaletValue::Integer(_)
            | SchemaletValue::Number(_)
            | SchemaletValue::Null => Outcome::Done,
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

    /// AnyOf, OneOf, and ExclusiveOneOf apply over a collection of subschemas.
    /// For each, an unsatisfiable subschema has no effect so can be removed.
    /// If none are left, this results in Never; if one is left, we can reduce
    /// it to a simple Wrapper; and if more are left we can turn this into a
    /// simpler form (i.e. by omitting that schema).
    fn without_unsatisfiable(
        &self,
        subs: &[SchemaRef],
        form: impl FnOnce(Vec<SchemaRef>) -> SchemaletDetails,
    ) -> Option<SchemaletDetails> {
        let members = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();
        match members.as_slice() {
            // No member to satisfy.
            [] => Some(SchemaletDetails::Nothing),
            // One member means what it means.
            [only] => Some(SchemaletDetails::Wrapper(only.clone())),
            _ if members.len() < subs.len() => Some(form(members)),
            _ => None,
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
pub(crate) enum Outcome {
    /// No progress was possible.
    Stuck,
    /// Final form
    Done,
    /// The node's new details, and new nodes it refers to. The loop holds
    /// the node's metadata and puts it back.
    Progress {
        details: SchemaletDetails,
        referenced: Vec<(SchemaRef, Schemalet)>,
    },
    Observation {
        observations: Vec<Observation>,
    },
}

impl Outcome {
    /// Progress that rewrites the node alone.
    fn progress(details: SchemaletDetails) -> Self {
        Outcome::Progress {
            details,
            referenced: Vec::new(),
        }
    }

    fn unsatisfiable() -> Self {
        Outcome::progress(SchemaletDetails::Nothing)
    }

    fn constant(value: serde_json::Value) -> Self {
        Outcome::progress(SchemaletDetails::Constant(value))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Observation {
    Satisfiable,
}

/// Defer merging two schemas by creating a new AllOf node.
pub(super) fn defer_merge(
    a: &SchemaRef,
    b: &SchemaRef,
    referenced: &mut Vec<(SchemaRef, Schemalet)>,
) -> SchemaRef {
    let refs = vec![a.clone(), b.clone()];
    let merge_ref = SchemaRef::Merge(refs.clone());
    referenced.push((
        merge_ref.clone(),
        Schemalet::from_details(SchemaletDetails::all_of(refs)),
    ));
    merge_ref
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
    fn a_rewrite_keeps_the_node_metadata() {
        use crate::schemalet::{SchemaletDetails, SchemaletMetadata};

        let mut normalizer = graph([("a", string())], &[]);
        let metadata = SchemaletMetadata {
            title: Some("A".to_string()),
            ..Default::default()
        };
        let mut next = Vec::new();
        normalizer.apply(
            id("a"),
            metadata,
            super::Outcome::progress(SchemaletDetails::Nothing),
            &mut next,
        );
        let node = normalizer.graph.get(&id("a"));
        assert!(matches!(node.details, SchemaletDetails::Nothing));
        assert_eq!(node.metadata.title.as_deref(), Some("A"));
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

        let canonical = normalizer.finalize();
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
