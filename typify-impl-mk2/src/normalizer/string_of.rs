use crate::{
    normalizer::{Normalizer, Outcome},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue},
};

impl Normalizer {
    pub(super) fn simplify_string_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Outcome {
        // Just turn this into al allOf with a synthetic string node and the
        // target node.
        let string_ref = SchemaRef::Child(Box::new(schema_ref.clone()), "string".to_string());
        let string = Schemalet::from_details(SchemaletDetails::Value(SchemaletValue::String(
            Default::default(),
        )));
        Outcome::Progress {
            node: Schemalet::new(
                SchemaletDetails::all_of(vec![string_ref.clone(), target.clone()]),
                metadata.clone(),
            ),
            referenced: vec![(string_ref, string)],
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer::{
            test_util::{graph, id, string},
            Outcome,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata, SchemaletValue},
    };

    #[test]
    fn string_of_becomes_an_all_of_with_a_string() {
        let normalizer = graph([("t", string().pattern("^a"))], &[]);
        let Outcome::Progress { node, referenced } =
            normalizer.simplify_string_of(&id("names"), &SchemaletMetadata::default(), &id("t"))
        else {
            panic!("expected progress");
        };
        let string_ref = SchemaRef::Child(Box::new(id("names")), "string".to_string());
        assert!(matches!(
            &node.details,
            SchemaletDetails::AllOf { subs, .. } if *subs == [string_ref.clone(), id("t")]
        ));
        assert!(matches!(
            referenced.as_slice(),
            [(r, s)] if *r == string_ref
                && matches!(&s.details, SchemaletDetails::Value(SchemaletValue::String(v)) if v.pattern.is_empty())
        ));
    }
}
