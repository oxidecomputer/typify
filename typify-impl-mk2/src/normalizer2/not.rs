use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

impl Normalizer2 {
    /// `not` of a subschema. The negation of everything is nothing and the
    /// negation of nothing is everything. Around a value, a constant, or an
    /// exclusive `oneOf` of those, the node is a normalized leaf: every such
    /// subschema leaves out some instance, so the negation is satisfiable.
    /// Around a combinator it waits.
    pub(super) fn simplify2_not(
        &self,
        _schema_ref: &SchemaRef,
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        normalizer2::{
            test_util::{any_of, anything, constant, graph, id, nothing, reference, string, xor},
            Normalizer2, Simplify2State,
        },
        schemalet::{SchemaletDetails, SchemaletMetadata},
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
                ("s", string()),
                ("c", constant(json!(1))),
                ("r", reference("s")),
                ("e", xor(&["c", "s"])),
            ],
            &[],
        );
        for sub in ["s", "c", "r", "e"] {
            assert!(
                matches!(simplify(&normalizer, sub), Simplify2State::Done),
                "{sub}"
            );
        }
    }

    #[test]
    fn not_of_a_combinator_waits() {
        let normalizer = graph([("s", string()), ("u", any_of(&["s"]))], &[]);
        assert!(matches!(simplify(&normalizer, "u"), Simplify2State::Stuck));
    }
}
