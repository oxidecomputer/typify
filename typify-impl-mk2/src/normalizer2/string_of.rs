use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue},
};

impl Normalizer2 {
    pub(super) fn simplify2_string_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        // Just turn this into al allOf with a synthetic string node and the
        // target node.
        let string_ref = SchemaRef::Child(Box::new(schema_ref.clone()), "string".to_string());
        let string = Schemalet::from_details(SchemaletDetails::Value(SchemaletValue::String(
            Default::default(),
        )));
        Simplify2State::Progress {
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
        normalizer2::{
            test_util::{graph, id, string},
            Simplify2State,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata, SchemaletValue},
    };

    #[test]
    fn string_of_becomes_an_all_of_with_a_string() {
        let normalizer = graph([("t", string().pattern("^a"))], &[]);
        let Simplify2State::Progress { node, referenced } =
            normalizer.simplify2_string_of(&id("names"), &SchemaletMetadata::default(), &id("t"))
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
