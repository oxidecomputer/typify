use crate::{
    normalizer2::{Normalizer2, Satisfiable, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValueObject},
};

impl Normalizer2 {
    /// An object is unsatisfiable only when a required property is. Optional
    /// properties never change the object's form: a property whose schema is
    /// unsatisfiable can never be present, and the property stays as the
    /// record of that. The object is done once every required property is
    /// known to be satisfiable.
    pub(super) fn simplify2_object(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        object: &SchemaletValueObject,
    ) -> Simplify2State {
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
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        if required.iter().all(Satisfiable::is_yes) {
            Simplify2State::Done
        } else {
            Simplify2State::Stuck
        }
    }
}
