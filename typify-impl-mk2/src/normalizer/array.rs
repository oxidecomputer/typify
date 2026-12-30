use crate::{
    normalizer::{Normalizer, Observation, Outcome, Satisfiable},
    schemalet::{SchemaRef, SchemaletDetails, SchemaletValue, SchemaletValueArray},
};

impl Normalizer {
    /// An array in its normalized form should contain no (reachable)
    /// unsatisfiable elements. For example, consider a schema like this:
    ///
    /// ```json
    /// {
    ///   "type": "array",
    ///   "prefixItems": [
    ///     { "type": "string" },
    ///     false
    ///   ],
    ///   "items": { "type": "string" }
    /// }
    /// ```
    ///
    /// We don't want to end up with a type like this:
    ///     `X(String, Never, #[flatten] Vec<String>)`
    ///
    /// Instead, we need to observe that the second element is unsatisfiable
    /// to produce a normalized form corresponding to this schema:
    ///
    /// ```json
    /// {
    ///   "type": "array",
    ///   "prefixItems": [
    ///     { "type": "string" }
    ///   ],
    ///   "maxItems": 1
    /// }
    /// ```
    ///
    /// (In fact, there's an implicit choice in there! We could just as easily
    /// have used `items` rather than `prefixItems`... which we'll discuss
    /// later.)
    ///
    /// While we don't need to know the complete and final form of all child
    /// types, we do need to know whether child types (at least most of them)
    /// **might be** unsatisfiable.
    ///
    /// As with all other nodes, we can also make progress by determining if
    /// this array is potentially unsatisfiable. For an array, this means
    /// checking that all elements in the first `minItems` positions are
    /// satisfiable.
    ///
    /// We preserve important structural choices from the input schema as much
    /// as possible. For example, these two schemas are functionally
    /// equivalent:
    ///
    /// ```json
    /// {
    ///   "type": "array",
    ///   "prefixItems": [
    ///     { "type": "string" },
    ///     { "type": "string" }
    ///   ],
    ///   "minItems": 2,
    ///   "maxItems": 2
    /// }
    /// ```
    /// ```json
    /// {
    ///   "type": "array",
    ///   "items": { "type": "string" },
    ///   "minItems": 2,
    ///   "maxItems": 2
    /// }
    /// ```
    ///
    /// We intentionally preserve these input structures to allow the implied
    /// intent through. The former might reasonably be rendered as `(String,
    /// String)` and the latter as `[String; 2]`.
    pub(super) fn simplify_array(
        &self,
        schema_ref: &SchemaRef,
        array: &SchemaletValueArray,
    ) -> Outcome {
        // TODO 12/29/2026
        // We never check uniqueItems and there are some cases where it can
        // make things unsatisfiable e.g. if two prefixItems are identical
        // constants or if minItems is 2 and items is a constant. That said,
        // I'm not sure we'll be able to deal with that here since constant
        // folding is its own pass.
        println!("Simplifying array: {:?}", array);
        let min_items = array.min_items.unwrap_or(0) as usize;

        // If we can take the step of trimming the array, let's do that and
        // call it simpler.
        if let Some(max_items) = array.max_items {
            if min_items > max_items as usize {
                return Outcome::unsatisfiable();
            }

            let prefix_items_len = array
                .prefix_items
                .as_ref()
                .map(|items| items.len())
                .unwrap_or(0);

            match (max_items as usize, prefix_items_len) {
                // No items; it's constant empty array
                (0, _) => return Outcome::constant(serde_json::Value::Array(Vec::new())),

                // No prefix items; nothing to do
                (_, 0) => (),

                // We can snip off some prefix items (and remove items)
                (max, prefix) if max < prefix => {
                    // There must be prefix items
                    let new_prefix_items = array
                        .prefix_items
                        .as_ref()
                        .expect("0 <= max < prefix")
                        .iter()
                        .take(max)
                        .cloned()
                        .collect();
                    return Outcome::progress(SchemaletDetails::Value(SchemaletValue::Array(
                        SchemaletValueArray {
                            items: None,
                            prefix_items: Some(new_prefix_items),
                            ..array.clone()
                        },
                    )));
                }

                // We can remove the items
                (max, prefix) if max == prefix && array.items.is_some() => {
                    return Outcome::progress(SchemaletDetails::Value(SchemaletValue::Array(
                        SchemaletValueArray {
                            items: None,
                            ..array.clone()
                        },
                    )));
                }

                _ => (),
            }
        }

        let prefix_items_satisfiable = array
            .prefix_items
            .iter()
            .flatten()
            .map(|item| self.get_satisfiable(item))
            .collect::<Vec<_>>();

        // If items are absent (None) any value is permitted.
        let items_satisfiable = match &array.items {
            Some(item) => self.get_satisfiable(item),
            None => Satisfiable::Yes,
        };

        // If there's an unsatisfiable prefix item, we need to trim the array
        // to remove it. We can also drop items as unreachable.
        if let Some(new_max) = prefix_items_satisfiable.iter().position(Satisfiable::is_no) {
            let new_prefix_items = array
                .prefix_items
                .as_ref()
                .expect("must be present if one is unsatisfiable")
                .iter()
                .take(new_max)
                .cloned()
                .collect();
            return Outcome::progress(SchemaletDetails::Value(SchemaletValue::Array(
                SchemaletValueArray {
                    items: None,
                    prefix_items: Some(new_prefix_items),
                    max_items: Some(new_max as u64),
                    ..array.clone()
                },
            )));
        }

        // If items is unsatisfiable, the new max is the number of prefix
        // items (all of which are known to be satisfiable at this point).
        if items_satisfiable.is_no() {
            return Outcome::progress(SchemaletDetails::Value(SchemaletValue::Array(
                SchemaletValueArray {
                    max_items: Some(prefix_items_satisfiable.len() as u64),
                    ..array.clone()
                },
            )));
        }

        // Prefix items and items are satisfiable; we're structurally done.
        if prefix_items_satisfiable.iter().all(Satisfiable::is_yes) && items_satisfiable.is_yes() {
            return Outcome::Done;
        }

        // If we haven't already proven that this array is satisfiable, let's
        // evaluate it now for satisfiability.
        if let Satisfiable::Unknown = self.get_satisfiable(schema_ref) {
            if let Some(max_items) = array.max_items {
                assert!(min_items <= max_items as usize);
            }

            let satisfiable = match min_items {
                // If there's no required minimum then the array is trivially
                // satisfiable.
                0 => Satisfiable::Yes,

                // If the required minimum is less than or equal to the number
                // of prefix items, we can just check those.
                n if n <= prefix_items_satisfiable.len()
                    && prefix_items_satisfiable
                        .iter()
                        .take(n)
                        .all(Satisfiable::is_yes) =>
                {
                    Satisfiable::Yes
                }

                // If the required minimum exceeds the number of prefix items,
                // we need to check the satisfiability of items as well.
                _ if prefix_items_satisfiable.iter().all(Satisfiable::is_yes)
                    && items_satisfiable.is_yes() =>
                {
                    unreachable!("checked above")
                }

                _ => Satisfiable::Unknown,
            };

            if satisfiable.is_yes() {
                return Outcome::Observation {
                    observations: vec![Observation::Satisfiable],
                };
            }
        }

        Outcome::Stuck
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer::{
            test_util::{anything, array, graph, id, nothing, string},
            Normalizer, Observation, Outcome,
        },
        schemalet::{SchemaletDetails, SchemaletMetadata, SchemaletValue, SchemaletValueArray},
    };

    fn simplify(normalizer: &Normalizer, node: &str) -> Outcome {
        let SchemaletDetails::Value(SchemaletValue::Array(array)) =
            &normalizer.graph.nodes[&id(node)].details
        else {
            panic!("{node} is not an array");
        };
        normalizer.simplify_array(&id(node), array)
    }

    fn progress(state: Outcome) -> SchemaletDetails {
        let Outcome::Progress { details, .. } = state else {
            panic!("expected progress, got {state:?}");
        };
        details
    }

    fn as_array(details: &SchemaletDetails) -> &SchemaletValueArray {
        let SchemaletDetails::Value(SchemaletValue::Array(array)) = details else {
            panic!("expected an array, got {details:?}");
        };
        array
    }

    #[test]
    fn a_minimum_above_the_maximum_is_nothing() {
        let normalizer = graph([("a", array().min_items(3).max_items(2))], &[]);
        assert!(matches!(
            progress(simplify(&normalizer, "a")),
            SchemaletDetails::Nothing
        ));
    }

    #[test]
    fn a_maximum_of_zero_is_the_empty_array() {
        let normalizer = graph(
            [("a", array().max_items(0).items("s")), ("s", string())],
            &[],
        );
        assert!(matches!(
            progress(simplify(&normalizer, "a")),
            SchemaletDetails::Constant(v) if v == serde_json::json!([])
        ));
    }

    #[test]
    fn a_maximum_below_the_prefix_cuts_the_prefix_and_drops_items() {
        let normalizer = graph(
            [
                (
                    "a",
                    array().prefix(&["x", "y", "z"]).items("s").max_items(2),
                ),
                ("x", anything()),
                ("y", anything()),
                ("z", anything()),
                ("s", string()),
            ],
            &[],
        );
        let details = progress(simplify(&normalizer, "a"));
        let array = as_array(&details);
        assert_eq!(array.prefix_items.as_deref(), Some(&[id("x"), id("y")][..]));
        assert!(array.items.is_none());
        assert_eq!(array.max_items, Some(2));
    }

    #[test]
    fn a_prefix_that_fills_the_maximum_drops_items() {
        let normalizer = graph(
            [
                ("a", array().prefix(&["x", "y"]).items("s").max_items(2)),
                ("x", anything()),
                ("y", anything()),
                ("s", string()),
            ],
            &[],
        );
        let details = progress(simplify(&normalizer, "a"));
        let array = as_array(&details);
        assert_eq!(array.prefix_items.as_deref(), Some(&[id("x"), id("y")][..]));
        assert!(array.items.is_none());
    }

    #[test]
    fn an_unsatisfiable_prefix_item_caps_the_length_before_it() {
        let normalizer = graph(
            [
                ("a", array().prefix(&["x", "n", "z"]).items("s")),
                ("x", anything()),
                ("n", nothing()),
                ("z", anything()),
                ("s", string()),
            ],
            &[],
        );
        let details = progress(simplify(&normalizer, "a"));
        let array = as_array(&details);
        assert_eq!(array.prefix_items.as_deref(), Some(&[id("x")][..]));
        assert!(array.items.is_none());
        assert_eq!(array.max_items, Some(1));
    }

    #[test]
    fn an_unsatisfiable_first_item_with_a_minimum_is_nothing() {
        let mut normalizer = graph(
            [("a", array().prefix(&["n"]).min_items(1)), ("n", nothing())],
            &[],
        );
        let mut next = Vec::new();
        let first = simplify(&normalizer, "a");
        normalizer.apply(id("a"), SchemaletMetadata::default(), first, &mut next);
        assert!(matches!(
            progress(simplify(&normalizer, "a")),
            SchemaletDetails::Nothing
        ));
    }

    #[test]
    fn unsatisfiable_items_cap_the_length_at_the_prefix() {
        let mut normalizer = graph(
            [
                ("a", array().prefix(&["x", "y"]).items("n")),
                ("x", anything()),
                ("y", anything()),
                ("n", nothing()),
            ],
            &[],
        );
        let mut next = Vec::new();
        let first = simplify(&normalizer, "a");
        normalizer.apply(id("a"), SchemaletMetadata::default(), first, &mut next);

        let details = progress(simplify(&normalizer, "a"));
        let array = as_array(&details);
        assert_eq!(array.max_items, Some(2));
        assert!(array.items.is_none());
    }

    #[test]
    fn every_child_satisfiable_is_done() {
        let normalizer = graph(
            [
                ("a", array().prefix(&["x"]).items("s")),
                ("x", anything()),
                ("s", string()),
            ],
            &["x", "s"],
        );
        assert!(matches!(simplify(&normalizer, "a"), Outcome::Done));
    }

    #[test]
    fn a_satisfiable_required_prefix_makes_the_array_satisfiable() {
        let normalizer = graph(
            [
                ("a", array().prefix(&["x", "y"]).min_items(1)),
                ("x", anything()),
                ("y", anything()),
            ],
            &["x"],
        );
        assert!(matches!(
            simplify(&normalizer, "a"),
            Outcome::Observation { observations } if observations == [Observation::Satisfiable]
        ));
    }
}
