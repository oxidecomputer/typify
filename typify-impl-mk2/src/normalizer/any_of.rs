use crate::{
    normalizer::{Normalizer, Outcome},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails},
};

impl Normalizer {
    /// Easy mode for AnyOf. Remove unsatisfiable schemas.
    pub(super) fn simplify_any_of(&self, subs: &[SchemaRef]) -> Outcome {
        if let Some(details) = self.without_unsatisfiable(subs, SchemaletDetails::AnyOf) {
            return Outcome::progress(details);
        }

        println!("anyOf stuck");
        Outcome::Stuck
    }

    /// Hard mode for AnyOf. Expand to the powerset of its members.
    pub(super) fn expand_any_of(&self, subs: &[SchemaRef]) -> Outcome {
        // A member that is itself a combinator expands first. We give it a
        // chance to simplify and--we hope--reduce the total expansion of
        // nodes.
        for sub in subs {
            let (_, schemalet) = self.resolve(sub);
            if matches!(
                schemalet.details,
                SchemaletDetails::AnyOf(_)
                    | SchemaletDetails::OneOf(_)
                    | SchemaletDetails::AllOf { .. }
            ) {
                return Outcome::Stuck;
            }
        }

        let mut referenced = Vec::new();
        let mut members = Vec::new();
        // Iterate over bitmaps of permutations. We start from 1 because 0
        // would represent all "no" which isn't valid.
        for bitmap in 1u32..(1 << subs.len()) {
            let mut yes = Vec::new();
            let mut no = Vec::new();
            for (ii, sub) in subs.iter().enumerate() {
                if bitmap & (1 << ii) != 0 {
                    yes.push(sub.clone());
                } else {
                    no.push(sub.clone());
                }
            }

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

        Outcome::Progress {
            details: SchemaletDetails::ExclusiveOneOf(members),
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
        normalizer.expand_any_of(&subs)
    }

    fn simplify(normalizer: &Normalizer, members: &[&str]) -> Outcome {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        normalizer.simplify_any_of(&subs)
    }

    #[test]
    fn no_members_is_nothing() {
        let normalizer = graph([], &[]);
        assert!(matches!(
            simplify(&normalizer, &[]),
            Outcome::Progress { details, .. } if matches!(details, SchemaletDetails::Nothing)
        ));
    }

    #[test]
    fn one_member_is_a_wrapper() {
        let normalizer = graph([("a", string())], &[]);
        assert!(matches!(
            simplify(&normalizer, &["a"]),
            Outcome::Progress { details, .. }
                if matches!(&details, SchemaletDetails::Wrapper(r) if *r == id("a"))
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
        let Outcome::Progress {
            details,
            referenced,
        } = expand(&normalizer, &["a", "b"])
        else {
            panic!("expected progress");
        };

        let a_only = yes_no(id("a"), &["b"]);
        let b_only = yes_no(id("b"), &["a"]);
        let both = SchemaRef::Merge(vec![id("a"), id("b")]);
        assert!(matches!(
            &details,
            SchemaletDetails::ExclusiveOneOf(members)
                if *members == [a_only.clone(), b_only.clone(), both.clone()]
        ));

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
        let Outcome::Progress { details, .. } = expand(&normalizer, &["a", "b", "c"]) else {
            panic!("expected progress");
        };
        assert!(matches!(
            &details,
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
