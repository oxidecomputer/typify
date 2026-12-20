use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

impl Normalizer2 {
    /// A `oneOf` accepts an instance that is valid against exactly one of its
    /// members, not none and not more than one. A member known to be
    /// unsatisfiable is removed. When no two members have a type in common, no
    /// instance can be valid against two of them, so we convert this into a
    /// `ExclusiveOneOf`.
    pub(super) fn simplify2_one_of(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        let progress = |details: SchemaletDetails| Simplify2State::Progress {
            node: Schemalet::new(details, metadata.clone()),
            referenced: Vec::new(),
        };

        let members = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        match members.as_slice() {
            [] => progress(SchemaletDetails::Nothing),
            [only] => progress(SchemaletDetails::Wrapper(only.clone())),
            _ if members.len() < subs.len() => progress(SchemaletDetails::OneOf(members)),
            _ if pairwise(&members, |a, b| self.disjoint(a, b)) => {
                progress(SchemaletDetails::ExclusiveOneOf(members))
            }
            _ => Simplify2State::Stuck,
        }
    }

    /// The hard rewrite. Each member becomes one branch: instances valid
    /// against that member and against none of the others. Unlike `anyOf`,
    /// there is no branch for two or more members, since `oneOf` rejects an
    /// instance valid against two.
    pub(super) fn expand2_one_of(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        // A member that is itself a combinator expands first.
        let waiting = subs.iter().any(|sub| {
            let (_, schemalet) = self.resolve(sub);
            matches!(
                schemalet.details,
                SchemaletDetails::AnyOf(_)
                    | SchemaletDetails::OneOf(_)
                    | SchemaletDetails::AllOf { .. }
            )
        });
        if waiting {
            return Simplify2State::Stuck;
        }

        let mut referenced = Vec::new();
        let members = subs
            .iter()
            .enumerate()
            .map(|(ii, yes)| {
                let no = subs
                    .iter()
                    .enumerate()
                    .filter(|(jj, _)| *jj != ii)
                    .map(|(_, sub)| sub.clone())
                    .collect::<Vec<_>>();
                let branch_ref = SchemaRef::YesNo {
                    yes: Box::new(yes.clone()),
                    no: no.clone(),
                };
                referenced.push((
                    branch_ref.clone(),
                    Schemalet::from_details(SchemaletDetails::YesNo {
                        yes: yes.clone(),
                        no,
                    }),
                ));
                branch_ref
            })
            .collect();

        Simplify2State::Progress {
            node: Schemalet::new(SchemaletDetails::ExclusiveOneOf(members), metadata.clone()),
            referenced,
        }
    }
}

/// Whether the predicate holds for every pair of distinct items.
fn pairwise<T>(items: &[T], mut holds: impl FnMut(&T, &T) -> bool) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(ii, a)| items[ii + 1..].iter().all(|b| holds(a, b)))
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer2::{
            test_util::{any_of, array, graph, id, nothing, string},
            Normalizer2, Simplify2State,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata},
    };

    fn subs(members: &[&str]) -> Vec<SchemaRef> {
        members.iter().map(|m| id(m)).collect()
    }

    fn simplify(normalizer: &Normalizer2, members: &[&str]) -> Simplify2State {
        normalizer.simplify2_one_of(&id("one"), &SchemaletMetadata::default(), &subs(members))
    }

    fn expand(normalizer: &Normalizer2, members: &[&str]) -> Simplify2State {
        normalizer.expand2_one_of(&id("one"), &SchemaletMetadata::default(), &subs(members))
    }

    #[test]
    fn unsatisfiable_members_leave() {
        let normalizer = graph([("a", string()), ("b", nothing()), ("c", string())], &[]);
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, &["a", "b", "c"]) else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::OneOf(m) if m == [id("a"), id("c")]));
    }

    #[test]
    fn one_member_left_is_a_wrapper() {
        let normalizer = graph([("a", string()), ("b", nothing())], &[]);
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, &["a", "b"]) else {
            panic!("expected progress");
        };
        assert!(matches!(node.details, SchemaletDetails::Wrapper(r) if r == id("a")));
    }

    #[test]
    fn members_of_different_types_are_already_exclusive() {
        let normalizer = graph([("a", string()), ("b", array())], &[]);
        let Simplify2State::Progress { node, .. } = simplify(&normalizer, &["a", "b"]) else {
            panic!("expected progress");
        };
        assert!(matches!(
            node.details,
            SchemaletDetails::ExclusiveOneOf(m) if m == [id("a"), id("b")]
        ));
    }

    #[test]
    fn overlapping_members_are_stuck_until_the_hard_step() {
        let normalizer = graph([("a", string()), ("b", string())], &[]);
        assert!(matches!(
            simplify(&normalizer, &["a", "b"]),
            Simplify2State::Stuck
        ));
    }

    #[test]
    fn expansion_makes_one_branch_per_member() {
        let normalizer = graph([("a", string()), ("b", string()), ("c", string())], &[]);
        let Simplify2State::Progress { node, referenced } = expand(&normalizer, &["a", "b", "c"])
        else {
            panic!("expected progress");
        };
        let branch = |yes: &str, no: &[&str]| SchemaRef::YesNo {
            yes: Box::new(id(yes)),
            no: subs(no),
        };
        assert!(matches!(
            &node.details,
            SchemaletDetails::ExclusiveOneOf(m)
                if *m == [branch("a", &["b", "c"]), branch("b", &["a", "c"]), branch("c", &["a", "b"])]
        ));
        assert_eq!(referenced.len(), 3);
        assert!(matches!(
            &referenced[1].1.details,
            SchemaletDetails::YesNo { yes, no } if *yes == id("b") && *no == [id("a"), id("c")]
        ));
    }

    #[test]
    fn a_combinator_member_goes_first() {
        let normalizer = graph([("a", string()), ("b", any_of(&["a"]))], &[]);
        assert!(matches!(
            expand(&normalizer, &["a", "b"]),
            Simplify2State::Stuck
        ));
    }
}
