use crate::{
    normalizer::{Normalizer, Observation, Outcome},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

/// We already know that each subschema is independent. The only situation
/// in which we can simplify is if there are "Nothing" schemas embedded in
/// there. Or if we're able to winnow it down to a single case.
///
/// We'll know that there is no possible additional simplification that
/// could be performed on this node once all its children report that they
/// affirmatively are satisfiable.
impl Normalizer {
    pub(super) fn simplify_exclusive_one_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Outcome {
        let progress = |details: SchemaletDetails| Outcome::Progress {
            node: Schemalet::new(details, metadata.clone()),
            referenced: Vec::new(),
        };

        // Eliminate unsatisfiable members.
        let members = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        match members.as_slice() {
            [] => progress(SchemaletDetails::Nothing),
            [only] => progress(SchemaletDetails::Wrapper(only.clone())),
            _ if members.len() < subs.len() => progress(SchemaletDetails::ExclusiveOneOf(members)),
            _ if members.iter().all(|sub| self.get_satisfiable(sub).is_yes()) => Outcome::Done,
            _ if members.iter().any(|sub| self.get_satisfiable(sub).is_yes())
                && self.get_satisfiable(schema_ref).is_unknown() =>
            {
                // If *any* member is satisfiable then we know that this node
                // is satisfiable (which we only state if we haven't already).
                Outcome::Observation {
                    observations: vec![Observation::Satisfiable],
                }
            }
            _ => Outcome::Stuck,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer::{
            test_util::{anything, array, graph, id, nothing, object, xor},
            Normalizer, Observation, Outcome,
        },
        schemalet::{SchemaletDetails, SchemaletMetadata},
    };

    /// A graph with the named members and an `xor` node over all of them.
    fn xor_graph<'a>(
        members: impl IntoIterator<Item = (&'a str, SchemaletDetails)>,
        satisfiable: &[&str],
    ) -> Normalizer {
        let members = members.into_iter().collect::<Vec<_>>();
        let names = members.iter().map(|(m, _)| *m).collect::<Vec<_>>();
        graph(
            members.into_iter().chain([("xor", xor(&names))]),
            satisfiable,
        )
    }

    fn simplify(normalizer: &Normalizer, members: &[&str]) -> Outcome {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        normalizer.simplify_exclusive_one_of(&id("xor"), &SchemaletMetadata::default(), &subs)
    }

    #[test]
    fn unsatisfiable_member_is_removed() {
        let normalizer = xor_graph(
            [("a", array()), ("b", nothing()), ("c", object())],
            &["a", "c"],
        );
        let Outcome::Progress { node, referenced } = simplify(&normalizer, &["a", "b", "c"]) else {
            panic!("expected progress");
        };
        println!("node: {:?}", node);
        assert!(referenced.is_empty());
        assert!(matches!(
            &node.details,
            SchemaletDetails::ExclusiveOneOf(members) if *members == [id("a"), id("c")]
        ));
    }

    #[test]
    fn no_satisfiable_member_is_nothing() {
        let normalizer = xor_graph([("a", nothing()), ("b", nothing())], &[]);
        let Outcome::Progress { node, .. } = simplify(&normalizer, &["a", "b"]) else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::Nothing));
    }

    #[test]
    fn all_members_satisfiable_is_done() {
        let normalizer = xor_graph([("a", anything()), ("b", anything())], &["a", "b"]);
        assert!(matches!(simplify(&normalizer, &["a", "b"]), Outcome::Done));
    }

    #[test]
    fn one_satisfiable_member_makes_the_xor_satisfiable() {
        let normalizer = xor_graph([("a", anything()), ("b", anything())], &["a"]);
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Outcome::Observation { observations } if observations == [Observation::Satisfiable]
        ));
    }

    #[test]
    fn a_recorded_fact_is_not_emitted_again() {
        let normalizer = xor_graph([("a", anything()), ("b", anything())], &["a", "xor"]);
        assert!(matches!(simplify(&normalizer, &["a", "b"]), Outcome::Stuck));
    }

    #[test]
    fn unknown_members_are_stuck() {
        let normalizer = xor_graph([("a", anything()), ("b", anything())], &[]);
        assert!(matches!(simplify(&normalizer, &["a", "b"]), Outcome::Stuck));
    }
}
