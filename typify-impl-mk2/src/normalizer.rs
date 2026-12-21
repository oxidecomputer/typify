use std::collections::BTreeMap;

use log::debug;

use crate::{
    bundler::{Bundle, Context},
    schemalet::{to_schemalets, CanonicalSchemalet, SchemaRef, Schemalet, SchemaletDetails},
    typify::Result,
};

// TODO 6/9/2026
// This is really just a re-do on the CanonicalSchemalet, but I'm renaming to
// draw greater distinction. I'd like this to be the type that we feed into the
// converter.
#[derive(Debug, serde::Serialize)]
pub struct NormalizedSchema {
    pub metadata: NormalizedMetadata,
    pub details: NormalizedSchemaDetails,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct NormalizedMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub default: Option<serde_json::Value>,
    pub examples: Vec<serde_json::Value>,
}

#[derive(Debug, serde::Serialize)]
pub enum NormalizedSchemaDetails {
    ExclusiveOneOf {
        subschemas: Vec<SchemaRef>,
    },
    /// Carries metadata and delegates type identity to the target.
    Wrapper(SchemaRef),
    Anything,
    Nothing,
    Constant(serde_json::Value),
    Boolean,
    Null,
    Integer(NormalizedInteger),
    Number(NormalizedNumber),
    String(NormalizedString),
    Array(NormalizedSchemaArray),
    Object(NormalizedObject),
}

#[derive(Debug, serde::Serialize)]
pub struct NormalizedInteger {
    pub minimum: Option<serde_json::Number>,
    pub exclusive_minimum: Option<serde_json::Number>,
    pub maximum: Option<serde_json::Number>,
    pub exclusive_maximum: Option<serde_json::Number>,
    pub multiple_of: Vec<serde_json::Number>,
}

#[derive(Debug, serde::Serialize)]
pub struct NormalizedNumber {
    pub minimum: Option<f64>,
    pub exclusive_minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusive_maximum: Option<f64>,
    pub multiple_of: Option<f64>,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct NormalizedString {
    pub pattern: Vec<String>,
    pub format: Vec<String>,
    pub min_length: Option<u64>,
    pub max_length: Option<u64>,
}

#[derive(Debug, serde::Serialize)]
pub struct NormalizedSchemaArray {
    pub items: SchemaRef,
    pub prefix_items: Vec<SchemaRef>,
    pub min_items: Option<u64>,
    pub max_items: Option<u64>,
    pub unique_items: bool,
    // TODO 6/9/2026
    // contains/minContains/maxContains are not represented. We'll probably
    // need them at some point and would turn them into a newtype wrapper
    // constraint.
}

#[derive(Debug, serde::Serialize)]
pub struct NormalizedObject {
    pub fields: BTreeMap<String, NormalizedObjectField>,
    pub additional_properties: Option<SchemaRef>,
    pub min_properties: Option<u64>,
    pub max_properties: Option<u64>,
    pub property_names: Option<SchemaRef>,
    pub pattern_properties: Vec<(String, SchemaRef)>,
}

#[derive(Debug, serde::Serialize)]
pub struct NormalizedObjectField {
    pub schema: SchemaRef,
    pub required: bool,
}

pub struct NormalizedSchemaGraph {
    nodes: BTreeMap<SchemaRef, NormalizedSchema>,
}

impl NormalizedSchemaGraph {
    pub(crate) fn get_schema_inner(&self, id: &SchemaRef) -> &NormalizedSchema {
        self.nodes
            .get(id)
            .unwrap_or_else(|| panic!("failed to lookup {id}"))
    }
}

#[derive(Debug, Default, Clone)]
pub(crate) struct SchemaletGraph {
    pub nodes: BTreeMap<SchemaRef, Schemalet>,
}

impl SchemaletGraph {
    pub(crate) fn add_nodes(&mut self, bundle: &Bundle, root_id: &str) -> Result<SchemaRef> {
        let mut resolved = bundle.resolve_root(root_id).unwrap();
        let mut wip = Vec::new();

        let root_ref = SchemaRef::Id(resolved.context.location.to_string());

        loop {
            let schemalets = to_schemalets(&resolved).unwrap();

            for (schema_ref, schemalet) in schemalets {
                let schemalet = match schemalet {
                    // I've decided that the final "raw" form should have relative
                    // references resolved. This makes some of the logic ... into
                    // an opportunity for greater consistency!
                    Schemalet {
                        details: SchemaletDetails::RawRef(target),
                        metadata,
                    } => {
                        let resolved_target = bundle
                            .resolve(&resolved.context, &target)
                            .expect("failed to resolved reference")
                            .context
                            .location;
                        debug!("$ref => {target} {resolved_target}");
                        wip.push((resolved.context.clone(), resolved_target.to_string()));
                        Schemalet {
                            details: SchemaletDetails::ResolvedRef(SchemaRef::Id(
                                resolved_target.to_string(),
                            )),
                            metadata,
                        }
                    }

                    // When we hit a dynamic reference, we resolve it right here and
                    // now. This is imperfect in some ways, but suffices for the
                    // singular use of $dynamicRef that we know of and/or care about.
                    Schemalet {
                        details: SchemaletDetails::RawDynamicRef(target),
                        metadata,
                    } => {
                        let resolved = resolved.context.dyn_resolve(&target).clone();
                        debug!("$dynReference => {target} {resolved}");
                        Schemalet {
                            details: SchemaletDetails::ResolvedDynamicRef(SchemaRef::Id(
                                resolved.to_string(),
                            )),
                            metadata,
                        }
                    }

                    schemalet => schemalet,
                };

                let old = self.nodes.insert(schema_ref.clone(), schemalet.clone());
                // Note that we really should not hit this; we've checked for
                // duplicate IDs when processing the WIP queue.
                if let Some(old) = old {
                    panic!("duplicate schema reference: {schema_ref}\n  old: {old:#?}\n  new: {schemalet:#?}");
                }
            }

            let Some((context, path)) = self.next_wip(&mut wip) else {
                break;
            };

            resolved = bundle
                .resolve(&context, &path)
                .expect("failed to resolve reference");
        }

        for (schema_ref, schemalet) in &self.nodes {
            let xxx = schemalet.children();
            for yyy in xxx {
                assert!(self.nodes.contains_key(&yyy), "{schema_ref} {schemalet:#?}");
            }
        }

        Ok(root_ref)
    }

    fn next_wip(&self, wip: &mut Vec<(Context, String)>) -> Option<(Context, String)> {
        loop {
            let Some((context, path)) = wip.pop() else {
                return None;
            };

            if self.nodes.contains_key(&SchemaRef::Id(path.clone())) {
                continue;
            }

            return Some((context, path));
        }
    }

    pub(crate) fn get(&self, schema_ref: &SchemaRef) -> &Schemalet {
        self.nodes
            .get(schema_ref)
            .expect("unnknown schema_ref {schema_ref}")
    }
}

impl NormalizedSchemaGraph {
    /// The converter's graph, from the normalizer's canonical one.
    pub(crate) fn from_canonical(canonical: &BTreeMap<SchemaRef, CanonicalSchemalet>) -> Self {
        use crate::schemalet::{CanonicalSchemaletDetails, SchemaletValue, SchemaletValueObject};

        // A well-known ref used when a schema has no item/property constraint
        // (i.e. the constraint is implicitly "Anything").
        const ANYTHING_REF_ID: &str = "urn:typify:well-known/anything";
        let anything_ref = SchemaRef::Id(ANYTHING_REF_ID.to_string());

        let mut nodes: BTreeMap<SchemaRef, NormalizedSchema> = BTreeMap::new();

        // Insert the well-known Anything node.
        nodes.insert(
            anything_ref.clone(),
            NormalizedSchema {
                metadata: NormalizedMetadata {
                    title: None,
                    description: None,
                    default: None,
                    examples: vec![],
                },
                details: NormalizedSchemaDetails::Anything,
            },
        );

        let translate_object = |obj: &SchemaletValueObject| -> NormalizedObject {
            let required: std::collections::BTreeSet<_> = obj.required.iter().collect();
            let fields = obj
                .properties
                .iter()
                .map(|(name, schema_ref)| {
                    (
                        name.clone(),
                        NormalizedObjectField {
                            schema: resolve_transparent(canonical, schema_ref).clone(),
                            required: required.contains(name),
                        },
                    )
                })
                .collect();
            let pattern_properties = obj
                .pattern_properties
                .iter()
                .flat_map(|m| m.iter())
                .map(|(pat, sr)| (pat.clone(), resolve_transparent(canonical, sr).clone()))
                .collect();
            NormalizedObject {
                fields,
                pattern_properties,
                additional_properties: obj
                    .additional_properties
                    .as_ref()
                    .map(|r| resolve_transparent(canonical, r).clone()),
                property_names: obj
                    .property_names
                    .as_ref()
                    .map(|r| resolve_transparent(canonical, r).clone()),
                min_properties: None,
                max_properties: None,
            }
        };

        // Translate a non-indirection CanonicalSchemaletDetails to NormalizedSchemaDetails.
        let translate_details = |v: &CanonicalSchemaletDetails| -> NormalizedSchemaDetails {
            match v {
                CanonicalSchemaletDetails::Anything => NormalizedSchemaDetails::Anything,
                CanonicalSchemaletDetails::Nothing => NormalizedSchemaDetails::Nothing,
                CanonicalSchemaletDetails::Constant(v) => {
                    NormalizedSchemaDetails::Constant(v.clone())
                }
                CanonicalSchemaletDetails::ExclusiveOneOf { subschemas, .. } => {
                    NormalizedSchemaDetails::ExclusiveOneOf {
                        subschemas: subschemas
                            .iter()
                            .map(|s| resolve_transparent(canonical, s).clone())
                            .collect(),
                    }
                }
                CanonicalSchemaletDetails::Value(v) => match v {
                    SchemaletValue::Boolean => NormalizedSchemaDetails::Boolean,
                    SchemaletValue::Null => NormalizedSchemaDetails::Null,
                    SchemaletValue::Integer(i) => {
                        NormalizedSchemaDetails::Integer(NormalizedInteger {
                            minimum: i.minimum.clone(),
                            exclusive_minimum: i.exclusive_minimum.clone(),
                            maximum: None,
                            exclusive_maximum: None,
                            multiple_of: vec![],
                        })
                    }
                    SchemaletValue::Number(n) => {
                        NormalizedSchemaDetails::Number(NormalizedNumber {
                            minimum: n.minimum,
                            exclusive_minimum: n.exclusive_minimum,
                            maximum: n.maximum,
                            exclusive_maximum: n.exclusive_maximum,
                            multiple_of: n.multiple_of,
                        })
                    }
                    SchemaletValue::String(s) => {
                        NormalizedSchemaDetails::String(NormalizedString {
                            pattern: s.pattern.clone(),
                            format: s.format.clone(),
                            min_length: s.min_length,
                            max_length: s.max_length,
                        })
                    }
                    SchemaletValue::Array(a) => {
                        NormalizedSchemaDetails::Array(NormalizedSchemaArray {
                            items: a
                                .items
                                .as_ref()
                                .map(|r| resolve_transparent(canonical, r).clone())
                                .unwrap_or_else(|| anything_ref.clone()),
                            prefix_items: a
                                .prefix_items
                                .iter()
                                .flatten()
                                .map(|r| resolve_transparent(canonical, r).clone())
                                .collect(),
                            min_items: a.min_items,
                            max_items: a.max_items,
                            unique_items: a.unique_items.unwrap_or(false),
                        })
                    }
                    SchemaletValue::Object(obj) => {
                        NormalizedSchemaDetails::Object(translate_object(obj))
                    }
                },
                // Callers must have resolved through chains before calling this.
                CanonicalSchemaletDetails::Reference(_) | CanonicalSchemaletDetails::Note(_) => {
                    unreachable!("indirection should have been resolved before translate_details")
                }
            }
        };

        for (schema_ref, schemalet) in canonical {
            let metadata = NormalizedMetadata {
                title: schemalet.metadata.title.clone(),
                description: schemalet.metadata.description.clone(),
                default: None,
                examples: schemalet.metadata.examples.clone(),
            };

            let details = match &schemalet.details {
                CanonicalSchemaletDetails::Anything => NormalizedSchemaDetails::Anything,
                CanonicalSchemaletDetails::Nothing => NormalizedSchemaDetails::Nothing,
                CanonicalSchemaletDetails::Constant(v) => {
                    NormalizedSchemaDetails::Constant(v.clone())
                }
                // References/Notes with metadata become Wrapper nodes so the
                // converter can collect that metadata while following chains.
                // Those without metadata are inlined directly to avoid
                // pointless indirection.
                CanonicalSchemaletDetails::Reference(r) | CanonicalSchemaletDetails::Note(r) => {
                    let has_metadata = metadata.title.is_some()
                        || metadata.description.is_some()
                        || !metadata.examples.is_empty();
                    if has_metadata {
                        NormalizedSchemaDetails::Wrapper(r.clone())
                    } else {
                        translate_details(&canonical[resolve_transparent(canonical, r)].details)
                    }
                }
                other => translate_details(other),
            };

            nodes.insert(schema_ref.clone(), NormalizedSchema { metadata, details });
        }

        NormalizedSchemaGraph { nodes }
    }
}

// Follow transparent (no-metadata) Reference/Note chains to find the first
// "significant" node -- one that has metadata or is not a bare indirection.
fn resolve_transparent<'a>(
    canonical: &'a BTreeMap<SchemaRef, CanonicalSchemalet>,
    start: &'a SchemaRef,
) -> &'a SchemaRef {
    use crate::schemalet::CanonicalSchemaletDetails;
    let mut current = start;
    loop {
        let schemalet = &canonical[current];
        let has_metadata = schemalet.metadata.title.is_some()
            || schemalet.metadata.description.is_some()
            || !schemalet.metadata.examples.is_empty();
        match &schemalet.details {
            CanonicalSchemaletDetails::Reference(r) | CanonicalSchemaletDetails::Note(r)
                if !has_metadata =>
            {
                current = r;
            }
            _ => return current,
        }
    }
}
