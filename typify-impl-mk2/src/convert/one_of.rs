use std::borrow::Cow;
use std::collections::BTreeSet;

use heck::ToPascalCase;

use typespace::build::{Enum, EnumTagType, EnumVariant, StructProperty, Type, VariantDetails};

use crate::{
    convert::Converter,
    normalizer::{
        NormalizedMetadata, NormalizedObject, NormalizedSchema, NormalizedSchemaDetails,
        NormalizedSchemaGraph,
    },
    schemalet::SchemaRef,
};

impl Converter {
    // 4/7/2026
    // Below are some old notes that I wanted to preserve because they're not
    // fully stupid.
    //
    // There are 4 different patterns for enum variants
    // - Externally tagged: either strings or objects with a single property
    // - Adjacently tagged: object with a constant-value property and an
    //   optional other property whose value can be anything
    // - Internally tagged: object whose constant-value properties we record
    // - Untagged: everything else
    //
    // Note that there is the potential for overlap! For example, every
    // adjacently tagged variant could be interpreted as an internally tagged
    // variant (so we need to evaluate the criteria for adjacent tagging before
    // internal tagging!). Note that an adjacently tagged enum is strictly
    // less repetitive so there's good reason to prefer it.

    // 6/21/2025
    // Interesting question about enum variants whose schemas are objects:
    // when should we embed them vs. creating a new type? I expect we'll need
    // some pass where we decide which schemas / schema refs we **want** to be
    // distinct types and which are we simply fine with that happening should
    // that be what shakes out.
    // Often I expect we'll want everything with "$defs" in it to be a named
    // schema in part because we know we have some recognizable name. In the
    // case of the meta schema I think we don't need particularly bless
    // anything--we can just let the chips fall where they may.

    // TODO For now, we're just going to do untagged variants.

    // 6/21/2025
    // For untagged enums, naming is interesting, and maybe an interesting
    // place to start for the naming project. For each variant, we can
    // construct a clearly unique name: Variant{n}. But that name kind of
    // sucks. We have the possibility of naming variants after types they
    // reference or after the fundamental type of the variant (e.g. boolean,
    // integer, object) if that alone is a sufficiently distinguishing
    // characteristic. I think the "best" names are going to be those provided
    // by the schema itself in the form of titles and named types. After that,
    // we fall back to boolean/integer, and after that we fall back to
    // Variant{n}.
    //
    // Two additional, signifcant pieces of complexity. First, we don't want to
    // mix and match e.g. Variant0, Object looks dumb. Second, we don't
    // necessarily know type name resolution until later, but--I suppose we
    // *do* know there will be a name and we *do* know the names will be unique
    // (initially I thought we'd need to choose the modality after doing *all*
    // the other type generation, etc. but now I don't think that's the
    // case--we can probably know right away if a type is going to have some
    // good name or not).
    //
    // So! We'll first try to make a set of names based on named types, then
    // make a set of onological names, and finally fall back to numbered names.
    // This could suck! Imagine an enum whose variants were all complex types
    // for which we needed to invent names because the schema declined to name
    // them: the variant names could also suck. But... meh? We'll see how it
    // shakes out.
    //
    // But without looking pretty closely at a type, how do we know if it needs
    // a name, etc? I guess we'll just suck it up and look at it.

    pub(crate) fn convert_one_of(
        &self,
        metadata: &NormalizedMetadata,
        subschemas: &[SchemaRef],
    ) -> Type<SchemaRef> {
        let proto_variants = subschemas
            .iter()
            .map(|variant_id| {
                // TODO this is where we are going to look for titles and
                // descriptions. We're going to keep walking until we hit a
                // concrete type.
                let resolved_id = self.resolve(variant_id);
                let schema = self.get(&resolved_id);
                ProtoVariant {
                    id: resolved_id,
                    schema,
                    name: None,
                    description: None,
                }
            })
            .collect::<Vec<_>>();

        println!("{}", serde_json::to_string_pretty(&proto_variants).unwrap());

        let ty = if let Some(ty) = self.maybe_externally_tagged_enum(metadata, &proto_variants) {
            ty
        } else {
            // TODO ... adjacent and internal
            self.untagged_enum(metadata, &proto_variants)
        };

        ty
    }

    fn maybe_externally_tagged_enum(
        &self,
        metadata: &NormalizedMetadata,
        proto_variants: &[ProtoVariant],
    ) -> Option<Type<SchemaRef>> {
        let variants = proto_variants
            .iter()
            .map(|proto| {
                match &proto.schema.details {
                    NormalizedSchemaDetails::Anything => None,
                    NormalizedSchemaDetails::Nothing => None,
                    NormalizedSchemaDetails::Constant(value) => Some(vec![ProtoVariantExternal {
                        proto: Cow::Borrowed(proto),
                        kind: ProtoVariantExternalKind::Simple(value.as_str()?.to_string()),
                    }]),
                    NormalizedSchemaDetails::Wrapper(_) => {
                        unreachable!("we should have already eliminated this possibility")
                    }
                    NormalizedSchemaDetails::ExclusiveOneOf { subschemas, .. } => subschemas
                        .iter()
                        .map(|id| {
                            let resolved_id = self.resolve(id);
                            let resolved_schema = self.get(&resolved_id);

                            if let NormalizedSchemaDetails::Constant(value) =
                                &resolved_schema.details
                            {
                                Some(ProtoVariantExternal {
                                    proto: Cow::Owned(ProtoVariant {
                                        id: resolved_id,
                                        schema: resolved_schema,
                                        name: None,
                                        description: None,
                                    }),
                                    kind: ProtoVariantExternalKind::Simple(
                                        value.as_str()?.to_string(),
                                    ),
                                })
                            } else {
                                None
                            }
                        })
                        .collect::<Option<Vec<_>>>(),
                    NormalizedSchemaDetails::Object(
                        // TODO more checks?
                        // TODO required!
                        NormalizedObject { fields, .. },
                    ) if fields.len() == 1 => {
                        let (field_name, field) = fields.iter().next().unwrap();
                        Some(vec![ProtoVariantExternal {
                            proto: Cow::Borrowed(proto),
                            kind: ProtoVariantExternalKind::Typed(
                                field_name.clone(),
                                &field.schema,
                            ),
                        }])
                    }
                    _ => None,
                }
            })
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .flatten()
            .map(|ProtoVariantExternal { proto, kind }| {
                match kind {
                    ProtoVariantExternalKind::Simple(variant_name) => {
                        let rust_name = variant_name.to_pascal_case();
                        let rename = (variant_name != rust_name).then_some(variant_name);
                        let mut variant = EnumVariant::new(rust_name, VariantDetails::Unit);
                        if let Some(rename) = rename {
                            variant = variant.with_rename(rename);
                        }
                        if let Some(description) = &proto.description {
                            variant = variant.with_description(description.clone());
                        }
                        variant
                    }
                    ProtoVariantExternalKind::Typed(variant_name, schema_ref) => {
                        // TODO 5.15.2026
                        // This is actually trickier--we have to decide if
                        // we're going to inline the struct or refer to the
                        // referenced type. If we refer to the referenced type
                        // (and we're the only reference to it) then we'll sort
                        // of want to eliminate it from the output.
                        let rust_name = variant_name.to_pascal_case();
                        let rename = (variant_name != rust_name).then_some(variant_name);
                        let mut variant =
                            EnumVariant::new(rust_name, VariantDetails::Item(schema_ref.clone()));
                        if let Some(rename) = rename {
                            variant = variant.with_rename(rename);
                        }
                        if let Some(description) = &proto.description {
                            variant = variant.with_description(description.clone());
                        }
                        variant
                    }
                }
                // todo!();
                // EnumVariant {
                //     variant_name,
                //     description: proto.description.clone(),
                //     details: (),
                // }
            })
            .collect::<Vec<_>>();

        let mut type_enum = Enum::new()
            .tag_type(EnumTagType::External)
            .variants(variants);
        if let Some(description) = &metadata.description {
            type_enum = type_enum.description(description.clone());
        }
        Some(Type::Enum(type_enum))
    }

    fn untagged_enum(
        &self,
        metadata: &NormalizedMetadata,
        proto_variants: &[ProtoVariant],
    ) -> Type<SchemaRef> {
        // 6/27/2025
        // I need to figure out decent names for the variants... and I'm a
        // little unhappy that I may not know the names of the types yet. I
        // wonder if I'm going to end up needing another pass in here, but I'm
        // trying to put that out of my mind so that I can just get something
        // done.

        // Variants names should all be "of a kind" meaning that we shouldn't
        // mix and match. We'll first try to apply names from the schemas (i.e.
        // the tiles and JSON paths); then we'll use type classification
        // (integer, boolean, object), and finally we'll fall back on
        // Variant{n}.

        let variant_names = if let Some(title_names) = proto_variants
            .iter()
            .map(|proto| {
                proto
                    .name
                    .clone()
                    .or_else(|| proto.schema.metadata.title.clone())
            })
            .collect::<Option<Vec<_>>>()
        {
            todo!()
        } else if let Some(kind_names) = maybe_kind_names(&self.graph, proto_variants) {
            kind_names
        } else {
            (0..proto_variants.len())
                .map(|ii| format!("Variant{ii}"))
                .collect()
        };
        println!("{}", serde_json::to_string_pretty(&variant_names).unwrap());

        let variants = proto_variants
            .iter()
            .zip(variant_names)
            .map(|(proto, variant_name)| {
                let details = if let Some(struct_props) =
                    self.xxx_maybe_struct_props(&proto.id, proto.schema)
                {
                    VariantDetails::Struct(struct_props)
                } else {
                    VariantDetails::Item(proto.id.clone())
                };

                let mut variant = EnumVariant::new(variant_name, details);
                if let Some(description) = &proto.description {
                    variant = variant.with_description(description.clone());
                }
                variant
            })
            .collect::<Vec<_>>();

        let mut type_enum = Enum::new()
            .tag_type(EnumTagType::Untagged)
            .variants(variants);
        if let Some(description) = &metadata.description {
            type_enum = type_enum.description(description.clone());
        }
        Type::Enum(type_enum)
    }

    fn xxx_maybe_struct_props(
        &self,
        id: &SchemaRef,
        schema: &NormalizedSchema,
    ) -> Option<Vec<StructProperty<SchemaRef>>> {
        // TODO somehow I need to know if this is a type that's going to have a
        // name.
        // TODO or we somehow defer that decision to the Typespace's finalize step?
        let object = match &schema.details {
            NormalizedSchemaDetails::Object(obj) => obj,
            _ => return None,
        };

        let result = self.convert_object(id, &schema.metadata, object);
        let Type::Struct(struct_ty) = result.primary else {
            return None;
        };

        println!("{:#?}", struct_ty);

        Some(struct_ty.get_properties().to_vec())
    }
}

fn maybe_kind_names(
    graph: &NormalizedSchemaGraph,
    proto_variants: &[ProtoVariant],
) -> Option<Vec<String>> {
    let type_list = proto_variants
        .iter()
        .map(|proto| kind_name(graph, &proto.id, &mut BTreeSet::new()))
        .collect::<Option<Vec<_>>>()?;

    let type_set = type_list.iter().collect::<BTreeSet<_>>();

    (type_list.len() == type_set.len()).then(|| type_list)
}

/// The kind a variant takes its name from, when the node has one: the JSON
/// type of a value or constant, the target's kind for a wrapper, and the one
/// kind every member shares for an exclusive `oneOf`. `Anything`, `Nothing`,
/// and a `oneOf` of mixed kinds have none. `path` refuses a cycle of
/// wrappers.
fn kind_name(
    graph: &NormalizedSchemaGraph,
    id: &SchemaRef,
    path: &mut BTreeSet<SchemaRef>,
) -> Option<String> {
    if !path.insert(id.clone()) {
        return None;
    }
    let kind = match &graph.get_schema_inner(id).details {
        NormalizedSchemaDetails::Wrapper(target) => kind_name(graph, target, path),
        NormalizedSchemaDetails::ExclusiveOneOf { subschemas } => {
            let kinds = subschemas
                .iter()
                .map(|member| kind_name(graph, member, path))
                .collect::<Option<BTreeSet<_>>>()?;
            (kinds.len() == 1).then(|| kinds.into_iter().next().unwrap())
        }
        details => concrete_kind_name(details),
    };
    path.remove(id);
    kind
}

/// Returns a variant name string for a schema's type, if one can be determined
/// unambiguously from the concrete details. Returns None for types that don't
/// have a meaningful single-word kind (Anything, Nothing, Constant, Wrapper).
fn concrete_kind_name(details: &NormalizedSchemaDetails) -> Option<String> {
    match details {
        NormalizedSchemaDetails::Boolean => Some("Boolean".to_string()),
        NormalizedSchemaDetails::Integer(_) => Some("Integer".to_string()),
        NormalizedSchemaDetails::Number(_) => Some("Number".to_string()),
        NormalizedSchemaDetails::String(_) => Some("String".to_string()),
        NormalizedSchemaDetails::Array(_) => Some("Array".to_string()),
        NormalizedSchemaDetails::Object(_) => Some("Object".to_string()),
        NormalizedSchemaDetails::Null => Some("Null".to_string()),
        // Constant values carry a type derived from the JSON value kind.
        NormalizedSchemaDetails::Constant(v) => match v {
            serde_json::Value::Null => Some("Null".to_string()),
            serde_json::Value::Bool(_) => Some("Boolean".to_string()),
            serde_json::Value::Number(_) => Some("Number".to_string()),
            serde_json::Value::String(_) => Some("String".to_string()),
            serde_json::Value::Array(_) => Some("Array".to_string()),
            serde_json::Value::Object(_) => Some("Object".to_string()),
        },
        // Wrappers and exclusive `oneOf`s are read through by `kind_name`.
        NormalizedSchemaDetails::Anything
        | NormalizedSchemaDetails::Nothing
        | NormalizedSchemaDetails::Wrapper(_)
        | NormalizedSchemaDetails::ExclusiveOneOf { .. } => None,
    }
}

#[derive(Clone, Debug, serde::Serialize)]
struct ProtoVariant<'a> {
    id: SchemaRef,
    schema: &'a NormalizedSchema,
    /// A name from a part of the schema.
    name: Option<String>,
    /// A comment from a part of the schema.
    description: Option<String>,
}

struct ProtoVariantExternal<'a> {
    proto: Cow<'a, ProtoVariant<'a>>,
    kind: ProtoVariantExternalKind<'a>,
}

enum ProtoVariantExternalKind<'a> {
    Simple(String),
    Typed(String, &'a SchemaRef),
}
