//! The normalizer's input: the schemalets of every schema reachable from
//! the ids added, with references resolved.

use std::collections::BTreeMap;

use log::debug;

use crate::{
    bundler::{Bundle, Context},
    schemalet::{to_schemalets, SchemaRef, Schemalet, SchemaletDetails},
    typify::Result,
};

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
