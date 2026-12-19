//! The second normalizer. The design is in README.md beside this file.

mod all_of;
mod any_of;
mod array;
mod object;
mod one_of;

use std::collections::BTreeMap;

use log::debug;

use crate::{
    bundler::Bundle,
    normalizer::SchemaletGraph,
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue},
    typify::Result,
};

#[derive(Debug, Default)]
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

    pub(crate) fn to_normalized_graph(&mut self) {
        let mut pass = 0;
        let mut next = self.graph.nodes.keys().cloned().collect::<Vec<_>>();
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
                match result {
                    Simplify2State::Stuck => {
                        next.push(schema_ref.clone());
                    }
                    Simplify2State::Progress { node, referenced } => {
                        next.push(schema_ref.clone());
                        next.extend(referenced.iter().map(|(r, _)| r.clone()));

                        changed = true;
                        self.graph.nodes.insert(schema_ref.clone(), node);
                        self.graph.nodes.extend(referenced);
                    }
                    Simplify2State::Done => {
                        // Done implies Satisfiable
                        let entry = self.observations.entry(schema_ref.clone()).or_default();
                        if !entry.contains(&Observation::Satisfiable) {
                            entry.push(Observation::Satisfiable);
                            changed = true;
                        }
                    }
                    Simplify2State::Observation { observations } => {
                        let entry = self.observations.entry(schema_ref.clone()).or_default();
                        for obs in observations {
                            if !entry.contains(&obs) {
                                entry.push(obs);
                                changed = true;
                            }
                        }

                        next.push(schema_ref.clone());
                    }
                }
            }
            if !changed {
                break;
            }
        }

        println!("done with");
        for schema_ref in next {
            let schemalet = self.graph.get(&schema_ref);
            println!("  {}: {:?}", schema_ref, schemalet.details);
        }
        todo!()
    }

    fn simplify2(&self, schema_ref: &SchemaRef, schemalet: &Schemalet) -> Simplify2State {
        let metadata = &schemalet.metadata;
        match &schemalet.details {
            SchemaletDetails::Anything => Simplify2State::Done,
            SchemaletDetails::Nothing => Simplify2State::Done,

            SchemaletDetails::OneOf(subs) => self.simplify2_one_of(schema_ref, metadata, subs),
            SchemaletDetails::AnyOf(subs) => self.simplify2_any_of(schema_ref, metadata, subs),
            SchemaletDetails::AllOf(subs) => self.simplify2_all_of(schema_ref, metadata, subs),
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
            SchemaletDetails::Wrapper(schema_ref) => todo!(),
        }
    }

    fn simplify2_not(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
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

    /// We already know that each subschema is independent. The only situation
    /// in which we can simplify is if there are "Nothing" schemas embedded in
    /// there. Or if we're able to winnow it down to a single case.
    ///
    /// We'll know that there is no possible additional simplification that
    /// could be performed on this node once all its children report that they
    /// affirmatively are satisfiable.
    fn simplify2_exclusive_one_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        // Eliminate unsatisfiable members.
        let members = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        // Every member is unsatisfiable.
        if members.is_empty() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // Drop the members that are unsatisfiable.
        if members.len() < subs.len() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::ExclusiveOneOf(members), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        if members.iter().all(|sub| self.get_satisfiable(sub).is_yes()) {
            // If every member is satisfiable, we're done.
            Simplify2State::Done
        } else if members.iter().any(|sub| self.get_satisfiable(sub).is_yes())
            && self.get_satisfiable(schema_ref).is_unknown()
        {
            // If *any* member is satisfiable then we know that this node
            // is satisfiable (which we only state if we haven't already).
            Simplify2State::Observation {
                observations: vec![Observation::Satisfiable],
            }
        } else {
            Simplify2State::Stuck
        }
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

    fn simplify2_yes_no(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        yes: &SchemaRef,
        no: &[SchemaRef],
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_string_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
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
