use crate::{
    normalizer2::{form::type_of, Normalizer2, Simplify2State},
    schemalet::{
        SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletType, SchemaletValue,
        SchemaletValueArray, SchemaletValueInteger, SchemaletValueNumber, SchemaletValueObject,
        SchemaletValueString,
    },
};

impl Normalizer2 {
    /// `yes and not no_1 and not no_2 ...`, as the `anyOf` permutation
    /// produces it. The node ends as a wrapper around `yes` once every `no`
    /// is gone, or as `yes` with the `no` subtracted when the subtraction
    /// has a form.
    pub(super) fn simplify2_yes_no(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        yes: &SchemaRef,
        no: &[SchemaRef],
    ) -> Simplify2State {
        // TODO 12/19/2026
        // Fill in next
        let progress = |details: SchemaletDetails| Simplify2State::Progress {
            node: Schemalet::new(details, metadata.clone()),
            referenced: Vec::new(),
        };

        if self.get_satisfiable(yes).is_no() {
            return progress(SchemaletDetails::Nothing);
        }

        // Rewrite the `no` list where a member's form allows it: an
        // unsatisfiable member or one whose types do not meet `yes`'s
        // excludes nothing; a member that admits anything excludes
        // everything; a union's members become members here, since
        // `not (a or b)` is `not a and not b`.
        let mut new_no = Vec::new();
        let mut changed = false;
        for member in no {
            let (_, schemalet) = self.resolve(member);
            match &schemalet.details {
                SchemaletDetails::Nothing => changed = true,
                SchemaletDetails::Anything => return progress(SchemaletDetails::Nothing),
                SchemaletDetails::AnyOf(members) | SchemaletDetails::ExclusiveOneOf(members) => {
                    changed = true;
                    new_no.extend(members.iter().cloned());
                }
                _ if self.disjoint(yes, member) => changed = true,
                _ => new_no.push(member.clone()),
            }
        }
        if new_no.is_empty() {
            return progress(SchemaletDetails::Wrapper(yes.clone()));
        }
        if changed {
            return progress(SchemaletDetails::YesNo {
                yes: yes.clone(),
                no: new_no,
            });
        }

        let (_, yes_schemalet) = self.resolve(yes);
        match &yes_schemalet.details {
            // `(a xor b) and not c` is `(a and not c) xor (b and not c)`, and
            // the result stays exclusive because the members were.
            SchemaletDetails::ExclusiveOneOf(members) => {
                let mut referenced = Vec::new();
                let branches = members
                    .iter()
                    .map(|member| {
                        let branch_ref = SchemaRef::YesNo {
                            yes: Box::new(member.clone()),
                            no: no.to_vec(),
                        };
                        referenced.push((
                            branch_ref.clone(),
                            Schemalet::from_details(SchemaletDetails::YesNo {
                                yes: member.clone(),
                                no: no.to_vec(),
                            }),
                        ));
                        branch_ref
                    })
                    .collect();
                Simplify2State::Progress {
                    node: Schemalet::new(
                        SchemaletDetails::ExclusiveOneOf(branches),
                        metadata.clone(),
                    ),
                    referenced,
                }
            }

            // A constant that satisfies any `no` is excluded; one that
            // satisfies none stands.
            SchemaletDetails::Constant(constant) => {
                let mut unknown = false;
                for member in no {
                    let (_, schemalet) = self.resolve(member);
                    match self.constant_satisfies(constant, &schemalet.details) {
                        Some(true) => return progress(SchemaletDetails::Nothing),
                        Some(false) => {}
                        None => unknown = true,
                    }
                }
                if unknown {
                    Simplify2State::Stuck
                } else {
                    progress(SchemaletDetails::Wrapper(yes.clone()))
                }
            }

            SchemaletDetails::Value(value) => self.subtract(schema_ref, metadata, yes, value, no),

            // A combinator, or a cycle of references: wait.
            _ => Simplify2State::Stuck,
        }
    }

    /// `yes` minus the first `no` the subtraction has a form for. The rest
    /// of the `no` list stays on a new `YesNo` around the result.
    fn subtract(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        yes: &SchemaRef,
        value: &SchemaletValue,
        no: &[SchemaRef],
    ) -> Simplify2State {
        for (index, member) in no.iter().enumerate() {
            let (_, schemalet) = self.resolve(member);
            let Some((difference, mut referenced)) =
                self.subtract_one(schema_ref, yes, value, &schemalet.details)
            else {
                continue;
            };

            let rest = no
                .iter()
                .enumerate()
                .filter(|(ii, _)| *ii != index)
                .map(|(_, r)| r.clone())
                .collect::<Vec<_>>();
            if rest.is_empty() || matches!(difference, SchemaletDetails::Nothing) {
                return Simplify2State::Progress {
                    node: Schemalet::new(difference, metadata.clone()),
                    referenced,
                };
            }
            let difference_ref = SchemaRef::Child(Box::new(schema_ref.clone()), "yes".to_string());
            referenced.push((difference_ref.clone(), Schemalet::from_details(difference)));
            return Simplify2State::Progress {
                node: Schemalet::new(
                    SchemaletDetails::YesNo {
                        yes: difference_ref,
                        no: rest,
                    },
                    metadata.clone(),
                ),
                referenced,
            };
        }
        Simplify2State::Stuck
    }

    /// The form of a value minus one `no`, when there is one. Excluding a
    /// constant, a pattern, or a bound has no positive form and returns
    /// `None`.
    fn subtract_one(
        &self,
        schema_ref: &SchemaRef,
        yes: &SchemaRef,
        value: &SchemaletValue,
        no: &SchemaletDetails,
    ) -> Option<(SchemaletDetails, Vec<(SchemaRef, Schemalet)>)> {
        let SchemaletDetails::Value(no_value) = no else {
            return None;
        };
        let (Some(yes_type), Some(no_type)) = (
            type_of(&SchemaletDetails::Value(value.clone())),
            type_of(no),
        ) else {
            return None;
        };

        // A `no` that admits every value of the type excludes all of `yes`.
        // An integer `yes` is also a number, so a permissive number excludes
        // it too.
        if permissive(no_value) && (yes_type == no_type || no_type == SchemaletType::Number) {
            return Some((SchemaletDetails::Nothing, Vec::new()));
        }

        match (value, no_value) {
            (SchemaletValue::Object(yes_object), SchemaletValue::Object(no_object)) => {
                self.subtract_objects(schema_ref, yes, yes_object, no_object)
            }
            _ => None,
        }
    }

    /// An object minus an object that only requires names and constrains
    /// nothing else: an instance escapes the `no` by lacking one of those
    /// names. With one name the result is `yes` with that property made
    /// unsatisfiable; with several it is the union of those, one per name.
    /// A `no` that constrains a value has no positive form.
    fn subtract_objects(
        &self,
        schema_ref: &SchemaRef,
        yes: &SchemaRef,
        yes_object: &SchemaletValueObject,
        no_object: &SchemaletValueObject,
    ) -> Option<(SchemaletDetails, Vec<(SchemaRef, Schemalet)>)> {
        let constrains_values = no_object.additional_properties.is_some()
            || no_object.pattern_properties.is_some()
            || no_object.property_names.is_some()
            || no_object.properties.values().any(|target| {
                !matches!(self.resolve(target).1.details, SchemaletDetails::Anything)
            });
        if constrains_values || no_object.required.is_empty() {
            return None;
        }

        let mut referenced = Vec::new();

        // TODO 12/19/2026
        // This is sloppy, but harmless: we always push this never node even
        // if we don't end up using it.
        let never_ref = SchemaRef::Child(Box::new(schema_ref.clone()), "never".to_string());
        referenced.push((
            never_ref.clone(),
            Schemalet::from_details(SchemaletDetails::Nothing),
        ));

        // A name `yes` requires cannot be lacking.
        let branches = no_object
            .required
            .iter()
            .filter(|name| !yes_object.required.contains(name))
            .map(|name| {
                let mut without = yes_object.clone();
                without.properties.insert(name.clone(), never_ref.clone());
                SchemaletDetails::Value(SchemaletValue::Object(without))
            })
            .collect::<Vec<_>>();

        let details = match branches.len() {
            0 => SchemaletDetails::Nothing,
            1 => branches.into_iter().next().unwrap(),
            _ => {
                let members = branches
                    .into_iter()
                    .zip(&no_object.required)
                    .map(|(branch, name)| {
                        let branch_ref =
                            SchemaRef::Child(Box::new(yes.clone()), format!("without-{name}"));
                        referenced.push((branch_ref.clone(), Schemalet::from_details(branch)));
                        branch_ref
                    })
                    .collect();
                SchemaletDetails::AnyOf(members)
            }
        };
        Some((details, referenced))
    }
}

/// Whether a value form admits every value of its type.
fn permissive(value: &SchemaletValue) -> bool {
    match value {
        SchemaletValue::Boolean | SchemaletValue::Null => true,
        SchemaletValue::String(SchemaletValueString {
            pattern,
            format,
            min_length,
            max_length,
        }) => {
            pattern.is_empty() && format.is_empty() && min_length.is_none() && max_length.is_none()
        }
        SchemaletValue::Integer(SchemaletValueInteger {
            minimum,
            exclusive_minimum,
        }) => minimum.is_none() && exclusive_minimum.is_none(),
        SchemaletValue::Number(SchemaletValueNumber {
            minimum,
            exclusive_minimum,
            maximum,
            exclusive_maximum,
            multiple_of,
        }) => {
            minimum.is_none()
                && exclusive_minimum.is_none()
                && maximum.is_none()
                && exclusive_maximum.is_none()
                && multiple_of.is_none()
        }
        SchemaletValue::Array(SchemaletValueArray {
            items,
            prefix_items,
            max_items,
            min_items,
            unique_items,
        }) => {
            items.is_none()
                && prefix_items.is_none()
                && max_items.is_none()
                && min_items.is_none()
                && unique_items.is_none()
        }
        SchemaletValue::Object(SchemaletValueObject {
            properties,
            required,
            additional_properties,
            property_names,
            pattern_properties,
        }) => {
            properties.is_empty()
                && required.is_empty()
                && additional_properties.is_none()
                && property_names.is_none()
                && pattern_properties.is_none()
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        normalizer2::{
            test_util::{
                any_of, anything, array, constant, graph, id, nothing, object, string, xor,
            },
            Normalizer2, Simplify2State,
        },
        schemalet::{SchemaRef, SchemaletDetails, SchemaletMetadata, SchemaletValue},
    };

    fn simplify(normalizer: &Normalizer2, yes: &str, no: &[&str]) -> Simplify2State {
        let no = no.iter().map(|n| id(n)).collect::<Vec<_>>();
        normalizer.simplify2_yes_no(&id("yn"), &SchemaletMetadata::default(), &id(yes), &no)
    }

    fn progress(state: Simplify2State) -> (SchemaletDetails, Vec<(SchemaRef, SchemaletDetails)>) {
        let Simplify2State::Progress { node, referenced } = state else {
            panic!("expected progress, got {state:?}");
        };
        (
            node.details,
            referenced
                .into_iter()
                .map(|(r, s)| (r, s.details))
                .collect(),
        )
    }

    #[test]
    fn a_no_of_another_type_is_dropped() {
        let normalizer = graph([("y", string()), ("n", array())], &[]);
        let (details, _) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(details, SchemaletDetails::Wrapper(r) if r == id("y")));
    }

    #[test]
    fn an_unsatisfiable_no_is_dropped_and_the_rest_kept() {
        let normalizer = graph([("y", string()), ("n1", nothing()), ("n2", string())], &[]);
        let (details, _) = progress(simplify(&normalizer, "y", &["n1", "n2"]));
        assert!(matches!(
            details,
            SchemaletDetails::YesNo { yes, no } if yes == id("y") && no == [id("n2")]
        ));
    }

    #[test]
    fn a_no_that_admits_anything_excludes_everything() {
        let normalizer = graph([("y", string()), ("n", anything())], &[]);
        let (details, _) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn a_union_no_is_flattened() {
        let normalizer = graph(
            [
                ("y", string()),
                ("n", any_of(&["a", "b"])),
                ("a", string()),
                ("b", string()),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(
            details,
            SchemaletDetails::YesNo { no, .. } if no == [id("a"), id("b")]
        ));
    }

    #[test]
    fn a_xor_yes_distributes() {
        let normalizer = graph(
            [
                ("y", xor(&["a", "b"])),
                ("a", string()),
                ("b", string()),
                ("n", string()),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, "y", &["n"]));
        let branch = |m: &str| SchemaRef::YesNo {
            yes: Box::new(id(m)),
            no: vec![id("n")],
        };
        assert!(matches!(
            &details,
            SchemaletDetails::ExclusiveOneOf(members) if *members == [branch("a"), branch("b")]
        ));
        assert_eq!(referenced.len(), 2);
    }

    #[test]
    fn a_constant_yes_is_checked_against_the_no() {
        let normalizer = graph(
            [
                ("c", constant(json!("ab"))),
                ("short", string().max_length(1)),
                ("long", string().min_length(2)),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, "c", &["short"]));
        assert!(matches!(details, SchemaletDetails::Wrapper(r) if r == id("c")));
        let (details, _) = progress(simplify(&normalizer, "c", &["long"]));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn a_permissive_no_of_the_same_type_excludes_everything() {
        let normalizer = graph([("y", string().pattern("^a")), ("n", string())], &[]);
        let (details, _) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn an_object_minus_an_object_requiring_a_name_forbids_the_name() {
        let normalizer = graph(
            [
                ("y", object().property("a", "A")),
                ("n", object().required("b")),
                ("A", anything()),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, "y", &["n"]));
        let never = SchemaRef::Child(Box::new(id("yn")), "never".to_string());
        assert!(matches!(
            &details,
            SchemaletDetails::Value(SchemaletValue::Object(o))
                if o.properties[&"a".to_string()] == id("A") && o.properties[&"b".to_string()] == never
        ));
        assert!(matches!(referenced.as_slice(), [(r, SchemaletDetails::Nothing)] if *r == never));
    }

    #[test]
    fn an_object_minus_an_object_requiring_two_names_is_a_union() {
        let normalizer = graph(
            [("y", object()), ("n", object().required("a").required("b"))],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(&details, SchemaletDetails::AnyOf(members) if members.len() == 2));
        // The never node plus one object per name.
        assert_eq!(referenced.len(), 3);
    }

    #[test]
    fn an_object_requiring_the_same_name_is_nothing() {
        let normalizer = graph(
            [("y", object().required("a")), ("n", object().required("a"))],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, "y", &["n"]));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn a_no_that_constrains_a_value_is_stuck() {
        let normalizer = graph(
            [("y", string().pattern("^a")), ("n", string().pattern("^b"))],
            &[],
        );
        assert!(matches!(
            simplify(&normalizer, "y", &["n"]),
            Simplify2State::Stuck
        ));
    }
}
