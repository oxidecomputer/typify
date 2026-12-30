use typespace::build::{NewtypeConstraints, NewtypeStruct, TupleStruct, Type};

use crate::{
    convert::{ConvertResult, Converter},
    naming::NameHint,
    normalized::{NormalizedMetadata, NormalizedSchemaArray},
    schemalet::{SchemaRef, SchemaletDetails},
};

impl Converter {
    pub(crate) fn convert_array(
        &self,
        id: &SchemaRef,
        metadata: &NormalizedMetadata,
        array: &NormalizedSchemaArray,
    ) -> ConvertResult {
        match array {
            // Tuple
            //
            // A vanilla, no-nonsense tuple has a fixed number of items (min
            // and max are equal). We take the first N items from `prefixItems`
            // (nee `items` prior to JSON Schema 2020-12) and any additional
            // items from `items` (or `additionalItems` prior to JSON Schema
            // 2020-12). Note that our canonical form mimics the simpler,
            // modern, backward-incompatible 2020-12+ format.
            // TODO 1/10/2026
            // If we just have items and prefix_items is None/empty we should
            // produce a fixed length array type; when prefix_items is
            // non-empty, we should produce a tuple.
            NormalizedSchemaArray {
                items,
                prefix_items,
                max_items: Some(max_items),
                min_items: Some(min_items),
                unique_items: false,
            } if max_items == min_items && *max_items > 0 => {
                // TODO 11/14/2025
                // One thing I'm not sure about is tuple-like structs i.e.
                // named tuple types.
                // TODO 1/10/2026
                // I'm not sure what I was unsure about. Certainly we need to
                // make a decision somewhere to turn tuples we really care
                // about into named, struct tuples. That could be here (if we
                // could infer that this is an important type) or it could be
                // in the caller who would convert a tuple into a tuple struct.
                // In other cases we **need** to use a tuple struct because we
                // need a custom serialization (e.g. flattened sequences).

                let types = prefix_items
                    .iter()
                    .map(|item_id| self.resolve_and_get_stuff(item_id).id.clone())
                    .chain(std::iter::repeat_with(|| {
                        self.resolve_and_get_stuff(items).id.clone()
                    }))
                    .take(*max_items as usize)
                    .collect::<Vec<_>>();

                Type::Tuple(types).into()
            }

            // Tuple
            //
            // A tuple with a variable-length "rest" component.
            //
            // TODO 1/10/2026 note that we're pretty restrictive here at the
            // moment, but we can get fancier in the future.
            NormalizedSchemaArray {
                items,
                prefix_items,
                max_items,
                min_items: Some(min_items),
                unique_items: false,
            } if !prefix_items.is_empty() && prefix_items.len() == *min_items as usize => {
                assert!(*min_items <= prefix_items.len() as u64);

                let types = prefix_items
                    .iter()
                    .map(|item_id| self.resolve_and_get_stuff(item_id).id.clone())
                    .collect::<Vec<_>>();

                let inner_metadata = NormalizedMetadata::default();
                let inner_array = NormalizedSchemaArray {
                    items: items.clone(),
                    prefix_items: vec![],
                    max_items: max_items.as_ref().map(|v| v - *min_items),
                    min_items: None,
                    unique_items: false,
                };

                let inner_id = SchemaRef::Child(Box::new(id.clone()), "@inner".to_string());

                let ConvertResult {
                    primary: inner_ty,
                    additional,
                    mut name_hints,
                } = self.convert_array(&inner_id, &inner_metadata, &inner_array);

                // TODO 3/7/2026
                // This assertion appears to be invalid. For example, if the
                // "rest" field has length constraints (or contains
                // constraints), we would expect there to be more than merely
                // the primary type.
                assert!(additional.is_empty());

                // The "rest" type is usually unnamed (e.g. a Vec); should it
                // turn out to be a named type, derive its name from that of
                // this tuple struct.
                name_hints.push((
                    inner_id.clone(),
                    NameHint::Parent(id.clone(), "rest".to_string()),
                ));

                let mut tuple_struct = TupleStruct::new().fields(types).rest(inner_id.clone());
                if let Some(description) = &metadata.description {
                    tuple_struct = tuple_struct.description(description.clone());
                }
                let primary = Type::TupleStruct(tuple_struct);

                ConvertResult {
                    primary,
                    additional: vec![(inner_id, inner_ty)].into_iter().collect(),
                    name_hints,
                }
            }

            // An unbounded array. Depending on the value of unique_items this
            // is modeled as a Vec (false or absent) or a Set (true).
            // TODO 3/7/2026
            // Note that the proper rendering of a Set requires that the
            // referenced type implement certain traits that we didn't do
            // properly in typify 1
            NormalizedSchemaArray {
                items,
                prefix_items,
                max_items: None,
                min_items: None,
                unique_items,
            } if prefix_items.is_empty() => {
                let item_id = self.resolve_and_get_stuff(items).id.clone();

                let primary = if *unique_items {
                    Type::Set(item_id)
                } else {
                    Type::Vec(item_id)
                };

                primary.into()
            }

            // A constrained array.
            NormalizedSchemaArray {
                items,
                prefix_items,
                max_items,
                min_items,
                unique_items,
            } if prefix_items.is_empty() => {
                // First construct the unconstrained type; we could probably
                // do this more directly, but we'll rely on our implementation
                // above for now.
                let inner_metadata = NormalizedMetadata::default();
                let inner_array = NormalizedSchemaArray {
                    items: items.clone(),
                    prefix_items: vec![],
                    max_items: None,
                    min_items: None,
                    unique_items: *unique_items,
                };

                let inner_id = SchemaRef::Child(Box::new(id.clone()), "@inner".to_string());

                let ConvertResult {
                    primary: inner_ty,
                    mut additional,
                    name_hints,
                } = self.convert_array(&inner_id, &inner_metadata, &inner_array);

                // Otherwise why are we here?
                assert!(min_items.is_some() || max_items.is_some());

                let constraints = NewtypeConstraints::Array {
                    min: min_items.map(|min| min as usize),
                    max: max_items.map(|max| max as usize),
                };

                let mut newtype = NewtypeStruct::new(inner_id.clone()).constraints(constraints);
                if let Some(description) = &metadata.description {
                    newtype = newtype.description(description.clone());
                }
                let ty = Type::NewtypeStruct(newtype);

                additional.insert(inner_id, inner_ty);

                ConvertResult {
                    primary: ty,
                    additional,
                    name_hints,
                }
            }

            _ => {
                todo!(
                    "unhandled array {}",
                    serde_json::to_string_pretty(array).unwrap(),
                )
            }
        }
    }
}
