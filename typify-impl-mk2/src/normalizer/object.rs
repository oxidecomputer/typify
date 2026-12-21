use crate::{
    normalizer::{Normalizer, Outcome, Satisfiable},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValueObject},
};

impl Normalizer {
    /// An object is unsatisfiable only when a required property is. Optional
    /// properties never change the object's form: a property whose schema is
    /// unsatisfiable can never be present, and the property stays as the
    /// record of that. The object is done once every required property is
    /// known to be satisfiable.
    pub(super) fn simplify_object(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        object: &SchemaletValueObject,
    ) -> Outcome {
        // A required name with no entry in `properties` is governed by
        // `additionalProperties`; with neither, any value is permitted.
        // `patternProperties` is not consulted.
        let required = object
            .required
            .iter()
            .map(|name| {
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
            return Outcome::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        if required.iter().all(Satisfiable::is_yes) {
            Outcome::Done
        } else {
            Outcome::Stuck
        }
    }
}
