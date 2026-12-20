use std::collections::BTreeSet;

use crate::{
    normalizer2::{
        form::{compatible_types, type_of},
        Normalizer2, Simplify2State,
    },
    schemalet::{
        SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue,
        SchemaletValueArray, SchemaletValueInteger, SchemaletValueNumber, SchemaletValueObject,
        SchemaletValueString,
    },
};

/// The outcome of merging two members, or of checking a constant against a
/// member: a form, or not yet knowable because some child is still a
/// combinator.
enum Merged {
    Details(SchemaletDetails),
    Unknown,
}

impl Normalizer2 {
    pub(super) fn simplify2_all_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
        unevaluated_properties: Option<&SchemaRef>,
        unevaluated_items: Option<&SchemaRef>,
    ) -> Simplify2State {
        // If any subschema is unsatisfiable, then the entire allOf is
        // unsatisfiable.
        if subs.iter().any(|sub| self.get_satisfiable(sub).is_no()) {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // Read each member's form (through its indirections). A member that is
        // still a combinator leaves this node stuck; a cycle of references
        // resolves to a reference and does the same.
        let mut xors = Vec::new();
        let mut rest = Vec::new();
        for sub in subs {
            let (_, schemalet) = self.resolve(sub);
            match &schemalet.details {
                // A single Nothing means the whole thing is Nothing.
                SchemaletDetails::Nothing => {
                    return Simplify2State::Progress {
                        node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                        referenced: Vec::new(),
                    }
                }
                // Anything changes nothing (hoho).
                SchemaletDetails::Anything => {}

                SchemaletDetails::ExclusiveOneOf(members) => xors.push(members),
                SchemaletDetails::Constant(_) | SchemaletDetails::Value(_) => {
                    rest.push((sub, &schemalet.details))
                }
                _ => return Simplify2State::Stuck,
            }
        }

        // If there's a single child, no xors, and no unevaluated properties or
        // items, we can reduce this to a Wrapper around that child.
        if let ([(sub, _)], [], None, None) = (
            rest.as_slice(),
            xors.as_slice(),
            unevaluated_properties,
            unevaluated_items,
        ) {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Wrapper((*sub).clone()), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // When we have multiple exclusive one ofs, we take the outer product
        // of them. The outer product is itself mutually exclusive. The
        // process of merging two schemas can only further restrict the input
        // schemas; alternatively: the result of a merge can be no more
        // permissive than its inputs. Therefore, for a value to satisfy
        // multiple schemas from this outer product, it must have also
        // satisfied multiple schemas from one of the two input sets. Since
        // we know that to be impossible (both input sets are mutually
        // exclusive), we can conclude that the outer product is mutually
        // exclusive as well.
        //
        // It may be the case that entries in the outer product are
        // unsatisfiable, but that's fine--they'll be pruned later.
        if let Some(first) = xors.pop() {
            let mut groups = first
                .iter()
                .map(|member| vec![member.clone()])
                .collect::<Vec<_>>();
            for members in xors {
                let mut next = Vec::new();
                for group in groups {
                    for member in members {
                        if self.disjoint(&group[0], member) {
                            continue;
                        }
                        let mut group = group.clone();
                        group.push(member.clone());
                        next.push(group);
                    }
                }
                groups = next;
            }

            let mut referenced = Vec::new();
            let mut members = Vec::new();
            for mut group in groups {
                group.extend(rest.iter().map(|(sub, _)| (*sub).clone()));
                let merge_ref = SchemaRef::Merge(group.clone());
                // Each branch is its own evaluation, so each gets the
                // unevaluated keywords.
                let merge = Schemalet::from_details(SchemaletDetails::AllOf {
                    subs: group,
                    unevaluated_properties: unevaluated_properties.cloned(),
                    unevaluated_items: unevaluated_items.cloned(),
                });
                referenced.push((merge_ref.clone(), merge));
                members.push(merge_ref);
            }

            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::ExclusiveOneOf(members), metadata.clone()),
                referenced,
            };
        }

        // A flat list of constants and values: merge them pairwise. Member
        // metadata has no place in the result and is dropped.
        let mut referenced = Vec::new();
        let mut merged = SchemaletDetails::Anything;
        for (_, details) in rest {
            merged = match self.merge_two(&merged, details, &mut referenced) {
                Merged::Details(details) => details,
                Merged::Unknown => return Simplify2State::Stuck,
            };
        }

        // The unevaluated keywords apply to whatever no member evaluated. A
        // member with `additionalProperties` evaluates every property and a
        // member with `items` every position, so the keyword applies only
        // when the merged form has neither.
        match &mut merged {
            SchemaletDetails::Value(SchemaletValue::Object(object)) => {
                if object.additional_properties.is_none() {
                    object.additional_properties = unevaluated_properties.cloned();
                }
            }
            SchemaletDetails::Value(SchemaletValue::Array(array)) => {
                if array.items.is_none() {
                    array.items = unevaluated_items.cloned();
                }
            }
            _ => {}
        }

        Simplify2State::Progress {
            node: Schemalet::new(merged, metadata.clone()),
            referenced,
        }
    }

    /// The intersection of two forms. A property, position, or `items`
    /// constrained by both sides becomes a new `allOf` node of the two,
    /// appended to `referenced` under a `Merge` ref.
    fn merge_two(
        &self,
        a: &SchemaletDetails,
        b: &SchemaletDetails,
        referenced: &mut Vec<(SchemaRef, Schemalet)>,
    ) -> Merged {
        use SchemaletDetails::*;
        use SchemaletValue::*;

        if let (Some(ta), Some(tb)) = (type_of(a), type_of(b)) {
            if !compatible_types(ta, tb) {
                return Merged::Details(Nothing);
            }
        }

        Merged::Details(match (a, b) {
            (Anything, other) | (other, Anything) => other.clone(),
            (Nothing, _) | (_, Nothing) => Nothing,

            // A constant that satisfies the other side is the intersection;
            // one that does not makes it empty.
            (Constant(constant), other) | (other, Constant(constant)) => {
                match self.constant_satisfies(constant, other) {
                    Some(true) => Constant(constant.clone()),
                    Some(false) => Nothing,
                    None => return Merged::Unknown,
                }
            }

            (Value(Boolean), Value(Boolean)) => Value(Boolean),
            (Value(Null), Value(Null)) => Value(Null),
            (Value(String(aa)), Value(String(bb))) => Value(String(merge_strings(aa, bb))),
            (Value(Integer(aa)), Value(Integer(bb))) => Value(Integer(merge_integers(aa, bb))),
            (Value(Number(aa)), Value(Number(bb))) => Value(Number(merge_numbers(aa, bb))),
            (Value(Integer(aa)), Value(Number(bb))) | (Value(Number(bb)), Value(Integer(aa))) => {
                Value(Integer(merge_integer_number(aa, bb)))
            }
            (Value(Object(aa)), Value(Object(bb))) => {
                Value(Object(merge_objects(aa, bb, referenced)))
            }
            (Value(Array(aa)), Value(Array(bb))) => Value(Array(merge_arrays(aa, bb, referenced))),

            (a, b) => unreachable!("types checked compatible above: {a:?} and {b:?}"),
        })
    }
}

/// A new `allOf` of two schemas, appended to `referenced` under a `Merge`
/// ref, which is what a property, position, or `items` constrained by both
/// sides of a merge becomes.
pub(super) fn merge_pair(
    a: &SchemaRef,
    b: &SchemaRef,
    referenced: &mut Vec<(SchemaRef, Schemalet)>,
) -> SchemaRef {
    let refs = vec![a.clone(), b.clone()];
    let merge_ref = SchemaRef::Merge(refs.clone());
    referenced.push((
        merge_ref.clone(),
        Schemalet::from_details(SchemaletDetails::all_of(refs)),
    ));
    merge_ref
}

/// Both, one, or neither side constrains something; both sides become a
/// new `allOf` node.
fn merge_option(
    a: Option<&SchemaRef>,
    b: Option<&SchemaRef>,
    referenced: &mut Vec<(SchemaRef, Schemalet)>,
) -> Option<SchemaRef> {
    match (a, b) {
        (Some(a), Some(b)) => Some(merge_pair(a, b, referenced)),
        (Some(r), None) | (None, Some(r)) => Some(r.clone()),
        (None, None) => None,
    }
}

fn tighter_min<T: PartialOrd + Copy>(a: Option<T>, b: Option<T>) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if a >= b { a } else { b }),
        (Some(a), None) | (None, Some(a)) => Some(a),
        (None, None) => None,
    }
}

fn tighter_max<T: PartialOrd + Copy>(a: Option<T>, b: Option<T>) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if a <= b { a } else { b }),
        (Some(a), None) | (None, Some(a)) => Some(a),
        (None, None) => None,
    }
}

pub(super) fn number_as_f64(n: &serde_json::Number) -> f64 {
    n.as_f64().expect("number should be representable as f64")
}

fn tighter_min_number(
    a: Option<&serde_json::Number>,
    b: Option<&serde_json::Number>,
) -> Option<serde_json::Number> {
    match (a, b) {
        (Some(a), Some(b)) => Some(
            if number_as_f64(a) >= number_as_f64(b) {
                a
            } else {
                b
            }
            .clone(),
        ),
        (Some(a), None) | (None, Some(a)) => Some(a.clone()),
        (None, None) => None,
    }
}

fn merge_strings(aa: &SchemaletValueString, bb: &SchemaletValueString) -> SchemaletValueString {
    SchemaletValueString {
        pattern: aa.pattern.iter().chain(&bb.pattern).cloned().collect(),
        format: aa.format.iter().chain(&bb.format).cloned().collect(),
        min_length: tighter_min(aa.min_length, bb.min_length),
        max_length: tighter_max(aa.max_length, bb.max_length),
    }
}

fn merge_integers(aa: &SchemaletValueInteger, bb: &SchemaletValueInteger) -> SchemaletValueInteger {
    SchemaletValueInteger {
        minimum: tighter_min_number(aa.minimum.as_ref(), bb.minimum.as_ref()),
        exclusive_minimum: tighter_min_number(
            aa.exclusive_minimum.as_ref(),
            bb.exclusive_minimum.as_ref(),
        ),
    }
}

fn merge_numbers(aa: &SchemaletValueNumber, bb: &SchemaletValueNumber) -> SchemaletValueNumber {
    SchemaletValueNumber {
        minimum: tighter_min(aa.minimum, bb.minimum),
        exclusive_minimum: tighter_min(aa.exclusive_minimum, bb.exclusive_minimum),
        maximum: tighter_max(aa.maximum, bb.maximum),
        exclusive_maximum: tighter_max(aa.exclusive_maximum, bb.exclusive_maximum),
        multiple_of: match (aa.multiple_of, bb.multiple_of) {
            (Some(_), Some(_)) => todo!("merge_numbers: LCM of multiple_of constraints"),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        },
    }
}

/// An integer that is also a number is an integer with the number's lower
/// bounds. `SchemaletValueInteger` has no upper bound or `multipleOf`, so a
/// number carrying either cannot be folded in yet.
fn merge_integer_number(
    aa: &SchemaletValueInteger,
    bb: &SchemaletValueNumber,
) -> SchemaletValueInteger {
    if bb.maximum.is_some() || bb.exclusive_maximum.is_some() || bb.multiple_of.is_some() {
        todo!("merge_integer_number: number with maximum or multipleOf");
    }
    let as_number = |f: f64| serde_json::Number::from_f64(f).expect("finite number");
    SchemaletValueInteger {
        minimum: tighter_min_number(aa.minimum.as_ref(), bb.minimum.map(as_number).as_ref()),
        exclusive_minimum: tighter_min_number(
            aa.exclusive_minimum.as_ref(),
            bb.exclusive_minimum.map(as_number).as_ref(),
        ),
    }
}

/// A property in both objects is the `allOf` of the two schemas. A property
/// in one object alone is also subject to the other object's
/// `additionalProperties`, when it has one.
fn merge_objects(
    aa: &SchemaletValueObject,
    bb: &SchemaletValueObject,
    referenced: &mut Vec<(SchemaRef, Schemalet)>,
) -> SchemaletValueObject {
    let names = aa
        .properties
        .keys()
        .chain(bb.properties.keys())
        .collect::<BTreeSet<_>>();
    let properties = names
        .into_iter()
        .map(|name| {
            let a = aa
                .properties
                .get(name)
                .or(aa.additional_properties.as_ref());
            let b = bb
                .properties
                .get(name)
                .or(bb.additional_properties.as_ref());
            let merged = merge_option(a, b, referenced).expect("the name is in one of them");
            (name.clone(), merged)
        })
        .collect();

    let mut required = aa.required.clone();
    for name in &bb.required {
        if !required.contains(name) {
            required.push(name.clone());
        }
    }

    let pattern_properties = match (&aa.pattern_properties, &bb.pattern_properties) {
        (Some(_), Some(_)) => todo!("merge_objects: patternProperties on both sides"),
        (Some(p), None) | (None, Some(p)) => Some(p.clone()),
        (None, None) => None,
    };

    SchemaletValueObject {
        properties,
        required,
        additional_properties: merge_option(
            aa.additional_properties.as_ref(),
            bb.additional_properties.as_ref(),
            referenced,
        ),
        property_names: merge_option(
            aa.property_names.as_ref(),
            bb.property_names.as_ref(),
            referenced,
        ),
        pattern_properties,
    }
}

/// Positions are merged pairwise up to the longer prefix; a side with
/// `items` constrains the positions past its own prefix with it.
fn merge_arrays(
    aa: &SchemaletValueArray,
    bb: &SchemaletValueArray,
    referenced: &mut Vec<(SchemaRef, Schemalet)>,
) -> SchemaletValueArray {
    let a_prefix = aa.prefix_items.as_deref().unwrap_or(&[]);
    let b_prefix = bb.prefix_items.as_deref().unwrap_or(&[]);
    let len = a_prefix.len().max(b_prefix.len());
    let at = |prefix: &[SchemaRef], items: &Option<SchemaRef>, i: usize| -> Option<SchemaRef> {
        prefix.get(i).or(items.as_ref()).cloned()
    };
    let prefix_items = (0..len)
        .map(|i| {
            merge_option(
                at(a_prefix, &aa.items, i).as_ref(),
                at(b_prefix, &bb.items, i).as_ref(),
                referenced,
            )
            .unwrap_or_else(|| todo!("merge_arrays: a position neither side constrains"))
        })
        .collect::<Vec<_>>();

    SchemaletValueArray {
        items: merge_option(aa.items.as_ref(), bb.items.as_ref(), referenced),
        prefix_items: (len > 0).then_some(prefix_items),
        max_items: tighter_max(aa.max_items, bb.max_items),
        min_items: tighter_min(aa.min_items, bb.min_items),
        unique_items: match (aa.unique_items, bb.unique_items) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        normalizer2::{
            test_util::{
                any_of, anything, constant, graph, id, integer, number, object, string, xor,
            },
            Normalizer2, Simplify2State,
        },
        schemalet::{
            SchemaRef, SchemaletDetails, SchemaletMetadata, SchemaletValue, SchemaletValueInteger,
            SchemaletValueObject, SchemaletValueString,
        },
    };

    fn simplify(
        normalizer: &Normalizer2,
        members: &[&str],
        unevaluated_properties: Option<&str>,
    ) -> Simplify2State {
        let subs = members.iter().map(|m| id(m)).collect::<Vec<_>>();
        normalizer.simplify2_all_of(
            &id("all"),
            &SchemaletMetadata::default(),
            &subs,
            unevaluated_properties.map(id).as_ref(),
            None,
        )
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

    fn merged_object(details: &SchemaletDetails) -> &SchemaletValueObject {
        let SchemaletDetails::Value(SchemaletValue::Object(object)) = details else {
            panic!("expected an object, got {details:?}");
        };
        object
    }

    #[test]
    fn compatible_objects_merge() {
        let normalizer = graph(
            [
                ("a", object().property("x", "X").required("x")),
                ("b", object().property("y", "Y")),
                ("X", anything()),
                ("Y", anything()),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, &["a", "b"], None));
        let object = merged_object(&details);
        assert_eq!(object.properties[&"x".to_string()], id("X"));
        assert_eq!(object.properties[&"y".to_string()], id("Y"));
        assert_eq!(object.required, ["x"]);
        assert!(object.additional_properties.is_none());
        assert!(referenced.is_empty());
    }

    #[test]
    fn a_shared_property_becomes_a_new_all_of() {
        let normalizer = graph(
            [
                ("a", object().property("x", "X1")),
                ("b", object().property("x", "X2")),
                ("X1", anything()),
                ("X2", anything()),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, &["a", "b"], None));
        let merge_ref = SchemaRef::Merge(vec![id("X1"), id("X2")]);
        assert_eq!(
            merged_object(&details).properties[&"x".to_string()],
            merge_ref
        );
        assert!(matches!(
            referenced.as_slice(),
            [(r, SchemaletDetails::AllOf { subs, .. })] if *r == merge_ref && *subs == [id("X1"), id("X2")]
        ));
    }

    #[test]
    fn a_property_meets_the_other_side_additional_properties() {
        let normalizer = graph(
            [
                ("a", object().property("x", "X")),
                ("b", object().additional("Y")),
                ("X", anything()),
                ("Y", anything()),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, &["a", "b"], None));
        let object = merged_object(&details);
        assert_eq!(
            object.properties[&"x".to_string()],
            SchemaRef::Merge(vec![id("X"), id("Y")])
        );
        assert_eq!(object.additional_properties, Some(id("Y")));
        assert_eq!(referenced.len(), 1);
    }

    #[test]
    fn strings_keep_both_patterns() {
        let normalizer = graph(
            [
                ("a", string().pattern("^a").min_length(1)),
                ("b", string().pattern("b$").min_length(3)),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["a", "b"], None));
        assert!(matches!(
            details,
            SchemaletDetails::Value(SchemaletValue::String(SchemaletValueString {
                pattern, min_length: Some(3), ..
            })) if pattern == ["^a", "b$"]
        ));
    }

    #[test]
    fn different_types_are_nothing() {
        let normalizer = graph([("a", object()), ("b", string())], &[]);
        let (details, _) = progress(simplify(&normalizer, &["a", "b"], None));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn integer_and_number_merge_as_integer() {
        let normalizer = graph(
            [("a", integer().minimum(1)), ("b", number().minimum(5.0))],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["a", "b"], None));
        assert!(matches!(
            details,
            SchemaletDetails::Value(SchemaletValue::Integer(SchemaletValueInteger {
                minimum: Some(min), ..
            })) if min.as_f64() == Some(5.0)
        ));
    }

    #[test]
    fn a_constant_that_satisfies_the_value_is_the_constant() {
        let normalizer = graph(
            [
                ("c", constant(json!("abc"))),
                ("s", string().pattern("^a").min_length(2)),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["c", "s"], None));
        assert!(matches!(details, SchemaletDetails::Constant(v) if v == json!("abc")));
    }

    #[test]
    fn a_constant_that_fails_the_value_is_nothing() {
        let normalizer = graph(
            [("c", constant(json!("a"))), ("s", string().min_length(2))],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["c", "s"], None));
        assert!(matches!(details, SchemaletDetails::Nothing));
    }

    #[test]
    fn a_xor_member_distributes() {
        let normalizer = graph(
            [
                ("a", string()),
                ("x", xor(&["s1", "s2"])),
                ("s1", string().pattern("1")),
                ("s2", string().pattern("2")),
            ],
            &[],
        );
        let (details, referenced) = progress(simplify(&normalizer, &["a", "x"], Some("U")));
        let m1 = SchemaRef::Merge(vec![id("s1"), id("a")]);
        let m2 = SchemaRef::Merge(vec![id("s2"), id("a")]);
        assert!(matches!(
            &details,
            SchemaletDetails::ExclusiveOneOf(members) if *members == [m1.clone(), m2.clone()]
        ));
        // Each branch gets the unevaluated keyword.
        assert!(matches!(
            referenced.as_slice(),
            [(r1, SchemaletDetails::AllOf { unevaluated_properties: Some(u1), .. }),
             (r2, SchemaletDetails::AllOf { unevaluated_properties: Some(u2), .. })]
                if *r1 == m1 && *r2 == m2 && *u1 == id("U") && *u2 == id("U")
        ));
    }

    #[test]
    fn a_member_still_any_of_is_stuck() {
        let normalizer = graph([("a", string()), ("b", any_of(&["a"]))], &[]);
        assert!(matches!(
            simplify(&normalizer, &["a", "b"], None),
            Simplify2State::Stuck
        ));
    }

    #[test]
    fn one_member_becomes_a_wrapper() {
        let normalizer = graph([("a", string())], &[]);
        let (details, _) = progress(simplify(&normalizer, &["a"], None));
        assert!(matches!(details, SchemaletDetails::Wrapper(r) if r == id("a")));
    }

    #[test]
    fn unevaluated_properties_fills_a_missing_additional_properties() {
        let normalizer = graph(
            [
                ("a", object().property("x", "X")),
                ("b", object().property("y", "Y")),
                ("X", anything()),
                ("Y", anything()),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["a", "b"], Some("U")));
        assert_eq!(merged_object(&details).additional_properties, Some(id("U")));
    }

    #[test]
    fn unevaluated_properties_yields_to_a_member_additional_properties() {
        let normalizer = graph(
            [
                ("a", object().property("x", "X")),
                ("b", object().additional("Y")),
                ("X", anything()),
                ("Y", anything()),
            ],
            &[],
        );
        let (details, _) = progress(simplify(&normalizer, &["a", "b"], Some("U")));
        assert_eq!(merged_object(&details).additional_properties, Some(id("Y")));
    }
}
