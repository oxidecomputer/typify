use crate::{
    normalizer2::{Normalizer2, Observation, Satisfiable, Simplify2State},
    schemalet::{
        SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue,
        SchemaletValueArray,
    },
};

impl Normalizer2 {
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
    pub(super) fn simplify2_array(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        array: &SchemaletValueArray,
    ) -> Simplify2State {
        println!("Simplifying array: {:?}", array);
        let min_items = array.min_items.unwrap_or(0) as usize;

        // Outcome helpers
        let progress = |details: SchemaletDetails| Simplify2State::Progress {
            node: Schemalet::new(details, metadata.clone()),
            referenced: Vec::new(),
        };
        let unsatisfiable = || progress(SchemaletDetails::Nothing);
        let constant_empty =
            || progress(SchemaletDetails::Constant(serde_json::Value::Array(vec![])));
        // The array holds at most `max` items: the prefix is cut there, and
        // `items` goes when the prefix already fills every position. A cap
        // under `minItems` leaves nothing; a cap of zero leaves `[]`.
        let trim_array_to_max = |max: usize| {
            if max < min_items {
                return unsatisfiable();
            }
            if max == 0 {
                return constant_empty();
            }
            let prefix_items = array
                .prefix_items
                .as_ref()
                .map(|items| items.iter().take(max).cloned().collect::<Vec<_>>());
            let prefix_len = prefix_items.as_ref().map_or(0, |items| items.len());
            progress(SchemaletDetails::Value(SchemaletValue::Array(
                SchemaletValueArray {
                    items: array.items.clone().filter(|_| prefix_len < max),
                    prefix_items,
                    max_items: Some(max as u64),
                    min_items: array.min_items,
                    unique_items: array.unique_items,
                },
            )))
        };
        // The prefix fills every position, so `items` applies to none.
        let remove_items = || {
            progress(SchemaletDetails::Value(SchemaletValue::Array(
                SchemaletValueArray {
                    items: None,
                    ..array.clone()
                },
            )))
        };

        // If we can take the simple of trimming the array, let's do that
        // and call it simpler.
        if let Some(max_items) = array.max_items {
            if min_items > max_items as usize {
                return unsatisfiable();
            }

            let prefix_items_len = array
                .prefix_items
                .as_ref()
                .map(|items| items.len())
                .unwrap_or(0);

            match (max_items as usize, prefix_items_len) {
                // No items
                (0, _) => return constant_empty(),

                // No prefix items; nothing to do.
                (_, 0) => (),

                (max, prefix) if max < prefix => return trim_array_to_max(max),
                (max, prefix) if max == prefix && array.items.is_some() => return remove_items(),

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
        // to remove it.
        if let Some(new_max) = prefix_items_satisfiable
            .iter()
            .position(|s| *s == Satisfiable::No)
        {
            return trim_array_to_max(new_max);
        }

        // If the items schema is unsatisfiable, the new max is the number of
        // prefix items.
        if items_satisfiable == Satisfiable::No {
            return trim_array_to_max(array.prefix_items.as_ref().map_or(0, |items| items.len()));
        }

        if prefix_items_satisfiable
            .iter()
            .all(|s| *s == Satisfiable::Yes)
            && items_satisfiable == Satisfiable::Yes
        {
            return Simplify2State::Done;
        }

        // If we haven't already proven that this array is satisfiable, let's
        // consider it.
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

                _ if prefix_items_satisfiable.iter().all(Satisfiable::is_yes)
                    && items_satisfiable.is_yes() =>
                {
                    Satisfiable::Yes
                }
                _ => Satisfiable::Unknown,
            };

            if satisfiable.is_yes() {
                return Simplify2State::Observation {
                    observations: vec![Observation::Satisfiable],
                };
            }
        }

        Simplify2State::Stuck
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        normalizer2::{
            test_util::{anything, array, graph, id, nothing, string},
            Normalizer2, Observation, Simplify2State,
        },
        schemalet::{SchemaletDetails, SchemaletMetadata, SchemaletValue, SchemaletValueArray},
    };

    fn simplify(normalizer: &Normalizer2, node: &str) -> Simplify2State {
        let SchemaletDetails::Value(SchemaletValue::Array(array)) =
            &normalizer.graph.nodes[&id(node)].details
        else {
            panic!("{node} is not an array");
        };
        normalizer.simplify2_array(&id(node), &SchemaletMetadata::default(), array)
    }

    fn progress(state: Simplify2State) -> SchemaletDetails {
        let Simplify2State::Progress { node, .. } = state else {
            panic!("expected progress, got {state:?}");
        };
        node.details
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
        let normalizer = graph(
            [("a", array().prefix(&["n"]).min_items(1)), ("n", nothing())],
            &[],
        );
        assert!(matches!(
            progress(simplify(&normalizer, "a")),
            SchemaletDetails::Nothing
        ));
    }

    #[test]
    fn unsatisfiable_items_cap_the_length_at_the_prefix() {
        let normalizer = graph(
            [
                ("a", array().prefix(&["x", "y"]).items("n")),
                ("x", anything()),
                ("y", anything()),
                ("n", nothing()),
            ],
            &[],
        );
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
        assert!(matches!(simplify(&normalizer, "a"), Simplify2State::Done));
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
            Simplify2State::Observation { observations } if observations == [Observation::Satisfiable]
        ));
    }
}
