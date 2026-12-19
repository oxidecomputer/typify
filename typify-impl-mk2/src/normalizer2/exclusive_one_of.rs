use crate::{
    normalizer2::{Normalizer2, Observation, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

/// We already know that each subschema is independent. The only situation
/// in which we can simplify is if there are "Nothing" schemas embedded in
/// there. Or if we're able to winnow it down to a single case.
///
/// We'll know that there is no possible additional simplification that
/// could be performed on this node once all its children report that they
/// affirmatively are satisfiable.
impl Normalizer2 {
    pub(super) fn simplify2_exclusive_one_of(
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
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer2::{Normalizer2, Observation, Simplify2State},
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata},
    };

    fn id(name: &str) -> SchemaRef {
        SchemaRef::Id(name.to_string())
    }

    /// A graph with the named members and an `xor` node over all of them.
    fn graph<'a>(
        members: impl IntoIterator<Item = (&'a str, SchemaletDetails)>,
        satisfiable: &[&str],
    ) -> Normalizer2 {
        let members = members.into_iter().collect::<Vec<_>>();
        let xor = SchemaletDetails::ExclusiveOneOf(members.iter().map(|(m, _)| id(m)).collect());
        Normalizer2::test_graph(members.into_iter().chain([("xor", xor)]), satisfiable)
    }

    fn simplify(normalizer: &Normalizer2, members: &[&str]) -> Simplify2State {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        normalizer.simplify2_exclusive_one_of(&id("xor"), &SchemaletMetadata::default(), &subs)
    }

    #[test]
    fn unsatisfiable_member_is_removed() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Anything),
                ("b", SchemaletDetails::Nothing),
            ],
            &["a"],
        );
        let Simplify2State::Progress { node, referenced } = simplify(&normalizer, &["a", "b"])
        else {
            panic!("expected progress");
        };
        assert!(referenced.is_empty());
        assert!(matches!(
            &node.details,
            SchemaletDetails::ExclusiveOneOf(members) if *members == [id("a")]
        ));
    }

    #[test]
    fn no_satisfiable_member_is_nothing() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Nothing),
                ("b", SchemaletDetails::Nothing),
            ],
            &[],
        );
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, &["a", "b"]) else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::Nothing));
    }

    #[test]
    fn all_members_satisfiable_is_done() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Anything),
                ("b", SchemaletDetails::Anything),
            ],
            &["a", "b"],
        );
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Simplify2State::Done
        ));
    }

    #[test]
    fn one_satisfiable_member_makes_the_xor_satisfiable() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Anything),
                ("b", SchemaletDetails::Anything),
            ],
            &["a"],
        );
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Simplify2State::Observation { observations } if observations == [Observation::Satisfiable]
        ));
    }

    #[test]
    fn a_recorded_fact_is_not_emitted_again() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Anything),
                ("b", SchemaletDetails::Anything),
            ],
            &["a", "xor"],
        );
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Simplify2State::Stuck
        ));
    }

    #[test]
    fn unknown_members_are_stuck() {
        let normalizer = graph(
            [
                ("a", SchemaletDetails::Anything),
                ("b", SchemaletDetails::Anything),
            ],
            &[],
        );
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Simplify2State::Stuck
        ));
    }
}
