//! The graphs rendered as JSON Schema.
//!
//! The working graph renders with one entry per node, each referring to
//! its children by `$ref` on their ids, so the graph's structure is intact
//! while the loop runs. The canonical graph renders with one entry per
//! author's id; synthetic nodes render inline where they are used, with
//! `x-schemaref` giving the structure of the ref that made them. Both are
//! reading aids, not schemas the converter could consume: exclusive forms,
//! wrappers, and the facts table have no JSON Schema keyword and appear as
//! `$comment` and `x-` entries.

// TODO 12/29/2026
// I need to review this file

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::{
    normalizer::{Normalizer, Observation},
    schemalet::{
        CanonicalSchemalet, CanonicalSchemaletDetails, SchemaRef, Schemalet, SchemaletDetails,
        SchemaletMetadata, SchemaletValue,
    },
};

impl Normalizer {
    /// Every node in the graph, keyed by id.
    pub(crate) fn to_json_schema_graph(&self) -> Value {
        let mut map = Map::new();
        for (schema_ref, schemalet) in &self.graph.nodes {
            map.insert(
                schema_ref.to_string(),
                self.to_json_schema(schema_ref, schemalet),
            );
        }
        Value::Object(map)
    }

    /// One node, with its metadata and its facts.
    pub(crate) fn to_json_schema(&self, schema_ref: &SchemaRef, schemalet: &Schemalet) -> Value {
        let Value::Object(mut schema) = render(&schemalet.details) else {
            unreachable!("every form renders as an object");
        };
        metadata(&mut schema, &schemalet.metadata);
        if let Some(observations) = self.observations.get(schema_ref) {
            if observations.contains(&Observation::Satisfiable) {
                schema.insert("x-satisfiable".to_string(), json!(true));
            }
        }
        Value::Object(schema)
    }
}

/// The canonical graph, one entry per author's id.
///
/// A child renders inline with `x-schemaref`, written relative to the ref
/// of the node that holds it, when it is synthetic or when its node is a
/// bare reference; any other id renders as `$ref`. A synthetic node on a
/// cycle, which a merge of two recursive schemas produces, renders as
/// `$ref` on its display name and gets an entry of its own after the ids.
pub(crate) fn canonical_to_json_schema(
    canonical: &BTreeMap<SchemaRef, CanonicalSchemalet>,
) -> Value {
    let mut renderer = CanonicalRenderer {
        canonical,
        path: Vec::new(),
        cyclic: BTreeSet::new(),
    };
    let mut map = Map::new();
    for schema_ref in canonical.keys().filter(|r| !r.is_synthetic()) {
        map.insert(schema_ref.to_string(), renderer.entry(schema_ref));
    }
    // Rendering a cyclic node may find further cycles.
    let mut rendered = BTreeSet::new();
    while let Some(schema_ref) = renderer.cyclic.difference(&rendered).next().cloned() {
        map.insert(schema_ref.to_string(), renderer.entry(&schema_ref));
        rendered.insert(schema_ref);
    }
    Value::Object(map)
}

struct CanonicalRenderer<'a> {
    canonical: &'a BTreeMap<SchemaRef, CanonicalSchemalet>,
    /// The nodes being rendered, outermost first; the last is the one
    /// whose children are being rendered.
    path: Vec<SchemaRef>,
    /// Synthetic nodes found on a cycle, which get entries of their own.
    cyclic: BTreeSet<SchemaRef>,
}

impl CanonicalRenderer<'_> {
    /// A top-level entry. The node is on its own path so that a cyclic
    /// node's entry refers to itself rather than inlining one more turn.
    fn entry(&mut self, schema_ref: &SchemaRef) -> Value {
        self.path.push(schema_ref.clone());
        let schema = self.node(schema_ref);
        self.path.pop();
        schema
    }

    /// One node, with its metadata; `schema_ref` is the last on the path.
    fn node(&mut self, schema_ref: &SchemaRef) -> Value {
        let schemalet = &self.canonical[schema_ref];
        let Value::Object(mut schema) = self.details(&schemalet.details) else {
            unreachable!("every form renders as an object");
        };
        metadata(&mut schema, &schemalet.metadata);
        Value::Object(schema)
    }

    fn details(&mut self, details: &CanonicalSchemaletDetails) -> Value {
        match details {
            CanonicalSchemaletDetails::Anything => json!({}),
            CanonicalSchemaletDetails::Nothing => json!({ "not": {} }),
            CanonicalSchemaletDetails::Constant(value) => json!({ "const": value }),
            CanonicalSchemaletDetails::Reference(target) => {
                json!({ "$ref": target.to_string() })
            }
            // A note to an internal node is only that node.
            CanonicalSchemaletDetails::Note(target) if target.is_synthetic() => self.child(target),
            CanonicalSchemaletDetails::Note(target) => {
                json!({ "$ref": target.to_string(), "$comment": "note" })
            }
            CanonicalSchemaletDetails::ExclusiveOneOf { subschemas } => {
                json!({ "oneOf": self.children(subschemas) })
            }
            CanonicalSchemaletDetails::Value(value) => render_value(value, &mut |r| self.child(r)),
        }
    }

    /// A child: inline for a synthetic node or a reference, `$ref` for any
    /// other id. A reference has nothing to recurse into, so inlining one
    /// cannot loop.
    fn child(&mut self, schema_ref: &SchemaRef) -> Value {
        let is_reference = matches!(
            self.canonical[schema_ref].details,
            CanonicalSchemaletDetails::Reference(_) | CanonicalSchemaletDetails::Note(_)
        );
        if !schema_ref.is_synthetic() && !is_reference {
            return reference(schema_ref);
        }
        if self.path.contains(schema_ref) {
            self.cyclic.insert(schema_ref.clone());
            return reference(schema_ref);
        }
        let container = self.path.last().expect("a child has a container");
        let structure = structure(schema_ref, container, "^");
        self.path.push(schema_ref.clone());
        let mut schema = self.node(schema_ref);
        self.path.pop();
        schema
            .as_object_mut()
            .unwrap()
            .insert("x-schemaref".to_string(), structure);
        schema
    }

    fn children(&mut self, schema_refs: &[SchemaRef]) -> Value {
        Value::Array(schema_refs.iter().map(|r| self.child(r)).collect())
    }
}

/// A ref as nested JSON, relative to the ref of the node that holds it.
///
/// A sub-ref equal to `container` or to any part of it is the path to that
/// part from `here`: `^` is the container, `^.0` a merge member, `^.yes`
/// and `^.no.2` the parts of a yes-no, `^.child` a child's parent. Else an
/// id or partial is its display string and each compound form is an
/// object keyed by its kind.
fn structure(schema_ref: &SchemaRef, container: &SchemaRef, here: &str) -> Value {
    if let Some(path) = path_within(schema_ref, container, here) {
        return json!(path);
    }
    let sub = |r: &SchemaRef| structure(r, container, here);
    match schema_ref {
        SchemaRef::Id(_) | SchemaRef::Partial(..) => json!(schema_ref.to_string()),
        SchemaRef::Merge(refs) => json!({ "merge": refs.iter().map(sub).collect::<Vec<_>>() }),
        SchemaRef::YesNo { yes, no } => json!({
            "yes": sub(yes),
            "no": no.iter().map(sub).collect::<Vec<_>>(),
        }),
        SchemaRef::Child(parent, name) => json!({ "child": [sub(parent), name] }),
        SchemaRef::Box(inner) => json!({ "box": sub(inner) }),
    }
}

/// The path to `needle` within `haystack`, if it is `haystack` or a part
/// of it; the first match in a left-to-right walk.
fn path_within(needle: &SchemaRef, haystack: &SchemaRef, here: &str) -> Option<String> {
    if needle == haystack {
        return Some(here.to_string());
    }
    match haystack {
        SchemaRef::Id(_) | SchemaRef::Partial(..) => None,
        SchemaRef::Merge(refs) => refs
            .iter()
            .enumerate()
            .find_map(|(i, r)| path_within(needle, r, &format!("{here}.{i}"))),
        SchemaRef::YesNo { yes, no } => {
            path_within(needle, yes, &format!("{here}.yes")).or_else(|| {
                no.iter()
                    .enumerate()
                    .find_map(|(i, r)| path_within(needle, r, &format!("{here}.no.{i}")))
            })
        }
        SchemaRef::Child(parent, _) => path_within(needle, parent, &format!("{here}.child")),
        SchemaRef::Box(inner) => path_within(needle, inner, &format!("{here}.box")),
    }
}

fn metadata(schema: &mut Map<String, Value>, metadata: &SchemaletMetadata) {
    if let Some(title) = &metadata.title {
        schema.insert("title".to_string(), json!(title));
    }
    if let Some(description) = &metadata.description {
        schema.insert("description".to_string(), json!(description));
    }
    if !metadata.examples.is_empty() {
        schema.insert("examples".to_string(), json!(metadata.examples));
    }
}

fn reference(schema_ref: &SchemaRef) -> Value {
    json!({ "$ref": schema_ref.to_string() })
}

fn references(schema_refs: &[SchemaRef]) -> Value {
    Value::Array(schema_refs.iter().map(reference).collect())
}

fn render(details: &SchemaletDetails) -> Value {
    match details {
        // The object forms of `true` and `false`, so metadata has a place.
        SchemaletDetails::Anything => json!({}),
        SchemaletDetails::Nothing => json!({ "not": {} }),
        SchemaletDetails::Constant(value) => json!({ "const": value }),

        SchemaletDetails::AnyOf(subs) => json!({ "anyOf": references(subs) }),
        SchemaletDetails::OneOf(subs) => json!({ "oneOf": references(subs) }),
        SchemaletDetails::AllOf {
            subs,
            unevaluated_properties,
            unevaluated_items,
        } => {
            let mut schema = Map::from_iter([("allOf".to_string(), references(subs))]);
            if let Some(up) = unevaluated_properties {
                schema.insert("unevaluatedProperties".to_string(), reference(up));
            }
            if let Some(ui) = unevaluated_items {
                schema.insert("unevaluatedItems".to_string(), reference(ui));
            }
            Value::Object(schema)
        }
        SchemaletDetails::ExclusiveOneOf(subs) => json!({
            "oneOf": references(subs),
            "$comment": "exclusive",
        }),
        SchemaletDetails::YesNo { yes, no } => json!({
            "allOf": [reference(yes)],
            "not": { "anyOf": references(no) },
            "$comment": "yes/no",
        }),

        SchemaletDetails::Not(sub) => json!({ "not": reference(sub) }),
        SchemaletDetails::IfThen(cond, then) => json!({
            "if": reference(cond),
            "then": reference(then),
        }),
        SchemaletDetails::IfThenElse(cond, then, otherwise) => json!({
            "if": reference(cond),
            "then": reference(then),
            "else": reference(otherwise),
        }),

        SchemaletDetails::RawRef(target) => json!({ "$ref": target, "$comment": "unresolved" }),
        SchemaletDetails::RawDynamicRef(target) => json!({
            "$dynamicRef": target,
            "$comment": "unresolved",
        }),
        SchemaletDetails::ResolvedRef(target) => json!({
            "$ref": target.to_string(),
            "$comment": "$ref",
        }),
        SchemaletDetails::ResolvedDynamicRef(target) => json!({
            "$ref": target.to_string(),
            "$comment": "$dynamicRef",
        }),
        SchemaletDetails::Wrapper(target) => json!({
            "$ref": target.to_string(),
            "$comment": "wrapper",
        }),
        SchemaletDetails::StringOf(sub) => json!({
            "type": "string",
            "x-string-of": reference(sub),
        }),

        SchemaletDetails::Value(value) => render_value(value, &mut reference),
    }
}

/// A value form's keywords, with `child` rendering each ref it holds.
fn render_value(value: &SchemaletValue, child: &mut dyn FnMut(&SchemaRef) -> Value) -> Value {
    let mut schema = Map::new();
    let mut put = |key: &str, value: Value| {
        schema.insert(key.to_string(), value);
    };
    match value {
        SchemaletValue::Boolean => put("type", json!("boolean")),
        SchemaletValue::Null => put("type", json!("null")),
        SchemaletValue::String(s) => {
            put("type", json!("string"));
            match s.pattern.as_slice() {
                [] => {}
                [one] => put("pattern", json!(one)),
                many => put("x-patterns", json!(many)),
            }
            match s.format.as_slice() {
                [] => {}
                [one] => put("format", json!(one)),
                many => put("x-formats", json!(many)),
            }
            if let Some(n) = s.min_length {
                put("minLength", json!(n));
            }
            if let Some(n) = s.max_length {
                put("maxLength", json!(n));
            }
        }
        SchemaletValue::Integer(i) => {
            put("type", json!("integer"));
            if let Some(n) = &i.minimum {
                put("minimum", json!(n));
            }
            if let Some(n) = &i.exclusive_minimum {
                put("exclusiveMinimum", json!(n));
            }
        }
        SchemaletValue::Number(f) => {
            put("type", json!("number"));
            if let Some(n) = f.minimum {
                put("minimum", json!(n));
            }
            if let Some(n) = f.exclusive_minimum {
                put("exclusiveMinimum", json!(n));
            }
            if let Some(n) = f.maximum {
                put("maximum", json!(n));
            }
            if let Some(n) = f.exclusive_maximum {
                put("exclusiveMaximum", json!(n));
            }
            if let Some(n) = f.multiple_of {
                put("multipleOf", json!(n));
            }
        }
        SchemaletValue::Array(a) => {
            put("type", json!("array"));
            if let Some(prefix) = &a.prefix_items {
                put(
                    "prefixItems",
                    Value::Array(prefix.iter().map(|r| child(r)).collect()),
                );
            }
            if let Some(items) = &a.items {
                put("items", child(items));
            }
            if let Some(n) = a.min_items {
                put("minItems", json!(n));
            }
            if let Some(n) = a.max_items {
                put("maxItems", json!(n));
            }
            if let Some(u) = a.unique_items {
                put("uniqueItems", json!(u));
            }
        }
        SchemaletValue::Object(o) => {
            put("type", json!("object"));
            if !o.properties.is_empty() {
                let properties = o
                    .properties
                    .iter()
                    .map(|(name, target)| (name.clone(), child(target)))
                    .collect::<Map<_, _>>();
                put("properties", Value::Object(properties));
            }
            if !o.required.is_empty() {
                put("required", json!(o.required));
            }
            if let Some(target) = &o.additional_properties {
                put("additionalProperties", child(target));
            }
            if let Some(patterns) = &o.pattern_properties {
                let patterns = patterns
                    .iter()
                    .map(|(pattern, target)| (pattern.clone(), child(target)))
                    .collect::<Map<_, _>>();
                put("patternProperties", Value::Object(patterns));
            }
            if let Some(target) = &o.property_names {
                put("propertyNames", child(target));
            }
        }
    }
    Value::Object(schema)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use crate::{
        normalizer::{
            debug::canonical_to_json_schema,
            test_util::{graph, object, reference, string, wrapper, xor},
        },
        schemalet::{
            CanonicalSchemalet, CanonicalSchemaletDetails, SchemaRef, SchemaletMetadata,
            SchemaletValue, SchemaletValueObject, SchemaletValueString,
        },
    };

    fn canonical(details: CanonicalSchemaletDetails) -> CanonicalSchemalet {
        CanonicalSchemalet {
            metadata: SchemaletMetadata::default(),
            details,
        }
    }

    fn id(s: &str) -> SchemaRef {
        SchemaRef::Id(s.to_string())
    }

    #[test]
    fn canonical_inlines_synthetic_nodes_and_refers_to_ids() {
        let merge = SchemaRef::Merge(vec![id("a"), id("b")]);
        let cyclic = SchemaRef::Merge(vec![id("a/p"), id("b/p")]);
        // A branch named off the merge's first member, as subtraction does.
        let branch = SchemaRef::Merge(vec![
            SchemaRef::Child(Box::new(id("a")), "without-x".to_string()),
            id("b"),
        ]);
        let graph = BTreeMap::from([
            (
                id("root"),
                canonical(CanonicalSchemaletDetails::ExclusiveOneOf {
                    subschemas: vec![merge.clone(), id("s"), id("r")],
                }),
            ),
            (
                id("s"),
                canonical(CanonicalSchemaletDetails::Value(SchemaletValue::String(
                    SchemaletValueString::default(),
                ))),
            ),
            (
                id("r"),
                canonical(CanonicalSchemaletDetails::Reference(id("s"))),
            ),
            (
                merge.clone(),
                canonical(CanonicalSchemaletDetails::ExclusiveOneOf {
                    subschemas: vec![branch.clone(), id("s")],
                }),
            ),
            (
                branch.clone(),
                canonical(CanonicalSchemaletDetails::Value(SchemaletValue::Object(
                    SchemaletValueObject {
                        properties: BTreeMap::from([("p".to_string(), cyclic.clone())]),
                        ..Default::default()
                    },
                ))),
            ),
            // A node whose property is itself, as merging two recursive
            // schemas produces.
            (
                cyclic.clone(),
                canonical(CanonicalSchemaletDetails::Value(SchemaletValue::Object(
                    SchemaletValueObject {
                        properties: BTreeMap::from([("p".to_string(), cyclic.clone())]),
                        ..Default::default()
                    },
                ))),
            ),
        ]);
        let rendered = canonical_to_json_schema(&graph);
        let cyclic_name = cyclic.to_string();
        assert_eq!(
            rendered,
            json!({
                "root": {
                    "oneOf": [
                        {
                            "oneOf": [
                                {
                                    "type": "object",
                                    "properties": {
                                        "p": {
                                            "type": "object",
                                            "properties": { "p": { "$ref": cyclic_name } },
                                            "x-schemaref": { "merge": ["a/p", "b/p"] },
                                        }
                                    },
                                    "x-schemaref": {
                                        "merge": [{ "child": ["^.0", "without-x"] }, "^.1"]
                                    },
                                },
                                { "$ref": "s" },
                            ],
                            "x-schemaref": { "merge": ["a", "b"] },
                        },
                        { "$ref": "s" },
                        { "$ref": "s", "x-schemaref": "r" },
                    ]
                },
                "r": { "$ref": "s" },
                "s": { "type": "string" },
                cyclic_name.clone(): {
                    "type": "object",
                    "properties": {
                        "p": {
                            "$ref": cyclic_name
                        }
                    },
                },
            })
        );
    }

    #[test]
    fn renders_each_node_with_refs_to_its_children() {
        let normalizer = graph(
            [
                (
                    "o",
                    object().property("x", "s").required("x").additional("w"),
                ),
                ("s", string().pattern("^a").min_length(1)),
                ("w", wrapper("s")),
                ("r", reference("s")),
                ("x", xor(&["o", "s"])),
            ],
            &["s"],
        );
        let rendered = normalizer.to_json_schema_graph();
        assert_eq!(
            rendered["o"],
            json!({
                "type": "object",
                "properties": { "x": { "$ref": "s" } },
                "required": ["x"],
                "additionalProperties": { "$ref": "w" },
            })
        );
        assert_eq!(
            rendered["s"],
            json!({ "type": "string", "pattern": "^a", "minLength": 1, "x-satisfiable": true })
        );
        assert_eq!(rendered["w"], json!({ "$ref": "s", "$comment": "wrapper" }));
        assert_eq!(rendered["r"], json!({ "$ref": "s", "$comment": "$ref" }));
        assert_eq!(
            rendered["x"],
            json!({ "oneOf": [{ "$ref": "o" }, { "$ref": "s" }], "$comment": "exclusive" })
        );
    }
}
