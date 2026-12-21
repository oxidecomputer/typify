use std::collections::{BTreeMap, VecDeque};

use log::{debug, trace};
use typespace::{
    build::{Native, Type},
    settings::Settings,
    TypespaceBuilder, TypespaceTraitSet,
};
use url::Url;

use crate::{
    bundler::Bundle,
    convert::{ConvertResult, Converter},
    naming,
    normalizer::Normalizer,
    normalizer2::Normalizer2,
    schemalet::SchemaRef,
};

/// The finalized collection of types generated from the added schemas.
pub type Typespace = ::typespace::Typespace<SchemaRef>;

#[derive(Debug, serde::Deserialize, Default)]
pub struct TypifySettings {
    convert: Vec<TypifyConvert>,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct TypifyConvert {
    /// JSON Schema that is evaluated for each schema being converted. If it
    /// validates successfully, then the schema is converted into the given
    /// type.
    pattern: serde_json::Value,

    /// The external, native type that replaces the schema when the pattern
    /// matches.
    native: TypespaceNativeType,
}

// TODO 9/15/2025
// Placeholder type for non-generated types. We're going to want some mechanism
// to specify the traits we care about so that users have to specify which ones
// are implemented. I'm considering a struct of booleans so that things fail to
// compile if we start to care about some new trait.
/// Used to specify external, replacement types whose use augments how types
/// are constructed.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct TypespaceNativeType {
    pub name: String,
}

impl TypifySettings {
    pub fn with_convert(
        &mut self,
        pattern: serde_json::Value,
        type_name: impl ToString,
    ) -> &mut Self {
        self.convert.push(TypifyConvert {
            pattern,
            native: TypespaceNativeType {
                name: type_name.to_string(),
            },
        });
        self
    }
}

pub type Result<T> = std::result::Result<T, anyhow::Error>;

pub struct TypeId(pub SchemaRef);

/// Object for accumulating a collection of processed schemas. Each schema is
/// processed one-at-a-time and added to that canonical representation. Once
/// all desired schemas have been added, the `typify` method converts these
/// into a `Typespace` that can be used for code generation.
pub struct Typify {
    // TODO 4/6/2026
    // Making this an owned object for now, but I think it should be either an
    // owned object or a ref (but Cow requires Clone, which Bundle doesn't
    // currently implement).
    bundle: Bundle,
    normalizer: Normalizer,
    normalizer2: Normalizer2,
    roots: Vec<(SchemaRef, Typify2NameHint)>,
}

pub enum Typify2NameHint {
    Mandatory(String),
    Suggested(String),
}

impl Typify {
    /// Start a new collection of processed schemas within the provided
    /// `Bundle`.
    pub fn new_with_bundle(bundle: Bundle) -> Self {
        Self {
            bundle,
            normalizer: Default::default(),
            normalizer2: Default::default(),
            roots: Default::default(),
        }
    }

    /// Add a new type (and any supporting types) by looking up the provided
    /// id in the associated `Bundle` of schema data. The applicable schema
    /// specification is determined by the value in the document named by the
    /// provided id; to override that value, use facilities of the `Bundle`.
    /// The provided `name_hint` influences the name of the generated type.
    pub fn add_type(&mut self, id: impl AsRef<str>, name_hint: Typify2NameHint) -> Result<TypeId> {
        let id = if id.as_ref().contains('#') {
            id.as_ref().to_string()
        } else {
            format!("{}#", id.as_ref())
        };

        // TODO 6/16/2026
        // We're going to shadow build the new Normalizer2
        let _root_ref = self.normalizer2.add(&self.bundle, &id)?;

        let root_ref = self.normalizer.add(&self.bundle, &id)?;

        self.roots.push((root_ref.clone(), name_hint));

        Ok(TypeId(root_ref))
    }

    // TODO 4/6/2026
    // Typespace settings should only be needed when rendering to an
    // Codespace... which isn't implemented yet.
    pub fn typify(
        self,
        settings: TypifySettings,
        typespace_settings: Settings,
    ) -> Result<Typespace> {
        let Self {
            bundle,
            normalizer: _,
            normalizer2,
            roots,
        } = self;

        // The converter reads normalizer2's output through the old
        // normalizer's canonical-to-normalized translation.
        let bridge = Normalizer {
            raw: Default::default(),
            canonical: normalizer2.into_normalized_graph()?,
        };

        let mut converter = Converter::new(bridge.to_normalized_graph());
        let mut work = VecDeque::new();
        roots.into_iter().for_each(|(schema_ref, name)| {
            work.push_front(schema_ref.clone());

            // TODO 4/6/2026
            // Jank alert. I need a way to specify the different kinds of
            // hints.
            let xxx = match name {
                Typify2NameHint::Mandatory(name) => name,
                Typify2NameHint::Suggested(name) => name,
            };
            trace!("typify name {schema_ref} {xxx}");
            converter.set_name(schema_ref, xxx);
        });

        // Converted types are accumulated here--with placeholder names--until
        // conversion is complete; only after the naming pass has resolved a
        // name for every named type are they inserted into the (standalone)
        // TypespaceBuilder, which requires fully-named types.
        let mut converted = BTreeMap::<SchemaRef, Type<SchemaRef>>::new();
        let mut name_hints = BTreeMap::<SchemaRef, Vec<naming::NameHint>>::new();

        'outer: while let Some(work_id) = work.pop_front() {
            debug!("work on {work_id}");

            // If we've already converted this type, we can skip it. Note that
            // this may mean we saw it in a previous iteration of this loop or
            // in a previous invocation of this method.
            if converted.contains_key(&work_id) {
                continue;
            }

            // TODO 7/2/2025
            // Not sure if this is the right place to look for a name, but
            // maybe it's okay. At this point we know that the path really is
            // about to have a type at this location, and we don't know that
            // any sooner.
            //
            // Note that we need to have something more generic than $defs and
            // I'm not sure we're always going to apply this heuristic.
            //
            // TODO 7/10/2025
            // In sum: there's more thinking to do here.
            if let SchemaRef::Id(path) = &work_id {
                let url = Url::parse(path).unwrap();

                if let Some(fragment) = url.fragment() {
                    if let Some(name) = fragment.strip_prefix("/$defs/") {
                        if !name.contains('/') {
                            converter.set_name(work_id.clone(), name.to_string());
                        }
                    }
                }
            }

            // Get the original JSON that defined this type.
            // TODO 9.15.2025
            // In the future we can add this as content that the Typespace
            // may add to the doc comment for the type.
            let maybe_original_json = match &work_id {
                // TODO 6/9/2026
                // Claude made a synthetic url-like ID at some point for the
                // Anything schema. This really shouldn't fail for
                // SchemaRef::Ids, but we can sort that out later.
                SchemaRef::Id(id) => bundle.get_fully_qualified(id).ok(),
                _ => None,
            };

            // Compare the original JSON schema against each of the specified
            // conversions in the settings. If there's a match, we use the
            // provided type.
            if let Some(original_json) = maybe_original_json {
                for conv in &settings.convert {
                    if jsonschema::is_valid(&conv.pattern, original_json) {
                        // TODO 3/31/2026
                        // Need to fill in impls and type params
                        let typ = Type::Native(
                            Native::new(&conv.native.name, TypespaceTraitSet::empty(), vec![])
                                .with_rest_unknown(),
                        );
                        converted.insert(work_id.clone(), typ);
                        continue 'outer;
                    }
                }
            }

            let ConvertResult {
                primary,
                additional,
                name_hints: convert_hints,
            } = converter.convert(&work_id, maybe_original_json);
            let children = primary.children();

            if !children.is_empty() {
                trace!("work_id {work_id} children {children:?}");
            }

            work.extend(children);

            for (hint_id, hint) in convert_hints {
                name_hints.entry(hint_id).or_default().push(hint);
            }

            converted.insert(work_id.clone(), primary);
            for (add_id, add_type) in additional {
                let add_children = add_type.children();

                if !add_children.is_empty() {
                    trace!("add_id {add_id} children {add_children:?}");
                }

                work.extend(add_children);

                if !converted.contains_key(&add_id) {
                    converted.insert(add_id, add_type);
                }
            }
        }

        // Resolve a name for every named type; the fixed names known to the
        // converter (caller hints and $defs segments) take precedence over
        // converter-emitted and structural hints.
        let names = naming::resolve_names(&converted, converter.known_names(), &name_hints);

        let mut typespace_builder = TypespaceBuilder::new(typespace_settings);
        for (id, typ) in converted {
            // Named shapes leave the converter under construction (no
            // name); apply the resolved name and build the finished type
            // here. Unnamed types pass through as-is.
            let typ = if typ.is_named() {
                let name = names
                    .get(&id)
                    .expect("the naming pass covers every named type")
                    .clone();
                match typ {
                    Type::Struct(type_struct) => type_struct.name(name).build()?,
                    Type::Enum(type_enum) => type_enum.name(name).build()?,
                    Type::UnitStruct(unit_struct) => unit_struct.name(name).build()?,
                    Type::TupleStruct(tuple_struct) => tuple_struct.name(name).build()?,
                    Type::NewtypeStruct(newtype_struct) => newtype_struct.name(name).build()?,
                    Type::TypeAlias(type_alias) => type_alias.name(name).build()?,
                    _ => unreachable!("is_named covers exactly the shape variants"),
                }
            } else {
                typ
            };
            typespace_builder.insert(id, typ)?;
        }

        // Containment cycles are broken with Box types whose IDs we mint
        // here.
        Ok(typespace_builder.finalize(|inner_id| SchemaRef::Box(Box::new(inner_id.clone())))?)
    }

    #[doc(hidden)]
    pub fn canonical_output(&self) -> String {
        self.normalizer.canonical_output()
    }
}
