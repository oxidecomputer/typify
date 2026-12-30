//! Reading a node's form: the types its instances can have, whether two
//! nodes can share an instance, whether a constant satisfies it.

// TODO 12/29/2026
// I need to review this file

use std::collections::BTreeSet;

use crate::{
    normalizer::{all_of::number_as_f64, Normalizer},
    schemalet::{SchemaRef, SchemaletDetails, SchemaletType, SchemaletValue},
};

impl Normalizer {
    /// Every type an instance of the node can have, or `None` when a node the
    /// answer depends on is still a combinator with no type of its own. This
    /// is an upper bound. It follows references, takes the union over the
    /// members of a `oneOf`, `anyOf`, or exclusive `oneOf`, the intersection
    /// over the known members of an `allOf`, and the `yes` of a `YesNo`. A
    /// node already on the path counts as any type.
    pub(super) fn types(&self, schema_ref: &SchemaRef) -> Option<BTreeSet<SchemaletType>> {
        self.types_on_path(schema_ref, &mut BTreeSet::new())
    }

    fn types_on_path(
        &self,
        schema_ref: &SchemaRef,
        path: &mut BTreeSet<SchemaRef>,
    ) -> Option<BTreeSet<SchemaletType>> {
        if !path.insert(schema_ref.clone()) {
            return Some(all_types());
        }
        let details = &self.graph.get(schema_ref).details;
        let result = match details {
            SchemaletDetails::Anything => Some(all_types()),
            SchemaletDetails::Nothing => Some(BTreeSet::new()),
            SchemaletDetails::Constant(_) | SchemaletDetails::Value(_) => {
                type_of(details).map(|t| BTreeSet::from([t]))
            }
            SchemaletDetails::ResolvedRef(target)
            | SchemaletDetails::ResolvedDynamicRef(target)
            | SchemaletDetails::Wrapper(target) => self.types_on_path(target, path),
            SchemaletDetails::ExclusiveOneOf(members)
            | SchemaletDetails::AnyOf(members)
            | SchemaletDetails::OneOf(members) => {
                let mut union = BTreeSet::new();
                for member in members {
                    union.extend(self.types_on_path(member, path)?);
                }
                Some(union)
            }
            // A member with no type yet does not narrow the intersection.
            SchemaletDetails::AllOf { subs, .. } => {
                let mut intersection = all_types();
                for sub in subs {
                    if let Some(types) = self.types_on_path(sub, path) {
                        intersection.retain(|t| types.iter().any(|u| compatible_types(*t, *u)));
                    }
                }
                Some(intersection)
            }
            SchemaletDetails::YesNo { yes, .. } => self.types_on_path(yes, path),
            SchemaletDetails::StringOf(_) => Some(BTreeSet::from([SchemaletType::String])),
            SchemaletDetails::Not(_)
            | SchemaletDetails::IfThen(..)
            | SchemaletDetails::IfThenElse(..)
            | SchemaletDetails::RawRef(_)
            | SchemaletDetails::RawDynamicRef(_) => None,
        };
        path.remove(schema_ref);
        result
    }

    /// Whether no instance can satisfy both nodes, judged by type alone. An
    /// unknown type counts as overlapping.
    pub(super) fn disjoint(&self, a: &SchemaRef, b: &SchemaRef) -> bool {
        match (self.types(a), self.types(b)) {
            (Some(a), Some(b)) => !a
                .iter()
                .any(|ta| b.iter().any(|tb| compatible_types(*ta, *tb))),
            _ => false,
        }
    }

    /// Whether a constant satisfies a member's form, or `None` when a child
    /// the check needs is still a combinator.
    pub(super) fn constant_satisfies(
        &self,
        constant: &serde_json::Value,
        details: &SchemaletDetails,
    ) -> Option<bool> {
        let child = |constant: &serde_json::Value, schema_ref: &SchemaRef| {
            let (_, schemalet) = self.resolve(schema_ref);
            match &schemalet.details {
                SchemaletDetails::Anything
                | SchemaletDetails::Nothing
                | SchemaletDetails::Constant(_)
                | SchemaletDetails::Value(_)
                | SchemaletDetails::ExclusiveOneOf(_) => {
                    self.constant_satisfies(constant, &schemalet.details)
                }
                _ => None,
            }
        };

        Some(match details {
            SchemaletDetails::Anything => true,
            SchemaletDetails::Nothing => false,
            SchemaletDetails::Constant(c) => constant == c,

            SchemaletDetails::ExclusiveOneOf(members) => {
                let mut count = 0;
                for member in members {
                    if child(constant, member)? {
                        count += 1;
                    }
                }
                count == 1
            }

            SchemaletDetails::Value(SchemaletValue::Null) => constant.is_null(),
            SchemaletDetails::Value(SchemaletValue::Boolean) => constant.is_boolean(),

            SchemaletDetails::Value(SchemaletValue::Integer(iv)) => {
                let Some(n) = constant.as_i64().or_else(|| {
                    // JSON numbers that are integers but stored as f64
                    constant
                        .as_f64()
                        .filter(|f| f.fract() == 0.0)
                        .map(|f| f as i64)
                }) else {
                    return Some(false);
                };
                iv.minimum
                    .as_ref()
                    .is_none_or(|min| number_as_f64(min) <= n as f64)
                    && iv
                        .exclusive_minimum
                        .as_ref()
                        .is_none_or(|emin| number_as_f64(emin) < n as f64)
            }

            SchemaletDetails::Value(SchemaletValue::Number(nv)) => {
                let Some(n) = constant.as_f64() else {
                    return Some(false);
                };
                nv.minimum.is_none_or(|min| n >= min)
                    && nv.exclusive_minimum.is_none_or(|emin| n > emin)
                    && nv.maximum.is_none_or(|max| n <= max)
                    && nv.exclusive_maximum.is_none_or(|emax| n < emax)
                    && nv.multiple_of.is_none_or(|mo| (n / mo).fract() == 0.0)
            }

            SchemaletDetails::Value(SchemaletValue::String(sv)) => {
                let Some(s) = constant.as_str() else {
                    return Some(false);
                };
                let len = s.chars().count() as u64;
                sv.min_length.is_none_or(|min| len >= min)
                    && sv.max_length.is_none_or(|max| len <= max)
                    && sv.pattern.iter().all(|pattern| {
                        let re = regress::Regex::new(pattern).expect("invalid pattern in schema");
                        re.find(s).is_some()
                    })
            }

            SchemaletDetails::Value(SchemaletValue::Array(av)) => {
                let Some(arr) = constant.as_array() else {
                    return Some(false);
                };
                let len = arr.len() as u64;
                if !av.min_items.is_none_or(|min| len >= min)
                    || !av.max_items.is_none_or(|max| len <= max)
                {
                    return Some(false);
                }
                if av.unique_items == Some(true) {
                    for i in 0..arr.len() {
                        for j in (i + 1)..arr.len() {
                            if arr[i] == arr[j] {
                                return Some(false);
                            }
                        }
                    }
                }
                // Validate prefix_items first, then items for the remainder.
                let prefix = av.prefix_items.as_deref().unwrap_or(&[]);
                for (item, schema_ref) in arr.iter().zip(prefix) {
                    if !child(item, schema_ref)? {
                        return Some(false);
                    }
                }
                if let Some(items_ref) = &av.items {
                    for item in arr.iter().skip(prefix.len()) {
                        if !child(item, items_ref)? {
                            return Some(false);
                        }
                    }
                }
                true
            }

            SchemaletDetails::Value(SchemaletValue::Object(ov)) => {
                let Some(obj) = constant.as_object() else {
                    return Some(false);
                };
                // Required properties must be present.
                if ov.required.iter().any(|req| !obj.contains_key(req)) {
                    return Some(false);
                }
                for (key, value) in obj {
                    let schema_ref = match ov.properties.get(key) {
                        Some(schema_ref) => schema_ref,
                        None => match &ov.additional_properties {
                            Some(schema_ref) => schema_ref,
                            None => continue,
                        },
                    };
                    if !child(value, schema_ref)? {
                        return Some(false);
                    }
                }
                true
            }

            _ => return None,
        })
    }
}

fn all_types() -> BTreeSet<SchemaletType> {
    use SchemaletType::*;
    BTreeSet::from([Boolean, Array, Object, String, Integer, Number, Null])
}

/// The type of a form, when it has exactly one.
pub(super) fn type_of(details: &SchemaletDetails) -> Option<SchemaletType> {
    match details {
        SchemaletDetails::Constant(value) => Some(match value {
            serde_json::Value::Null => SchemaletType::Null,
            serde_json::Value::Bool(_) => SchemaletType::Boolean,
            serde_json::Value::Number(n) if n.is_i64() || n.is_u64() => SchemaletType::Integer,
            serde_json::Value::Number(_) => SchemaletType::Number,
            serde_json::Value::String(_) => SchemaletType::String,
            serde_json::Value::Array(_) => SchemaletType::Array,
            serde_json::Value::Object(_) => SchemaletType::Object,
        }),
        SchemaletDetails::Value(value) => Some(match value {
            SchemaletValue::Boolean => SchemaletType::Boolean,
            SchemaletValue::Array(_) => SchemaletType::Array,
            SchemaletValue::Object(_) => SchemaletType::Object,
            SchemaletValue::String(_) => SchemaletType::String,
            SchemaletValue::Integer(_) => SchemaletType::Integer,
            SchemaletValue::Number(_) => SchemaletType::Number,
            SchemaletValue::Null => SchemaletType::Null,
        }),
        _ => None,
    }
}

/// Equal types are compatible, and so are integer and number.
pub(super) fn compatible_types(a: SchemaletType, b: SchemaletType) -> bool {
    use SchemaletType::*;
    a == b || matches!((a, b), (Integer, Number) | (Number, Integer))
}
