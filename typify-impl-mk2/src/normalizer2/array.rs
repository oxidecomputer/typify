use crate::{
    normalizer2::{Normalizer2, Observation, Satisfiable, Simplify2State},
    schemalet::{SchemaRef, SchemaletMetadata, SchemaletValueArray},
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
        // Outcome helpers
        let unsatisfiable = || todo!();
        let constant_empty = || todo!();
        let trim_array_to_max = |max: usize| todo!();
        let remove_items = || todo!();

        let min_items = array.min_items.unwrap_or(0) as usize;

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
