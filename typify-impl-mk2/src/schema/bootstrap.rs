//!  bootstrapping schema

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Deref,
};

use serde::{Deserialize, Serialize};

use crate::{
    bundler::{Document, DocumentId, Error, Resolved, SchemaKind},
    schema::util::{ObjectOrBool, WorkQueue},
    schemalet::{self, SchemaletValueString},
};

type SchemaOrBool = ObjectOrBool<Schema>;

#[derive(Clone, Debug, Deserialize, Serialize)]
// We're going to deny unknown fields to avoid being surprised by schemas that
// don't adhere to this subset. For "real" schemas we'll permit unknown fields,
// per the spec.
#[serde(deny_unknown_fields)]
pub struct Schema {
    #[serde(
        rename = "$schema",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    schema: Option<String>,
    #[serde(
        rename = "$id",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    id: Option<String>,

    // 2020-12 and later
    #[serde(
        rename = "$dynamicAnchor",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    dynamic_anchor: Option<String>,
    #[serde(
        rename = "$dynamicRef",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    dynamic_ref: Option<String>,

    // 2019-09 only
    #[serde(
        rename = "$recursiveAnchor",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    recursive_anchor: Option<bool>,
    #[serde(
        rename = "$recursiveRef",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    recursive_ref: Option<String>,

    #[serde(
        rename = "$ref",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    r#ref: Option<String>,
    #[serde(
        rename = "$vocabulary",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    // TODO ignoring the validation of this one for now, and just using Value.
    vocabulary: Option<serde_json::Value>,
    #[serde(
        rename = "$comment",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    comment: Option<String>,
    // TODO I wonder if I should ignore defs since we never look at them?
    #[serde(rename = "$defs", default, skip_serializing_if = "BTreeMap::is_empty")]
    defs: BTreeMap<String, SchemaOrBool>,

    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    title: Option<String>,

    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    r#type: Option<Type>,

    // Objects
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    properties: BTreeMap<String, SchemaOrBool>,
    #[serde(
        rename = "additionalProperties",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    additional_properties: Option<SchemaOrBool>,
    #[serde(
        rename = "propertyNames",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    property_names: Option<SchemaOrBool>,

    // Arrays
    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    items: Option<SchemaOrBool>,
    #[serde(
        rename = "minItems",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    min_items: Option<u64>,
    #[serde(
        rename = "uniqueItems",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    unique_items: Option<bool>,

    // Subschemas
    #[serde(
        rename = "allOf",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    all_of: Option<NonEmpty<Vec<SchemaOrBool>>>,
    #[serde(
        rename = "anyOf",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    any_of: Option<NonEmpty<Vec<SchemaOrBool>>>,

    // Strings
    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    pattern: Option<String>,

    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    format: Option<String>,

    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    deprecated: Option<bool>,
    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    default: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    r#enum: Option<Vec<serde_json::Value>>,

    // In the real schema these probably need to be something that can handle
    // integers and floats, but an i64 here is fine for the bootstrap schema.
    #[serde(
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    minimum: Option<i64>,
    #[serde(
        rename = "exclusiveMinimum",
        default,
        deserialize_with = "json_serde::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    exclusive_minimum: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
enum Type {
    Single(SimpleType),
    Array(NonEmpty<BTreeSet<SimpleType>>),
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum SimpleType {
    Array,
    Boolean,
    Integer,
    Null,
    Number,
    Object,
    String,
}

#[derive(Clone, Debug)]
struct NonEmpty<T>(T);

impl<T> Deref for NonEmpty<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> Serialize for NonEmpty<T>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de, T> Deserialize<'de> for NonEmpty<T>
where
    T: Deserialize<'de> + IsEmpty,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::try_from(T::deserialize(deserializer).unwrap())
            .map_err(|msg| <D::Error as serde::de::Error>::invalid_length(0, &msg))
    }
}

impl<T> NonEmpty<T>
where
    T: IsEmpty,
{
    // TODO TryFrom
    pub fn try_from(values: T) -> Result<Self, &'static str> {
        if values.is_empty() {
            Err("at least one item is required")
        } else {
            Ok(Self(values))
        }
    }

    pub fn into_inner(self) -> T {
        self.0
    }

    pub fn as_inner(&self) -> &T {
        &self.0
    }
}

trait IsEmpty {
    fn is_empty(&self) -> bool;
}

impl<T> IsEmpty for Vec<T> {
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }
}
impl<T> IsEmpty for BTreeSet<T> {
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }
}

impl SchemaOrBool {
    fn iter_schema_impl(&self, path: String) -> impl Iterator<Item = (String, &Schema)> {
        let ss = match self {
            SchemaOrBool::Object(schema) => schema.iter_schema_impl(path).collect(),
            SchemaOrBool::Bool(_) => vec![],
        };
        ss.into_iter()
    }

    fn walk_schemas(&self, path: String) {
        match self {
            SchemaOrBool::Object(schema) => schema.walk_schemas(path),
            SchemaOrBool::Bool(_) => (),
        }
    }
}

impl Schema {
    pub fn iter_schema(&self) -> impl Iterator<Item = (String, &Self)> {
        self.iter_schema_impl(String::new())
    }

    fn iter_schema_impl(&self, path: String) -> impl Iterator<Item = (String, &Self)> {
        let Self {
            defs,
            properties,
            all_of,
            any_of,
            items,
            additional_properties,
            ..
        } = self;
        let mut out = Vec::new();
        out.push((path.clone(), self));
        all_of
            .iter()
            .flat_map(|x| x.as_inner().iter())
            .enumerate()
            .for_each(|(ii, schema)| {
                let path = format!("{path}/allOf/{ii}");
                out.extend(schema.iter_schema_impl(path))
            });
        any_of
            .iter()
            .flat_map(|x| x.as_inner().iter())
            .enumerate()
            .for_each(|(ii, schema)| {
                let path = format!("{path}/anyOf/{ii}");
                out.extend(schema.iter_schema_impl(path))
            });
        items.iter().for_each(|schema| {
            out.extend(schema.iter_schema_impl(format!("{path}/items")));
        });
        additional_properties.iter().for_each(|schema| {
            out.extend(schema.iter_schema_impl(format!("{path}/additionalProperties")));
        });
        properties.iter().for_each(|(name, schema)| {
            out.extend(schema.iter_schema_impl(format!("{path}/properties/{name}")));
        });
        defs.iter().for_each(|(name, schema)| {
            out.extend(schema.iter_schema_impl(format!("{path}/$defs/{name}")));
        });
        out.into_iter()
    }
    pub fn walk_schemas(&self, path: String) {
        let Self {
            dynamic_anchor,
            dynamic_ref,
            r#ref,
            defs,
            properties,
            all_of,
            any_of,
            items,
            additional_properties,
            ..
        } = self;

        println!("path: {path}");
        if let Some(dynamic_anchor) = dynamic_anchor {
            println!("dyn anch {}", dynamic_anchor);
        }
        if let Some(dynamic_ref) = dynamic_ref {
            println!("dyn ref {}", dynamic_ref);
        }
        if let Some(reff) = r#ref {
            println!("ref {}", reff);
        }

        all_of
            .iter()
            .flat_map(|x| x.as_inner().iter())
            .enumerate()
            .for_each(|(ii, schema)| {
                schema.walk_schemas(format!("{path}/allOf/{ii}"));
            });
        any_of
            .iter()
            .flat_map(|x| x.as_inner().iter())
            .enumerate()
            .for_each(|(ii, schema)| {
                schema.walk_schemas(format!("{path}/anyOf/{ii}"));
            });
        items.iter().for_each(|schema| {
            schema.walk_schemas(format!("{path}/items"));
        });
        additional_properties.iter().for_each(|schema| {
            schema.walk_schemas(format!("{path}/additionalProperties"));
        });
        properties.iter().for_each(|(name, schema)| {
            schema.walk_schemas(format!("{path}/properties/{name}"));
        });
        defs.iter().for_each(|(name, schema)| {
            schema.walk_schemas(format!("{path}/$defs/{name}"));
        });
    }

    pub(crate) fn populate_document(document: &mut Document) {
        let schema = Schema::deserialize(&document.content)
            .unwrap_or_else(|e| panic!("failed to parse '{}': {}", document.id, e));

        println!("populate_document {:?}", schema.id);

        for (path, ss) in schema.iter_schema() {
            let Self {
                dynamic_anchor,
                dynamic_ref,
                r#ref,
                ..
            } = ss;
            if let Some(dynamic_anchor) = dynamic_anchor {
                println!("dyn anch {} => {}", dynamic_anchor, path);
            }
            if let Some(dynamic_ref) = dynamic_ref {
                println!("dyn ref {}", dynamic_ref);
            }
            if let Some(reff) = r#ref {
                println!("ref {}", reff);
            }
        }
    }
}
impl SchemaKind for Schema {
    fn make_document(value: serde_json::Value) -> Result<Document, Error> {
        let doc = Schema::deserialize(&value)
            .map_err(|e| Error::deserialization_error("unknown", &e.to_string()))?;

        // TODO what to do if there's no $id?
        let id = doc
            .id
            .clone()
            .unwrap_or_else(|| "http://localhost/".to_string());
        // TODO ditto the schema value
        let schema = doc.schema.clone().unwrap_or_default();

        let mut dyn_anchors = doc
            .iter_schema()
            .filter_map(|(path, subschema)| {
                subschema
                    .dynamic_anchor
                    .as_ref()
                    .map(|dd| (dd.clone(), path.clone()))
            })
            .collect::<BTreeMap<String, String>>();

        if let Some(true) = doc.recursive_anchor {
            // We use the string "#recursive" because that is not a valid value
            // for $dynamicAnchor.
            dyn_anchors.insert("#recursive".to_string(), "".to_string());
        }

        let document = Document {
            id: DocumentId::from_str(&id),
            content: value,
            schema,
            anchors: Default::default(),
            dyn_anchors,
        };
        Ok(document)
    }

    // TODO keeping this around; I'm killing the idea of a generic schema
    // 12/15/2024, but we'll probably bring it back.
    // pub(crate) fn to_generic(bundler: &Bundle, context: Context, value: &serde_json::Value) {
    //     let schema = Schema::deserialize(value).unwrap();

    //     // TODO
    //     // I think the goal here was to convert relative references into
    //     // absolute references. Presumably the idea is to deal with dynamic
    //     // references as well.
    //     for (path, schema) in schema.iter_schema() {
    //         if let Some(reference) = &schema.r#ref {
    //             let Resolved {
    //                 context,
    //                 value,
    //                 schema,
    //             } = bundler.resolve(&context, reference).unwrap();
    //         }
    //     }
    // }
}

// fn subschema_list<'a>(
//     path: &'static str,
//     subschemas: &'a [ObjectOrBool<Schema>],
//     work: &mut Vec<(ir::SchemaRef, &'a ObjectOrBool<Schema>)>,
//     resolved: &Resolved<'_>,
// ) -> Vec<ir::SchemaRef> {
//     subschemas
//         .iter()
//         .enumerate()
//         .map(|(index, ao_schema)| {
//             let key =
//                 ir::SchemaRef::Where(format!("{}#/{}/{}", resolved.context.location, path, index));
//             work.push((key.clone(), ao_schema));
//             key
//         })
//         .collect()
// }

// // impl SchemaOrBool {
// //     fn convert(self) -> ObjectOrBool<ir::Schema> {
// //         match self {
// //             // TODO interesting
// //             ObjectOrBool::Bool(b) => ObjectOrBool::Bool(b),
// //             ObjectOrBool::Object(s) => ObjectOrBool::Object(s.convert().into()),
// //         }
// //     }
// // }

// pub(crate) fn xxx_to_ir2(
//     resolved: &Resolved<'_>,
// ) -> anyhow::Result<Vec<(ir2::SchemaRef, ir2::Schema)>> {
//     let bootstrap_schema = SchemaOrBool::deserialize(resolved.value)?;

//     let mut input = vec![(resolved.context.location.to_string(), &bootstrap_schema)];
//     let mut output = Vec::new();

//     while let Some((id, bootstrap_subschema)) = input.pop() {
//         bootstrap_subschema.to_ir2(&mut input, &mut output, &id)?;
//     }

//     Ok(output)
// }

// impl SchemaOrBool {
//     fn to_ir2<'a>(
//         &'a self,
//         input: &mut Vec<(String, &'a SchemaOrBool)>,
//         output: &mut Vec<(ir2::SchemaRef, ir2::Schema)>,
//         id: &String,
//     ) -> anyhow::Result<()> {
//         match self {
//             ObjectOrBool::Bool(value) => {
//                 let ir = if *value {
//                     ir2::Schema::Anything
//                 } else {
//                     ir2::Schema::Nothing
//                 };
//                 output.push((ir2::SchemaRef::Id(id.clone()), ir));
//                 Ok(())
//             }
//             ObjectOrBool::Object(schema) => schema.to_ir2(input, output, id),
//         }
//     }
// }

// impl Schema {
//     fn to_ir2<'a>(
//         &'a self,
//         input: &mut Vec<(String, &'a SchemaOrBool)>,
//         output: &mut Vec<(ir2::SchemaRef, ir2::Schema)>,
//         id: &String,
//     ) -> anyhow::Result<()> {
//         println!();
//         println!("subschema");
//         println!("{}", serde_json::to_string_pretty(self).unwrap());
//         let Self {
//             schema: _,
//             id: _,
//             dynamic_anchor: _,
//             dynamic_ref,
//             r#ref,
//             vocabulary: _,
//             comment: _,
//             defs: _,
//             title: _,
//             r#type,
//             properties: _,
//             additional_properties: _,
//             property_names: _,
//             items: _,
//             min_items: _,
//             unique_items: _,
//             all_of,
//             any_of,
//             pattern: _,
//             format: _,
//             deprecated: _,
//             default: _,
//             r#enum,
//             minimum: _,
//             exclusive_minimum: _,
//         } = self;

//         let value = match r#type {
//             Some(Type::Array(types)) => {
//                 let mut subtypes = Vec::new();
//                 for tt in types.iter() {
//                     let (schema_ref, ir) = self.to_ir2_for_type(input, id, tt)?;
//                     output.push((schema_ref.clone(), ir));
//                     subtypes.push(schema_ref);
//                 }

//                 let value_id = ir2::SchemaRef::Partial(id.clone(), "value".to_string());
//                 Some((value_id, ir2::Schema::ExclusiveOneOf(subtypes)))
//             }
//             Some(Type::Single(tt)) => Some(self.to_ir2_for_type(input, id, tt)?),
//             None => None,
//         };

//         let all_of =
//             Self::to_ir2_subschemas(input, id, "allOf", ir2::Schema::AllOf, all_of.as_ref());
//         let any_of =
//             Self::to_ir2_subschemas(input, id, "anyOf", ir2::Schema::AnyOf, any_of.as_ref());

//         let subref = r#ref.as_ref().map(|subref| {
//             let xxx = Bundle::canonicalize_ref(id, subref);
//             let value_id = ir2::SchemaRef::Partial(id.clone(), "$ref".to_string());
//             let ir = ir2::Schema::DollarRef(xxx);
//             (value_id, ir)
//         });
//         let dynref = dynamic_ref.clone().map(|subref| {
//             let value_id = ir2::SchemaRef::Partial(id.clone(), "$dynamicRef".to_string());
//             let ir = ir2::Schema::DynamicRef(subref);
//             (value_id, ir)
//         });

//         let enumerated_values = r#enum.as_ref().map(|values| {
//             let xxx = values
//                 .iter()
//                 .enumerate()
//                 .map(|(ii, value)| {
//                     let schema_id = format!("{id}/enum/{ii}");
//                     let schema_ref = ir2::SchemaRef::Id(schema_id);
//                     let schema = ir2::Schema::Constant(ir2::Constant(value.clone()));
//                     output.push((schema_ref.clone(), schema));
//                     schema_ref
//                 })
//                 .collect();
//             let id = ir2::SchemaRef::Id(format!("{id}/enum"));
//             let ir = ir2::Schema::ExclusiveOneOf(xxx);
//             (id, ir)
//         });

//         let everything = [value, all_of, any_of, subref, dynref, enumerated_values]
//             .into_iter()
//             .flatten()
//             .collect::<Vec<_>>();
//         let output_ref = ir2::SchemaRef::Id(id.clone());

//         let ir = match everything.len() {
//             0 => {
//                 // TODO this should probably turn into ir2::Schema::Anything
//                 panic!("nada");
//             }
//             1 => {
//                 let (_, ir) = everything.into_iter().next().unwrap();
//                 ir
//             }
//             _ => {
//                 let ir = ir2::Schema::AllOf(
//                     everything
//                         .iter()
//                         .map(|(schema_ref, _)| schema_ref)
//                         .cloned()
//                         .collect(),
//                 );
//                 output.extend(everything);
//                 ir
//             }
//         };

//         output.push((output_ref, ir));

//         // assert!(r#enum.is_none());

//         Ok(())
//     }

//     fn to_ir2_subschemas<'a, IR>(
//         input: &mut Vec<(String, &'a ObjectOrBool<Schema>)>,
//         id: &String,
//         label: &str,
//         mk_ir: IR,
//         maybe_subschemas: Option<&'a NonEmpty<Vec<ObjectOrBool<Schema>>>>,
//     ) -> Option<(ir2::SchemaRef, ir2::Schema)>
//     where
//         IR: Fn(Vec<ir2::SchemaRef>) -> ir2::Schema,
//     {
//         maybe_subschemas.map(|subschemas| {
//             let subschemas = subschemas
//                 .iter()
//                 .enumerate()
//                 .map(|(ii, subschema)| {
//                     let a_id = format!("{}/{}/{}", id, label, ii);
//                     input.push((a_id.clone(), subschema));
//                     ir2::SchemaRef::Id(a_id)
//                 })
//                 .collect::<Vec<_>>();
//             let ir_ref = ir2::SchemaRef::Partial(id.clone(), label.to_string());
//             (ir_ref, mk_ir(subschemas))
//         })
//     }

//     fn to_ir2_for_type<'a>(
//         &'a self,
//         input: &mut Vec<(String, &'a SchemaOrBool)>,
//         id: &String,
//         tt: &SimpleType,
//     ) -> anyhow::Result<(ir2::SchemaRef, ir2::Schema)> {
//         match tt {
//             SimpleType::Array => {
//                 let items = match &self.items {
//                     Some(items_schema) => {
//                         let sub_id = format!("{}/items", id);
//                         input.push((sub_id.clone(), items_schema));
//                         Some(ir2::SchemaRef::Id(sub_id))
//                     }
//                     None => None,
//                 };
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "array".to_string());
//                 let ir = ir2::Schema::Value(ir2::SchemaValue::Array {
//                     items,
//                     min_items: self.min_items,
//                     unique_items: self.unique_items,
//                 });
//                 Ok((schema_ref, ir))
//             }
//             SimpleType::Boolean => {
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "boolean".to_string());
//                 let ir = ir2::Schema::Value(ir2::SchemaValue::Boolean);
//                 Ok((schema_ref, ir))
//             }
//             SimpleType::Integer => {
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "integer".to_string());
//                 let ir = ir2::Schema::Value(ir2::SchemaValue::Integer {
//                     minimum: self.minimum,
//                     exclusive_minimum: self.exclusive_minimum,
//                 });
//                 Ok((schema_ref, ir))
//             }
//             SimpleType::Null => todo!(),
//             SimpleType::Number => {
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "number".to_string());
//                 let ir = ir2::Schema::Value(ir2::SchemaValue::Number {
//                     minimum: self.minimum,
//                     exclusive_minimum: self.exclusive_minimum,
//                 });
//                 Ok((schema_ref, ir))
//             }
//             SimpleType::Object => {
//                 let mut properties = BTreeMap::new();
//                 for (prop_name, prop_schema) in &self.properties {
//                     let prop_id = format!("{}/properties/{}", id, prop_name);
//                     input.push((prop_id.clone(), prop_schema));
//                     properties.insert(prop_name.clone(), ir2::SchemaRef::Id(prop_id.clone()));
//                 }
//                 let additional_properties = match &self.additional_properties {
//                     Some(ap_schema) => {
//                         let ap_id = format!("{}/additionalProperties", id);
//                         input.push((ap_id.clone(), ap_schema));
//                         Some(ir2::SchemaRef::Id(ap_id))
//                     }
//                     None => None,
//                 };

//                 let ir = ir2::Schema::Value(ir2::SchemaValue::Object(ir2::SchemaValueObject {
//                     properties,
//                     additional_properties,
//                 }));
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "object".to_string());

//                 Ok((schema_ref, ir))
//             }
//             SimpleType::String => {
//                 let schema_ref = ir2::SchemaRef::Partial(id.clone(), "string".to_string());
//                 let ir = ir2::Schema::Value(ir2::SchemaValue::String {
//                     pattern: self.pattern.clone(),
//                     format: self.format.clone(),
//                 });
//                 Ok((schema_ref, ir))
//             }
//         }
//     }
// }

pub(crate) fn to_schemalets(
    resolved: &Resolved<'_>,
) -> anyhow::Result<Vec<(schemalet::SchemaRef, schemalet::Schemalet)>> {
    let bootstrap_schema = SchemaOrBool::deserialize(resolved.value)?;

    let mut work = WorkQueue::new(resolved.context.location.to_string(), &bootstrap_schema);

    while let Some((id, bootstrap_subschema)) = work.pop() {
        bootstrap_subschema.to_schemalets(&mut work, id)?;
    }

    Ok(work.into_output())
}

impl SchemaOrBool {
    pub fn to_schemalets<'a>(
        &'a self,
        work: &mut WorkQueue<'a, schemalet::SchemaRef, SchemaOrBool, schemalet::Schemalet>,
        id: String,
    ) -> anyhow::Result<()> {
        let id = schemalet::SchemaRef::Id(id);
        match self {
            ObjectOrBool::Bool(value) => {
                let schemalet = if *value {
                    schemalet::Schemalet::from_details(schemalet::SchemaletDetails::Anything)
                } else {
                    schemalet::Schemalet::from_details(schemalet::SchemaletDetails::Nothing)
                };
                work.done(id, schemalet);
                Ok(())
            }
            ObjectOrBool::Object(schema) => schema.to_schemalets(work, id),
        }
    }
}

impl Schema {
    fn to_schemalets<'a>(
        &'a self,
        work: &mut WorkQueue<'a, schemalet::SchemaRef, SchemaOrBool, schemalet::Schemalet>,
        id: schemalet::SchemaRef,
    ) -> anyhow::Result<()> {
        let Self {
            schema: _,
            id: _,
            dynamic_anchor: _,
            dynamic_ref,
            recursive_anchor: _,
            recursive_ref,
            r#ref,
            vocabulary: _,
            comment: _,
            defs: _,
            title,
            r#type,
            properties: _,
            additional_properties: _,
            property_names: _,
            items: _,
            min_items: _,
            unique_items: _,
            all_of,
            any_of,
            pattern: _,
            format: _,
            deprecated: _,
            default: _,
            r#enum,
            minimum: _,
            exclusive_minimum: _,
        } = self;

        let concrete_value = match r#type {
            Some(Type::Array(types)) => {
                let subtypes = types
                    .iter()
                    .map(|ty| {
                        let (sref, sout) = self.to_schemalet_for_type(work, &id, ty)?;

                        work.done(sref.clone(), schemalet::Schemalet::from_details(sout));
                        Ok(sref)
                    })
                    .collect::<anyhow::Result<_>>()?;
                let value_id = id.partial("value");
                let value = schemalet::SchemaletDetails::ExclusiveOneOf(subtypes);
                Some((value_id, value))
            }

            Some(Type::Single(ty)) => Some(self.to_schemalet_for_type(work, &id, ty)?),

            None => None,
        };

        let all_of = Self::to_schemalet_subschemas(
            work,
            &id,
            "allOf",
            schemalet::SchemaletDetails::all_of,
            all_of.as_ref(),
        );
        let any_of = Self::to_schemalet_subschemas(
            work,
            &id,
            "anyOf",
            schemalet::SchemaletDetails::AnyOf,
            any_of.as_ref(),
        );

        let subref = r#ref.as_ref().map(|raw_ref| {
            let value_id = id.partial("$ref");
            let value = schemalet::SchemaletDetails::RawRef(raw_ref.clone());
            (value_id, value)
        });
        let dynref = match (dynamic_ref, recursive_ref) {
            (None, None) => None,
            (None, Some(raw_rec_ref)) => {
                assert_eq!(raw_rec_ref, "#");
                let value_id = id.partial("$recursiveRef");
                let value = schemalet::SchemaletDetails::RawDynamicRef("#recursive".to_string());
                Some((value_id, value))
            }
            (Some(raw_dyn_ref), None) => {
                assert!(raw_dyn_ref.starts_with("#"));
                let raw_dyn_fragment = &raw_dyn_ref[1..];
                let value_id = id.partial("$dynamicRef");
                let value =
                    schemalet::SchemaletDetails::RawDynamicRef(raw_dyn_fragment.to_string());
                Some((value_id, value))
            }
            (Some(_), Some(_)) => unreachable!(),
        };

        let enum_values = r#enum.as_ref().map(|values| {
            let enum_id = id.append("enum");
            let xxx = values
                .iter()
                .enumerate()
                .map(|(ii, value)| {
                    let value_id = enum_id.append(&ii.to_string());
                    let value = schemalet::Schemalet::from_details(
                        schemalet::SchemaletDetails::Constant(value.clone()),
                    );
                    work.done(value_id.clone(), value);
                    value_id
                })
                .collect();
            let value = schemalet::SchemaletDetails::ExclusiveOneOf(xxx);
            (enum_id, value)
        });

        let everything = [concrete_value, all_of, any_of, subref, dynref, enum_values]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        let metadata = schemalet::SchemaletMetadata {
            title: title.clone(),
            ..Default::default()
        };

        let details = match everything.len() {
            0 => schemalet::SchemaletDetails::Anything,

            1 => everything.into_iter().next().unwrap().1,

            _ => {
                let subs = everything
                    .iter()
                    .map(|(schema_ref, _)| schema_ref)
                    .cloned()
                    .collect();
                for (sref, details) in everything {
                    work.done(sref, schemalet::Schemalet::from_details(details));
                }
                schemalet::SchemaletDetails::all_of(subs)
            }
        };
        let value = schemalet::Schemalet::new(details, metadata);

        work.done(id, value);
        Ok(())
    }

    fn to_schemalet_for_type<'a>(
        &'a self,
        work: &mut WorkQueue<'a, schemalet::SchemaRef, SchemaOrBool, schemalet::Schemalet>,
        id: &schemalet::SchemaRef,
        ty: &SimpleType,
    ) -> anyhow::Result<(schemalet::SchemaRef, schemalet::SchemaletDetails)> {
        match ty {
            SimpleType::Array => {
                let items = match &self.items {
                    Some(items_schema) => {
                        let sub_id = id.append("items");
                        work.push(sub_id.id(), items_schema);
                        Some(sub_id)
                    }
                    None => None,
                };
                let schema_ref = id.partial("array");
                let ir = schemalet::SchemaletDetails::Value(schemalet::SchemaletValue::Array(
                    schemalet::SchemaletValueArray {
                        items,
                        min_items: self.min_items,
                        unique_items: self.unique_items,
                        ..Default::default()
                    },
                ));
                Ok((schema_ref, ir))
            }
            SimpleType::Boolean => {
                let schema_ref = id.partial("boolean");
                let details =
                    schemalet::SchemaletDetails::Value(schemalet::SchemaletValue::Boolean);
                Ok((schema_ref, details))
            }
            SimpleType::Integer => {
                let schema_ref = id.partial("integer");
                let ir = schemalet::SchemaletDetails::Value(schemalet::SchemaletValue::Integer(
                    schemalet::SchemaletValueInteger {
                        minimum: self.minimum.map(serde_json::Number::from),
                        exclusive_minimum: self.exclusive_minimum.map(serde_json::Number::from),
                    },
                ));
                Ok((schema_ref, ir))
            }
            SimpleType::Null => todo!(),
            SimpleType::Number => {
                let schema_ref = id.partial("number");
                let ir = schemalet::SchemaletDetails::Value(schemalet::SchemaletValue::Number(
                    schemalet::SchemaletValueNumber {
                        minimum: self.minimum.map(|n| n as f64),
                        exclusive_minimum: self.exclusive_minimum.map(|n| n as f64),
                        maximum: None,
                        exclusive_maximum: None,
                        multiple_of: None,
                    },
                ));
                Ok((schema_ref, ir))
            }
            SimpleType::Object => {
                let props_id = id.append("properties");
                let properties = self
                    .properties
                    .iter()
                    .map(|(prop_name, prop_schema)| {
                        let prop_id = props_id.append(prop_name);
                        work.push(prop_id.id(), prop_schema);
                        (prop_name.clone(), prop_id)
                    })
                    .collect::<BTreeMap<_, _>>();

                let additional_properties = self.additional_properties.as_ref().map(|ap_schema| {
                    let ap_id = id.append("additionalProperties");
                    work.push(ap_id.id(), ap_schema);
                    ap_id
                });

                let details = schemalet::SchemaletDetails::Value(
                    schemalet::SchemaletValue::Object(schemalet::SchemaletValueObject {
                        properties,
                        additional_properties,
                        ..Default::default()
                    }),
                );
                let sref = id.partial("object");
                Ok((sref, details))
            }
            SimpleType::String => {
                let schema_ref = id.partial("string");
                let ir = schemalet::SchemaletDetails::Value(schemalet::SchemaletValue::String(
                    SchemaletValueString {
                        pattern: self.pattern.clone().into_iter().collect(),
                        format: self.format.clone().into_iter().collect(),
                        min_length: None,
                        max_length: None,
                    },
                ));
                Ok((schema_ref, ir))
            }
        }
    }

    fn to_schemalet_subschemas<'a, Variant>(
        work: &mut WorkQueue<'a, schemalet::SchemaRef, SchemaOrBool, schemalet::Schemalet>,
        id: &schemalet::SchemaRef,
        label: &str,
        variant: Variant,
        maybe_subschemas: Option<&'a NonEmpty<Vec<SchemaOrBool>>>,
    ) -> Option<(schemalet::SchemaRef, schemalet::SchemaletDetails)>
    where
        Variant: Fn(Vec<schemalet::SchemaRef>) -> schemalet::SchemaletDetails,
    {
        maybe_subschemas.map(|subschemas| {
            let label_id = id.append(label);
            let subschemas = subschemas
                .iter()
                .enumerate()
                .map(|(ii, subschema)| {
                    let sref = label_id.append(&ii.to_string());
                    work.push(sref.id(), subschema);
                    sref
                })
                .collect();
            let sref = id.partial(label);
            (sref, variant(subschemas))
        })
    }
}
