use crate::{
    normalizer::{Normalizer, Outcome},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata},
};

impl Normalizer {
    pub(super) fn simplify_any_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Outcome {
        // No member to satisfy.
        if subs.is_empty() {
            return Outcome::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        let new_subs = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        // If every subschema is unsatisfiable, so is this node.
        if new_subs.is_empty() {
            return Outcome::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // If we filtered out one or more subschemas as not satisfiable, then
        // we can simplify this node a bit.
        if new_subs.len() < subs.len() {
            return Outcome::Progress {
                node: Schemalet::new(SchemaletDetails::AnyOf(new_subs), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // One member means what it means.
        if let [only] = subs {
            return Outcome::Progress {
                node: Schemalet::new(SchemaletDetails::Wrapper(only.clone()), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        println!("anyOf stuck");
        Outcome::Stuck
    }

    /// The hard rewrite: the members made mutually exclusive by permutation.
    /// Every non-empty subset of members is a branch that satisfies those
    /// members and none of the others: the subset's `allOf` as the `yes` of
    /// a `YesNo`, the rest as its `no`. The branches are exclusive by
    /// construction, since two different subsets disagree on some member.
    pub(super) fn expand_any_of(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Outcome {
        // A member that is itself a combinator expands first. Permuting
        // around it would copy it into every branch and expand it there.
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
            return Outcome::Stuck;
        }

        let mut referenced = Vec::new();
        let mut members = Vec::new();
        for bitmap in 1u32..(1 << subs.len()) {
            let (yes, no): (Vec<_>, Vec<_>) = subs
                .iter()
                .enumerate()
                .partition(|(ii, _)| bitmap & (1 << ii) != 0);
            let yes = yes.into_iter().map(|(_, s)| s.clone()).collect::<Vec<_>>();
            let no = no.into_iter().map(|(_, s)| s.clone()).collect::<Vec<_>>();

            let yes = match yes.as_slice() {
                [solo] => solo.clone(),
                all => {
                    let merge_ref = SchemaRef::Merge(all.to_vec());
                    referenced.push((
                        merge_ref.clone(),
                        Schemalet::from_details(SchemaletDetails::all_of(all.to_vec())),
                    ));
                    merge_ref
                }
            };

            // The branch that satisfies every member has nothing to exclude.
            if no.is_empty() {
                members.push(yes);
                continue;
            }

            let branch_ref = SchemaRef::YesNo {
                yes: Box::new(yes.clone()),
                no: no.clone(),
            };
            referenced.push((
                branch_ref.clone(),
                Schemalet::from_details(SchemaletDetails::YesNo { yes, no }),
            ));
            members.push(branch_ref);
        }

        // TODO 3/16/2026
        // I'm pretty confident that each unique bit pattern of yesses and nos
        // results in a unique schema. Where this might unravel is when we expand
        // out an allOf that has multiple exclusive-one-ofs.

        Outcome::Progress {
            node: Schemalet::new(SchemaletDetails::ExclusiveOneOf(members), metadata.clone()),
            referenced,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer::{
            test_util::{all_of, any_of, graph, id, reference, string},
            Normalizer, Outcome,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata},
    };

    fn expand(normalizer: &Normalizer, members: &[&str]) -> Outcome {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        let metadata = SchemaletMetadata {
            title: Some("union".to_string()),
            ..Default::default()
        };
        normalizer.expand_any_of(&id("any"), &metadata, &subs)
    }

    fn simplify(normalizer: &Normalizer, members: &[&str]) -> Outcome {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        normalizer.simplify_any_of(&id("any"), &SchemaletMetadata::default(), &subs)
    }

    #[test]
    fn no_members_is_nothing() {
        let normalizer = graph([], &[]);
        assert!(matches!(
            simplify(&normalizer, &[]),
            Outcome::Progress { node, .. } if matches!(node.details, SchemaletDetails::Nothing)
        ));
    }

    #[test]
    fn one_member_is_a_wrapper() {
        let normalizer = graph([("a", string())], &[]);
        assert!(matches!(
            simplify(&normalizer, &["a"]),
            Outcome::Progress { node, .. }
                if matches!(&node.details, SchemaletDetails::Wrapper(r) if *r == id("a"))
        ));
    }

    fn yes_no(yes: SchemaRef, no: &[&str]) -> SchemaRef {
        SchemaRef::YesNo {
            yes: Box::new(yes),
            no: no.iter().map(|n| id(n)).collect(),
        }
    }

    #[test]
    fn two_members_make_three_exclusive_branches() {
        let normalizer = graph([("a", string()), ("b", string())], &[]);
        let Outcome::Progress { node, referenced } = expand(&normalizer, &["a", "b"]) else {
            panic!("expected progress");
        };

        let a_only = yes_no(id("a"), &["b"]);
        let b_only = yes_no(id("b"), &["a"]);
        let both = SchemaRef::Merge(vec![id("a"), id("b")]);
        assert!(matches!(
            &node.details,
            SchemaletDetails::ExclusiveOneOf(members)
                if *members == [a_only.clone(), b_only.clone(), both.clone()]
        ));
        assert_eq!(node.metadata.title.as_deref(), Some("union"));

        let refs = referenced
            .iter()
            .map(|(r, _)| r.clone())
            .collect::<Vec<_>>();
        assert_eq!(refs, [a_only, b_only, both.clone()]);
        assert!(matches!(
            &referenced[0].1.details,
            SchemaletDetails::YesNo { yes, no } if *yes == id("a") && *no == [id("b")]
        ));
        assert!(matches!(
            &referenced[2].1.details,
            SchemaletDetails::AllOf { subs, .. } if *subs == [id("a"), id("b")]
        ));
    }

    #[test]
    fn three_members_make_seven_branches() {
        let normalizer = graph([("a", string()), ("b", string()), ("c", string())], &[]);
        let Outcome::Progress { node, .. } = expand(&normalizer, &["a", "b", "c"]) else {
            panic!("expected progress");
        };
        assert!(matches!(
            &node.details,
            SchemaletDetails::ExclusiveOneOf(members) if members.len() == 7
        ));
    }

    #[test]
    fn a_member_that_is_a_combinator_goes_first() {
        let normalizer = graph([("a", string()), ("b", any_of(&["a"]))], &[]);
        assert!(matches!(expand(&normalizer, &["a", "b"]), Outcome::Stuck));

        let normalizer = graph(
            [
                ("a", string()),
                ("r", reference("m")),
                ("m", all_of(&["a"])),
            ],
            &[],
        );
        assert!(matches!(expand(&normalizer, &["a", "r"]), Outcome::Stuck));
    }
}
