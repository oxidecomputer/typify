use std::collections::BTreeMap;

use log::debug;

use crate::{
    bundler::Bundle,
    normalizer::SchemaletGraph,
    schemalet::{
        SchemaRef, Schemalet, SchemaletDetails, SchemaletMetadata, SchemaletValue,
        SchemaletValueArray, SchemaletValueObject,
    },
    typify::Result,
};

#[derive(Debug, Default)]
pub struct Normalizer2 {
    graph: SchemaletGraph,
    observations: BTreeMap<SchemaRef, Vec<Observation>>,
}

impl Normalizer2 {
    pub(crate) fn add(&mut self, bundle: &Bundle, id: impl AsRef<str>) -> Result<SchemaRef> {
        let id = id.as_ref();

        // Add the schemalets from the bundle...
        let root_ref = self.graph.add_nodes(bundle, id)?;

        Ok(root_ref)
    }

    pub(crate) fn to_normalized_graph(&mut self) {
        let mut pass = 0;
        let mut next = self.graph.nodes.keys().cloned().collect::<Vec<_>>();
        loop {
            let mut changed = false;
            pass += 1;
            println!();
            println!("simplifying... pass {pass}");
            println!();

            // TODO 6/16/2026
            // As with the first version, we're just going to look at every
            // node every time. I need to think through termination conditions.
            // TODO 12/11/2026
            // We'll be able to get smarter here. As we modify a node, we can
            // update incoming edges to notify them that they might be able
            // to simplify.
            let mut wip = next;
            next = Vec::new();

            for schema_ref in wip.drain(..) {
                let schemalet = self.graph.get(&schema_ref);

                println!("simplifying {}", schema_ref);
                let result = self.simplify2(&schema_ref, schemalet);
                println!("  result: {:?}", result);
                match result {
                    Simplify2State::Stuck => {
                        next.push(schema_ref.clone());
                    }
                    Simplify2State::Progress { node, referenced } => {
                        next.push(schema_ref.clone());
                        next.extend(referenced.iter().map(|(r, _)| r.clone()));

                        changed = true;
                        self.graph.nodes.insert(schema_ref.clone(), node);
                        self.graph.nodes.extend(referenced);
                    }
                    Simplify2State::Done => {
                        // Done implies Satisfiable
                        let entry = self.observations.entry(schema_ref.clone()).or_default();
                        if !entry.contains(&Observation::Satisfiable) {
                            entry.push(Observation::Satisfiable);
                            changed = true;
                        }
                    }
                    Simplify2State::Observation { observations } => {
                        let entry = self.observations.entry(schema_ref.clone()).or_default();
                        for obs in observations {
                            if !entry.contains(&obs) {
                                entry.push(obs);
                                changed = true;
                            }
                        }

                        next.push(schema_ref.clone());
                    }
                }
            }
            if !changed {
                break;
            }
        }

        println!("next: {:?}", next);
        todo!()
    }

    fn simplify2(&self, schema_ref: &SchemaRef, schemalet: &Schemalet) -> Simplify2State {
        let metadata = &schemalet.metadata;
        match &schemalet.details {
            SchemaletDetails::Anything => Simplify2State::Done,
            SchemaletDetails::Nothing => Simplify2State::Done,

            SchemaletDetails::OneOf(subs) => self.simplify2_one_of(schema_ref, metadata, subs),
            SchemaletDetails::AnyOf(subs) => self.simplify2_any_of(schema_ref, metadata, subs),
            SchemaletDetails::AllOf(subs) => self.simplify2_all_of(schema_ref, metadata, subs),
            SchemaletDetails::Not(sub) => self.simplify2_not(schema_ref, metadata, sub),
            SchemaletDetails::IfThen(if_sub, then_sub) => {
                self.simplify2_if_then(schema_ref, metadata, if_sub, then_sub)
            }
            SchemaletDetails::IfThenElse(if_sub, then_sub, else_sub) => {
                self.simplify2_if_then_else(schema_ref, metadata, if_sub, then_sub, else_sub)
            }
            SchemaletDetails::RawRef(target) => {
                self.simplify2_raw_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::RawDynamicRef(target) => {
                self.simplify2_raw_dynamic_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::Constant(value) => {
                self.simplify2_constant(schema_ref, metadata, value)
            }
            SchemaletDetails::Value(schemalet_value) => {
                self.simplify2_value(schema_ref, metadata, schemalet_value)
            }
            SchemaletDetails::ExclusiveOneOf(subs) => {
                self.simplify2_exclusive_one_of(schema_ref, metadata, subs)
            }
            SchemaletDetails::ResolvedRef(target) => {
                self.simplify2_resolved_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::ResolvedDynamicRef(target) => {
                self.simplify2_resolved_dynamic_ref(schema_ref, metadata, target)
            }
            SchemaletDetails::YesNo { yes, no } => {
                self.simplify2_yes_no(schema_ref, metadata, yes, no)
            }
            SchemaletDetails::StringOf(sub) => self.simplify2_string_of(schema_ref, metadata, sub),
        }
    }

    fn simplify2_anything(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_nothing(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_one_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_any_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        if subs.is_empty() {
            todo!("nothing");
        }

        let new_subs = subs
            .iter()
            .filter(|sub| !self.get_satisfiable(sub).is_no())
            .cloned()
            .collect::<Vec<_>>();

        // If every subschema is unsatisfiable, so is this node.
        if new_subs.is_empty() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // If we filtered out one or more subschemas as not satisfiable, then
        // we can simplify this node a bit.
        if new_subs.len() < subs.len() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::AnyOf(new_subs), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // If there's only a single subschema, we can simplify to a wrapper.
        if subs.len() == 1 {
            todo!("need a note");
        }

        println!("anyOf stuck");
        Simplify2State::Stuck
    }

    fn simplify2_all_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        // If any subschema is unsatisfiable, then the entire allOf is
        // unsatisfiable.
        if subs.iter().any(|sub| self.get_satisfiable(sub).is_no()) {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // TODO 12/16/2026
        // This should resolve the type through indirection rather than just
        // checking the node itself.
        let new_subs = subs
            .iter()
            .filter(|sub| !matches!(self.graph.get(sub).details, SchemaletDetails::Anything))
            .cloned()
            .collect::<Vec<_>>();

        // If everything was Anything that this node becomes Anything.
        if new_subs.is_empty() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Anything, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        // Filter out any subschemas that are "Anything" since they don't
        // contribute to the allOf.
        if new_subs.len() < subs.len() {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::AllOf(new_subs), metadata.clone()),
                referenced: Vec::new(),
            };
        }

        println!("allOf stuck");
        println!("  subschemas: {:?}", subs);
        println!();
        Simplify2State::Stuck
    }

    fn simplify2_not(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_if_then(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_if_then_else(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        if_sub: &SchemaRef,
        then_sub: &SchemaRef,
        else_sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_raw_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &str,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_raw_dynamic_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &str,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_constant(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        value: &serde_json::Value,
    ) -> Simplify2State {
        println!(
            "simplifying constant: {}",
            serde_json::to_string_pretty(value).unwrap()
        );
        Simplify2State::Done
    }

    fn simplify2_exclusive_one_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        // TODO 6/16/2026
        // We already know that each subschema is independent. The only
        // thing we could conceivably simplify is if there are
        // "Nothing" schemas embedded in there. Or if we're able to
        // winnow it down to a single case.
        //
        // We'll know that there is no possible additional
        // simplification that could be performed on this node once all
        // its children report that they affirmatively cannot Nothing
        // (i.e. unsatisfiable).

        Simplify2State::Stuck
    }

    fn simplify2_resolved_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Simplify2State::Done
    }

    fn simplify2_resolved_dynamic_ref(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        target: &SchemaRef,
    ) -> Simplify2State {
        // TODO 12/11/2026
        // Not fully sure this is the right answer, but doing it for now.
        Simplify2State::Done
    }

    fn simplify2_yes_no(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        yes: &SchemaRef,
        no: &[SchemaRef],
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_string_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        sub: &SchemaRef,
    ) -> Simplify2State {
        todo!()
    }

    fn simplify2_value(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        schemalet_value: &SchemaletValue,
    ) -> Simplify2State {
        match schemalet_value {
            SchemaletValue::Array(array) => self.simplify2_array(schema_ref, metadata, array),
            SchemaletValue::Object(object) => self.simplify2_object(schema_ref, metadata, object),

            // TODO 12/16/2026
            // Need to look for contraditions = Never
            SchemaletValue::Boolean
            | SchemaletValue::String(_)
            | SchemaletValue::Integer(_)
            | SchemaletValue::Number(_)
            | SchemaletValue::Null => Simplify2State::Done,
        }
    }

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
    fn simplify2_array(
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

    /// An object is unsatisfiable only when a required property is. Optional
    /// properties never change the object's form: a property whose schema is
    /// unsatisfiable can never be present, and the property stays as the
    /// record of that. The object is done once every required property is
    /// known to be satisfiable.
    fn simplify2_object(
        &self,
        _schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        object: &SchemaletValueObject,
    ) -> Simplify2State {
        // A required name with no entry in `properties` is governed by
        // `additionalProperties`; with neither, any value is permitted.
        // `patternProperties` is not consulted.
        let required = object
            .required
            .iter()
            .map(|name| {
                match object
                    .properties
                    .get(name)
                    .or(object.additional_properties.as_ref())
                {
                    Some(schema_ref) => self.get_satisfiable(schema_ref),
                    None => Satisfiable::Yes,
                }
            })
            .collect::<Vec<_>>();

        // If any required property is unsatisfiable, the object is
        // unsatisfiable.
        if required.iter().any(Satisfiable::is_no) {
            return Simplify2State::Progress {
                node: Schemalet::new(SchemaletDetails::Nothing, metadata.clone()),
                referenced: Vec::new(),
            };
        }

        if required.iter().all(Satisfiable::is_yes) {
            Simplify2State::Done
        } else {
            Simplify2State::Stuck
        }
    }

    fn get_satisfiable(&self, schema_ref: &SchemaRef) -> Satisfiable {
        if let Schemalet {
            details: SchemaletDetails::Nothing,
            ..
        } = self.graph.get(schema_ref)
        {
            return Satisfiable::No;
        }

        self.observations
            .get(schema_ref)
            .map(|obs| {
                if obs.contains(&Observation::Satisfiable) {
                    Satisfiable::Yes
                } else {
                    Satisfiable::Unknown
                }
            })
            .unwrap_or(Satisfiable::Unknown)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Satisfiable {
    Yes,
    No,
    Unknown,
}

impl Satisfiable {
    fn is_yes(&self) -> bool {
        matches!(self, Satisfiable::Yes)
    }

    fn is_no(&self) -> bool {
        matches!(self, Satisfiable::No)
    }

    fn is_unknown(&self) -> bool {
        matches!(self, Satisfiable::Unknown)
    }
}

#[derive(Debug, Clone)]
enum Simplify2State {
    /// No progress was possible.
    Stuck,
    /// Final form
    Done,
    Progress {
        node: Schemalet,
        referenced: Vec<(SchemaRef, Schemalet)>,
    },
    Observation {
        observations: Vec<Observation>,
    },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Observation {
    Satisfiable,
}
