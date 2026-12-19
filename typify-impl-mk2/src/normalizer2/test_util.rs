//! Builders generating schemalet graphs for testing.
//!
//! A graph is built from pairs of Ids and Schemalets; the latter is built
//! using other helpers in this file.
//!
//! ```ignore
//! let n = graph(
//!     [
//!         ("a", object().property("x", "X").required("x")),
//!         ("b", string().pattern("^a")),
//!         ("X", anything()),
//!     ],
//!     &["X"],
//! );
//! ```

use std::collections::BTreeMap;

use crate::{
    normalizer2::{Normalizer2, Observation},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletValue},
};

pub(super) fn id(name: &str) -> SchemaRef {
    SchemaRef::Id(name.to_string())
}

/// A graph of named nodes with the given ones already known to be
/// satisfiable. Nodes that are `Nothing` need no entry: their form says so.
pub(super) fn graph<'a>(
    nodes: impl IntoIterator<Item = (&'a str, SchemaletDetails)>,
    satisfiable: &[&str],
) -> Normalizer2 {
    let mut normalizer = Normalizer2::default();
    for (name, details) in nodes {
        normalizer
            .graph
            .nodes
            .insert(id(name), Schemalet::from_details(details));
    }
    for name in satisfiable {
        normalizer
            .observations
            .insert(id(name), vec![Observation::Satisfiable]);
    }
    normalizer
}

fn ids(names: &[&str]) -> Vec<SchemaRef> {
    names.iter().map(|name| id(name)).collect()
}

pub(super) fn anything() -> SchemaletDetails {
    SchemaletDetails::Anything
}

pub(super) fn nothing() -> SchemaletDetails {
    SchemaletDetails::Nothing
}

pub(super) fn constant(value: serde_json::Value) -> SchemaletDetails {
    SchemaletDetails::Constant(value)
}

pub(super) fn boolean() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Boolean)
}

pub(super) fn null() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Null)
}

pub(super) fn object() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Object(Default::default()))
}

pub(super) fn array() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Array(Default::default()))
}

pub(super) fn string() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::String(Default::default()))
}

pub(super) fn integer() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Integer(Default::default()))
}

pub(super) fn number() -> SchemaletDetails {
    SchemaletDetails::Value(SchemaletValue::Number(Default::default()))
}

pub(super) fn reference(target: &str) -> SchemaletDetails {
    SchemaletDetails::ResolvedRef(id(target))
}

pub(super) fn dynamic_reference(target: &str) -> SchemaletDetails {
    SchemaletDetails::ResolvedDynamicRef(id(target))
}

pub(super) fn wrapper(target: &str) -> SchemaletDetails {
    SchemaletDetails::Wrapper(id(target))
}

pub(super) fn xor(members: &[&str]) -> SchemaletDetails {
    SchemaletDetails::ExclusiveOneOf(ids(members))
}

pub(super) fn any_of(members: &[&str]) -> SchemaletDetails {
    SchemaletDetails::AnyOf(ids(members))
}

pub(super) fn one_of(members: &[&str]) -> SchemaletDetails {
    SchemaletDetails::OneOf(ids(members))
}

pub(super) fn all_of(members: &[&str]) -> SchemaletDetails {
    SchemaletDetails::all_of(ids(members))
}

/// Each keyword method edits the form it belongs to.
macro_rules! on {
    ($self:ident, $variant:ident, |$value:ident| $body:expr) => {{
        let SchemaletDetails::Value(SchemaletValue::$variant(mut $value)) = $self else {
            panic!(
                "{} applies to a {} value, not {:?}",
                stringify!($body),
                stringify!($variant),
                $self
            );
        };
        $body;
        SchemaletDetails::Value(SchemaletValue::$variant($value))
    }};
}

impl SchemaletDetails {
    // Object keywords.

    pub(super) fn property(self, name: &str, target: &str) -> Self {
        on!(self, Object, |o| o
            .properties
            .insert(name.to_string(), id(target)))
    }

    pub(super) fn required(self, name: &str) -> Self {
        on!(self, Object, |o| o.required.push(name.to_string()))
    }

    pub(super) fn additional(self, target: &str) -> Self {
        on!(self, Object, |o| o.additional_properties = Some(id(target)))
    }

    pub(super) fn pattern_property(self, pattern: &str, target: &str) -> Self {
        on!(self, Object, |o| o
            .pattern_properties
            .get_or_insert_with(BTreeMap::new)
            .insert(pattern.to_string(), id(target)))
    }

    pub(super) fn property_names(self, target: &str) -> Self {
        on!(self, Object, |o| o.property_names = Some(id(target)))
    }

    // Array keywords.

    pub(super) fn items(self, target: &str) -> Self {
        on!(self, Array, |a| a.items = Some(id(target)))
    }

    pub(super) fn prefix(self, targets: &[&str]) -> Self {
        on!(self, Array, |a| a.prefix_items = Some(ids(targets)))
    }

    pub(super) fn min_items(self, n: u64) -> Self {
        on!(self, Array, |a| a.min_items = Some(n))
    }

    pub(super) fn max_items(self, n: u64) -> Self {
        on!(self, Array, |a| a.max_items = Some(n))
    }

    pub(super) fn unique(self) -> Self {
        on!(self, Array, |a| a.unique_items = Some(true))
    }

    // String keywords.

    pub(super) fn pattern(self, pattern: &str) -> Self {
        on!(self, String, |s| s.pattern.push(pattern.to_string()))
    }

    pub(super) fn format(self, format: &str) -> Self {
        on!(self, String, |s| s.format.push(format.to_string()))
    }

    pub(super) fn min_length(self, n: u64) -> Self {
        on!(self, String, |s| s.min_length = Some(n))
    }

    pub(super) fn max_length(self, n: u64) -> Self {
        on!(self, String, |s| s.max_length = Some(n))
    }

    // Integer and number keywords. An integer bound is given as an i64 and
    // a number bound as an f64; `minimum` and `exclusive_minimum` exist on
    // both forms and take either.

    pub(super) fn minimum(self, n: impl Into<Bound>) -> Self {
        match (self, n.into()) {
            (SchemaletDetails::Value(SchemaletValue::Integer(mut i)), Bound::Integer(n)) => {
                i.minimum = Some(n.into());
                SchemaletDetails::Value(SchemaletValue::Integer(i))
            }
            (SchemaletDetails::Value(SchemaletValue::Number(mut f)), Bound::Number(n)) => {
                f.minimum = Some(n);
                SchemaletDetails::Value(SchemaletValue::Number(f))
            }
            (other, n) => panic!("minimum({n:?}) does not apply to {other:?}"),
        }
    }

    pub(super) fn exclusive_minimum(self, n: impl Into<Bound>) -> Self {
        match (self, n.into()) {
            (SchemaletDetails::Value(SchemaletValue::Integer(mut i)), Bound::Integer(n)) => {
                i.exclusive_minimum = Some(n.into());
                SchemaletDetails::Value(SchemaletValue::Integer(i))
            }
            (SchemaletDetails::Value(SchemaletValue::Number(mut f)), Bound::Number(n)) => {
                f.exclusive_minimum = Some(n);
                SchemaletDetails::Value(SchemaletValue::Number(f))
            }
            (other, n) => panic!("exclusive_minimum({n:?}) does not apply to {other:?}"),
        }
    }

    pub(super) fn maximum(self, n: f64) -> Self {
        on!(self, Number, |f| f.maximum = Some(n))
    }

    pub(super) fn exclusive_maximum(self, n: f64) -> Self {
        on!(self, Number, |f| f.exclusive_maximum = Some(n))
    }

    pub(super) fn multiple_of(self, n: f64) -> Self {
        on!(self, Number, |f| f.multiple_of = Some(n))
    }
}

#[derive(Debug)]
pub(super) enum Bound {
    Integer(i64),
    Number(f64),
}

impl From<i64> for Bound {
    fn from(n: i64) -> Self {
        Bound::Integer(n)
    }
}

impl From<f64> for Bound {
    fn from(n: f64) -> Self {
        Bound::Number(n)
    }
}
