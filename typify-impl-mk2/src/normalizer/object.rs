use crate::{
    normalizer::{Normalizer, Outcome, Satisfiable},
    schemalet::{SchemaRef, SchemaletDetails, SchemaletValueObject},
};

impl Normalizer {
    // TODO 12/29/2026
    // This is pretty broken right now. In particular we don't handle
    // patternProperties and we need to consider it not just for required
    // fields that have no entry in the properties map, but also for any
    // property that might also intersect with a pattern (for which we'd want
    // to have some sort of merged schemalet). We should probably add a "raw
    // object" input variant.
    pub(super) fn simplify_object(
        &self,
        _schema_ref: &SchemaRef,
        object: &SchemaletValueObject,
    ) -> Outcome {
        // Check properties for satisfiability.
        let required = object
            .required
            .iter()
            .map(|name| {
                // TODO 12/29/2026
                // We should be checking pattern_properties.
                match object
                    .properties
                    .get(name)
                    .or(object.additional_properties.as_ref())
                {
                    Some(schema_ref) => self.get_satisfiable(schema_ref),
                    None => Satisfiable::Yes,
                }
            })
            .collect::<Vec<_>>();

        // If any required property is unsatisfiable, the object is
        // unsatisfiable.
        if required.iter().any(Satisfiable::is_no) {
            return Outcome::progress(SchemaletDetails::Nothing);
        }

        if required.iter().all(Satisfiable::is_yes) {
            Outcome::Done
        } else {
            Outcome::Stuck
        }
    }
}
