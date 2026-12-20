use crate::{
    normalizer2::{form::type_of, yes_no::permissive, Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue},
};

impl Normalizer2 {
    /// `not` of a subschema. The negation of everything is nothing and the
    /// negation of nothing is everything. The negation of a bare type is the
    /// other types, written out. Around any other value, a constant, or an
    /// exclusive `oneOf` of those, the node is a normalized leaf: every such
    /// subschema leaves out some instance, so the negation is satisfiable.
    /// Around a combinator it waits.
    pub(super) fn simplify2_not(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        sub: &SchemaRef,
    ) -> Simplify2State {
        let progress = |details: SchemaletDetails| Simplify2State::Progress {
            node: Schemalet::new(details, metadata.clone()),
            referenced: Vec::new(),
        };
        let (_, schemalet) = self.resolve(sub);
        match &schemalet.details {
            SchemaletDetails::Anything => progress(SchemaletDetails::Nothing),
            SchemaletDetails::Nothing => progress(SchemaletDetails::Anything),

            // Integer is the exception to the bare-type rule: its complement
            // includes numbers that are not integers, which have no form of
            // their own, so `Not(integer)` stays as it is.
            SchemaletDetails::Value(value)
                if permissive(value) && !matches!(value, SchemaletValue::Integer(_)) =>
            {
                let referenced = complement(value)
                    .into_iter()
                    .map(|other| {
                        let name = type_of(&SchemaletDetails::Value(other.clone()))
                            .expect("a value has a type")
                            .variant_name()
                            .to_lowercase();
                        let other_ref = SchemaRef::Child(Box::new(schema_ref.clone()), name);
                        (
                            other_ref,
                            Schemalet::from_details(SchemaletDetails::Value(other)),
                        )
                    })
                    .collect::<Vec<_>>();
                let members = referenced.iter().map(|(r, _)| r.clone()).collect();
                Simplify2State::Progress {
                    node: Schemalet::new(
                        SchemaletDetails::ExclusiveOneOf(members),
                        metadata.clone(),
                    ),
                    referenced,
                }
            }

            SchemaletDetails::Constant(_) | SchemaletDetails::Value(_) => Simplify2State::Done,
            SchemaletDetails::ExclusiveOneOf(members)
                if members.iter().all(|m| self.is_leaf(m)) =>
            {
                Simplify2State::Done
            }
            _ => Simplify2State::Stuck,
        }
    }

    /// Whether a node resolves to a constant or a value.
    fn is_leaf(&self, schema_ref: &SchemaRef) -> bool {
        let (_, schemalet) = self.resolve(schema_ref);
        matches!(
            schemalet.details,
            SchemaletDetails::Constant(_) | SchemaletDetails::Value(_)
        )
    }
}

/// Every bare value form of a type other than the given one. Number covers
/// integer, so the list has number and no integer.
fn complement(value: &SchemaletValue) -> Vec<SchemaletValue> {
    [
        SchemaletValue::Null,
        SchemaletValue::Boolean,
        SchemaletValue::String(Default::default()),
        SchemaletValue::Number(Default::default()),
        SchemaletValue::Array(Default::default()),
        SchemaletValue::Object(Default::default()),
    ]
    .into_iter()
    .filter(|other| std::mem::discriminant(other) != std::mem::discriminant(value))
    .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        normalizer2::{
            test_util::{
                any_of, anything, constant, graph, id, integer, nothing, reference, string, xor,
            },
            Normalizer2, Simplify2State,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata},
    };

    fn simplify(normalizer: &Normalizer2, sub: &str) -> Simplify2State {
        normalizer.simplify2_not(&id("not"), &SchemaletMetadata::default(), &id(sub))
    }

    #[test]
    fn not_anything_is_nothing() {
        let normalizer = graph([("a", anything())], &[]);
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, "a") else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::Nothing));
    }

    #[test]
    fn not_nothing_is_anything() {
        let normalizer = graph([("n", nothing())], &[]);
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, "n") else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::Anything));
    }

    #[test]
    fn not_of_a_leaf_is_done() {
        let normalizer = graph(
            [
                ("s", string().pattern("^a")),
                ("c", constant(json!(1))),
                ("r", reference("s")),
                ("e", xor(&["c", "s"])),
                ("i", integer()),
            ],
            &[],
        );
        for sub in ["s", "c", "r", "e", "i"] {
            assert!(
                matches!(simplify(&normalizer, sub), Simplify2State::Done),
                "{sub}"
            );
        }
    }

    #[test]
    fn not_of_a_bare_type_is_the_other_types() {
        let normalizer = graph([("s", string())], &[]);
        let Simplify2State::Progress { node, referenced } = simplify(&normalizer, "s") else {
            panic!("expected progress");
        };
        let names = referenced
            .iter()
            .map(|(r, _)| match r {
                SchemaRef::Child(_, name) => name.as_str(),
                _ => panic!("expected a child ref"),
            })
            .collect::<Vec<_>>();
        assert_eq!(names, ["null", "boolean", "number", "array", "object"]);
        assert!(matches!(node.details, SchemaletDetails::ExclusiveOneOf(m) if m.len() == 5));
    }

    #[test]
    fn not_of_a_combinator_waits() {
        let normalizer = graph([("s", string()), ("u", any_of(&["s"]))], &[]);
        assert!(matches!(simplify(&normalizer, "u"), Simplify2State::Stuck));
    }
}
