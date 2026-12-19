//! The graph rendered as JSON Schema, for reading the loop's state.
//!
//! Each node renders as its own schema and refers to its children by
//! `$ref` on their ids, so the output is a `$defs`-like map with one entry
//! per node and the graph's structure intact. The rendering is a reading
//! aid, not a schema the converter could consume: exclusive forms,
//! wrappers, and the facts table have no JSON Schema keyword and appear
//! as `$comment` and `x-` entries.

use serde_json::{json, Map, Value};

use crate::{
    normalizer2::{Normalizer2, Observation},
    schemalet::{SchemaRef, Schemalet, SchemaletDetails, SchemaletValue},
};

impl Normalizer2 {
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
        if let Some(title) = &schemalet.metadata.title {
            schema.insert("title".to_string(), json!(title));
        }
        if let Some(description) = &schemalet.metadata.description {
            schema.insert("description".to_string(), json!(description));
        }
        if !schemalet.metadata.examples.is_empty() {
            schema.insert("examples".to_string(), json!(schemalet.metadata.examples));
        }
        if let Some(observations) = self.observations.get(schema_ref) {
            if observations.contains(&Observation::Satisfiable) {
                schema.insert("x-satisfiable".to_string(), json!(true));
            }
        }
        Value::Object(schema)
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

        SchemaletDetails::Value(value) => render_value(value),
    }
}

fn render_value(value: &SchemaletValue) -> Value {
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
                put("prefixItems", references(prefix));
            }
            if let Some(items) = &a.items {
                put("items", reference(items));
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
                    .map(|(name, target)| (name.clone(), reference(target)))
                    .collect::<Map<_, _>>();
                put("properties", Value::Object(properties));
            }
            if !o.required.is_empty() {
                put("required", json!(o.required));
            }
            if let Some(target) = &o.additional_properties {
                put("additionalProperties", reference(target));
            }
            if let Some(patterns) = &o.pattern_properties {
                let patterns = patterns
                    .iter()
                    .map(|(pattern, target)| (pattern.clone(), reference(target)))
                    .collect::<Map<_, _>>();
                put("patternProperties", Value::Object(patterns));
            }
            if let Some(target) = &o.property_names {
                put("propertyNames", reference(target));
            }
        }
    }
    Value::Object(schema)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::normalizer2::test_util::{graph, object, reference, string, wrapper, xor};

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
