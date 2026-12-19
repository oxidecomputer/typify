use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

impl Normalizer2 {
    pub(super) fn simplify2_all_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
        unevaluated_properties: Option<&SchemaRef>,
        unevaluated_items: Option<&SchemaRef>,
    ) -> Simplify2State {
        // If any subschema is unsatisfiable, then the entire allOf is
        // unsatisfiable.
        if subs.iter().any(|sub| self.get_satisfiable(sub).is_no()) {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // TODO 12/16/2026
        // This should resolve the type through indirection rather than just
        // checking the node itself.
        let new_subs = subs
            .iter()
            .filter(|sub| !matches!(self.graph.get(sub).details, SchemaletDetails::Anything))
            .cloned()
            .collect::<Vec<_>>();

        // If everything was Anything that this node becomes Anything.
        if new_subs.is_empty() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Anything, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // Filter out any subschemas that are "Anything" since they don't
        // contribute to the allOf.
        if new_subs.len() < subs.len() {
            return Simplify2State::Progress {
                node: Schemalet::new(
                    SchemaletDetails::AllOf {
                        subs: new_subs,
                        unevaluated_properties: unevaluated_properties.cloned(),
                        unevaluated_items: unevaluated_items.cloned(),
                    },
                    metadata.clone(),
                ),
                referenced: Vec::new(),
            };
        }

        println!("allOf stuck");
        println!("  subschemas: {:?}", subs);
        println!();
        Simplify2State::Stuck
    }
}
