use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

impl Normalizer2 {
    pub(super) fn simplify2_any_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        if subs.is_empty() {
            todo!("nothing");
        }

        let new_subs = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        // If every subschema is unsatisfiable, so is this node.
        if new_subs.is_empty() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // If we filtered out one or more subschemas as not satisfiable, then
        // we can simplify this node a bit.
        if new_subs.len() < subs.len() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::AnyOf(new_subs), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // If there's only a single subschema, we can simplify to a wrapper.
        if subs.len() == 1 {
            todo!("need a note");
        }

        println!("anyOf stuck");
        Simplify2State::Stuck
    }
}
