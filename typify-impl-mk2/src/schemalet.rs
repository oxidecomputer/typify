use std::{collections::BTreeMap, fmt::Display, ops::Deref};

use serde::Serialize;

use crate::{
    bundler::Resolved,
    schema::{bootstrap, json_schema_2020_12},
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SchemaRef {
    Id(String),
    Partial(String, String),

    // TODO Could this be yes/no?
    Merge(Vec<SchemaRef>),
    YesNo {
        yes: Box<SchemaRef>,
        no: Vec<SchemaRef>,
    },
    Child(Box<SchemaRef>, String),
    Box(Box<SchemaRef>),
}

impl SchemaRef {
    /// Whether the schema layer or the normalizer made this ref up. An `Id`
    /// is the author's and names a type; every other form is scaffolding
    /// that stays in the final graph only when its node is a form of its
    /// own.
    pub fn is_synthetic(&self) -> bool {
        !matches!(self, SchemaRef::Id(_))
    }

    pub fn partial(&self, part: &str) -> Self {
        let SchemaRef::Id(id) = self else { panic!() };
        SchemaRef::Partial(id.clone(), part.to_string())
    }

    pub fn append(&self, fragment: &str) -> Self {
        let SchemaRef::Id(id) = self else { panic!() };
        SchemaRef::Id(format!("{id}/{fragment}"))
    }

    pub fn id(&self) -> String {
        let SchemaRef::Id(id) = self else { panic!() };
        id.clone()
    }
}

impl Display for SchemaRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SchemaRef::Id(id) => f.write_str(id),
            SchemaRef::Partial(id, part) => {
                f.write_str(id)?;
                f.write_str(" @@ ")?;
                f.write_str(part)
            }
            SchemaRef::Merge(schema_refs) => {
                f.write_str("<merge> [\n")?;
                for schema_ref in schema_refs {
                    f.write_str("  ")?;
                    schema_ref.fmt(f)?;
                    f.write_str("\n")?;
                }
                f.write_str("]")
            }
            SchemaRef::YesNo { yes, no } => {
                f.write_str("<yes/no> [\n  ")?;
                yes.fmt(f)?;
                f.write_str("\n")?;
                for schema_ref in no {
                    f.write_str("  ")?;
                    schema_ref.fmt(f)?;
                    f.write_str("\n")?;
                }
                f.write_str("]")
            }
            SchemaRef::Box(id) => {
                f.write_str("box@")?;
                id.fmt(f)
            }
            SchemaRef::Child(schema_ref, fragment) => {
                schema_ref.fmt(f)?;
                f.write_str(" => ")?;
                f.write_str(fragment)
            }
        }
    }
}

impl Serialize for SchemaRef {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let s = self.to_string();
        s.serialize(serializer)
    }
}

/// A Schemalet is a self-contained, bounded schema that references any
/// subordinate schemas rather than including them inline.
#[derive(Serialize, Debug, Clone)]
pub struct Schemalet {
    #[serde(flatten)]
    pub metadata: SchemaletMetadata,
    pub details: SchemaletDetails,
}

#[derive(Default, Serialize, Debug, Clone)]
pub struct SchemaletMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<serde_json::Value>,
    // 3/7/2026
    // Shouldn't default be in here somewhere?
}

impl SchemaletMetadata {
    /// Nothing the policy pass would want to keep.
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.examples.is_empty()
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum SchemaletDetails {
    // Native
    Anything,
    Nothing,

    // Subschemas
    OneOf(Vec<SchemaRef>),
    AnyOf(Vec<SchemaRef>),
    /// The members of an `allOf`, or the component groups of one schema
    /// object (its own keywords, its `allOf`, its `anyOf`, its reference,
    /// its enum), merged. `unevaluatedProperties` and `unevaluatedItems`
    /// apply after the members are merged, to whatever no member
    /// evaluated; they stay here until then because the object's own
    /// `Value` cannot apply them while it is waiting on its siblings.
    AllOf {
        subs: Vec<SchemaRef>,
        unevaluated_properties: Option<SchemaRef>,
        unevaluated_items: Option<SchemaRef>,
    },
    Not(SchemaRef),
    IfThen(SchemaRef, SchemaRef),
    IfThenElse(SchemaRef, SchemaRef, SchemaRef),

    // Raw references
    RawRef(String),
    RawDynamicRef(String),

    // Singular forms
    Constant(serde_json::Value),
    Value(SchemaletValue),

    // Synthetic
    ExclusiveOneOf(Vec<SchemaRef>),
    ResolvedRef(SchemaRef),
    ResolvedDynamicRef(SchemaRef),
    YesNo {
        yes: SchemaRef,
        no: Vec<SchemaRef>,
    },
    StringOf(SchemaRef),
    Wrapper(SchemaRef),
}

impl SchemaletDetails {
    /// An `allOf` with no `unevaluatedProperties` or `unevaluatedItems`.
    pub fn all_of(subs: Vec<SchemaRef>) -> Self {
        Self::AllOf {
            subs,
            unevaluated_properties: None,
            unevaluated_items: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct SchemaletValueString {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pattern: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub format: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct SchemaletValueInteger {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<serde_json::Number>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusive_minimum: Option<serde_json::Number>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct SchemaletValueNumber {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusive_minimum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusive_maximum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple_of: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub enum SchemaletValue {
    Boolean,
    Array(SchemaletValueArray),
    Object(SchemaletValueObject),
    String(SchemaletValueString),
    Integer(SchemaletValueInteger),
    Number(SchemaletValueNumber),
    Null,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SchemaletType {
    Boolean,
    Array,
    Object,
    String,
    Integer,
    Number,
    Null,
}

impl SchemaletType {
    pub(crate) fn variant_name(&self) -> &'static str {
        match self {
            SchemaletType::Boolean => "Boolean",
            SchemaletType::Array => "Array",
            SchemaletType::Object => "Object",
            SchemaletType::String => "String",
            SchemaletType::Integer => "Integer",
            SchemaletType::Number => "Number",
            SchemaletType::Null => "Null",
        }
    }
}

// TODO don't worry about naming for now, but this will probably be the most
// relevant output type
#[derive(Serialize, Debug, Clone)]
pub struct CanonicalSchemalet {
    #[serde(flatten)]
    pub metadata: SchemaletMetadata,
    pub details: CanonicalSchemaletDetails,
}

impl Deref for CanonicalSchemalet {
    type Target = CanonicalSchemaletDetails;

    fn deref(&self) -> &Self::Target {
        &self.details
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum CanonicalSchemaletDetails {
    Anything,
    Nothing,
    Constant(serde_json::Value),
    // TODO 6/14/2025 not 100% sure where this is going to be used, but it
    // might be interesting
    // TODO 6/14/2025 yeah this is going to be important: we're going to want
    // to make sure we don't lose description data e.g. so that a struct field
    // has a comment and so does its type. We'll want to keep metadata. Typify
    // will need to deal with it by walking this linked list.
    Reference(SchemaRef),
    // TODO 6/30/2025 What I'm going to do is use "Reference" to indicate some
    // indirection in the original schema and <whatever this is called> to
    // indicate merely an internal node.
    Note(SchemaRef),
    ExclusiveOneOf {
        /// Component subschemas.
        subschemas: Vec<SchemaRef>,
    },
    // TODO 6/14/2025 This is wrong. I know I'm going to need constraints (both
    // affirmative and negative), and we need to handle constant values more
    // similarly, etc. Also "Anything", but we'll roll with that.
    Value(SchemaletValue),
}

// TODO 6/28/2025
// Rather than having properties, required, additionalProperties,
// patternProperties, propertyNames, unevaluatedProperties... I think I can
// convey the information I need with orthogonal concepts:
// - fields: array of properties with a boolean for required
// - more fields: array of pairs of key/value schema references
// - extras allowed: true/false
//
// The idea is that I can avoid the miasma of overlapping ideas and simplify
// type generation. Fields become fields in a struct; each value of the more
// fields array becomes a flattened structure; extras allowed informs serde
// policy regarding additional fields.

#[derive(Default, Debug, Clone, Serialize)]
pub struct SchemaletValueObject {
    pub properties: BTreeMap<String, SchemaRef>,

    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub required: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_properties: Option<SchemaRef>,

    /// Implied that it's a string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_names: Option<SchemaRef>,

    /// Map from a regex to a schema
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern_properties: Option<BTreeMap<String, SchemaRef>>,
}

// pub struct CanonicalSchemaletValueObject {
//     pub fixed_properties: BTreeMap<String, CanonicalSchemaletValueObjectFixed>,

//     /// Note that these may be overlapping
//     pub more_properties: Vec<CanonicalSchemaletValueObjectMore>,

//     pub allow_unknown: bool,
// }
// pub struct CanonicalSchemaletValueObjectFixed {
//     pub id: SchemaRef,
//     pub required: bool,
// }
// pub struct CanonicalSchemaletValueObjectMore {
//     pub key: SchemaRef,
//     pub value: SchemaRef,
// }

#[derive(Debug, Clone, Serialize, Default)]
pub struct SchemaletValueArray {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<SchemaRef>,
    // TODO 1/10/2026 maybe this doesn't need to be an option and could just be
    // an empty array if not specified?
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix_items: Option<Vec<SchemaRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_items: Option<bool>,
}

impl Schemalet {
    pub fn new(details: SchemaletDetails, metadata: SchemaletMetadata) -> Self {
        Self { metadata, details }
    }

    pub fn from_details(details: SchemaletDetails) -> Self {
        Self {
            metadata: Default::default(),
            details,
        }
    }

    pub(crate) fn children(&self) -> Vec<SchemaRef> {
        match &self.details {
            SchemaletDetails::Anything => Vec::new(),
            SchemaletDetails::Nothing => Vec::new(),
            SchemaletDetails::OneOf(schema_refs) | SchemaletDetails::AnyOf(schema_refs) => {
                schema_refs.clone()
            }
            SchemaletDetails::AllOf {
                subs,
                unevaluated_properties,
                unevaluated_items,
            } => subs
                .iter()
                .chain(unevaluated_properties)
                .chain(unevaluated_items)
                .cloned()
                .collect(),

            SchemaletDetails::Not(schema_ref) => vec![schema_ref.clone()],

            SchemaletDetails::IfThen(schema_ref, schema_ref1) => {
                vec![schema_ref.clone(), schema_ref1.clone()]
            }
            SchemaletDetails::IfThenElse(schema_ref, schema_ref1, schema_ref2) => {
                vec![schema_ref.clone(), schema_ref1.clone(), schema_ref2.clone()]
            }
            SchemaletDetails::RawRef(_) | SchemaletDetails::RawDynamicRef(_) => vec![],
            SchemaletDetails::Constant(_) => vec![],
            SchemaletDetails::Value(schemalet_value) => match schemalet_value {
                SchemaletValue::Boolean
                | SchemaletValue::Integer(_)
                | SchemaletValue::Number(_)
                | SchemaletValue::Null => Vec::new(),
                SchemaletValue::String(_) => Vec::new(),

                SchemaletValue::Array(array) => array
                    .items
                    .iter()
                    .chain(array.prefix_items.iter().flatten())
                    .cloned()
                    .collect(),
                SchemaletValue::Object(obj) => obj
                    .properties
                    .values()
                    .chain(obj.additional_properties.iter())
                    .chain(obj.property_names.iter())
                    .chain(obj.pattern_properties.iter().flat_map(|map| map.values()))
                    .cloned()
                    .collect(),
            },
            SchemaletDetails::ExclusiveOneOf(schema_refs) => schema_refs.clone(),
            SchemaletDetails::ResolvedRef(schema_ref)
            | SchemaletDetails::ResolvedDynamicRef(schema_ref) => vec![schema_ref.clone()],
            SchemaletDetails::YesNo { yes, no } => {
                let mut result = Vec::new();
                result.push(yes.clone());
                result.extend(no.iter().cloned());
                result
            }
            SchemaletDetails::StringOf(schema_ref) => vec![schema_ref.clone()],
            SchemaletDetails::Wrapper(schema_ref) => vec![schema_ref.clone()],
        }
    }
}

pub fn to_schemalets(resolved: &Resolved<'_>) -> anyhow::Result<Vec<(SchemaRef, Schemalet)>> {
    match resolved.schema {
        "bootstrap" => bootstrap::to_schemalets(resolved),
        "https://json-schema.org/draft/2020-12/schema" => {
            json_schema_2020_12::to_schemalets(resolved)
        }
        "https://json-schema.org/draft/2019-09/schema" => bootstrap::to_schemalets(resolved),
        _ => todo!(),
    }
}
