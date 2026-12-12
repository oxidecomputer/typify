# Normalizer2

Draft, 2026-12-11. This describes the design we're converging on for the
second normalizer; the code in `src/normalizer2.rs` is behind it in
places and this doc should move with the code.

The normalizer takes the schemalet graph that the bundler and schema layer
produce and rewrites it, in place, until every node is in normalized form.
Normalized form is the same `Schemalet` type with most JSON Schema
keywords intact (`required` is still an array, bounds are still bounds)
and one structural promise: the only subschema construct left is the
exclusive `oneOf`. References stay. After normalization a short policy
pass decides things like where a description attaches, and then
conversion to types begins.

## The form

A normalized node is one of `Anything`, `Nothing`, `Constant`, `Value`
(one JSON type and its keywords), `ExclusiveOneOf`, or a reference
(`ResolvedRef`, `ResolvedDynamicRef`). Everything else in
`SchemaletDetails` is a construct the normalizer must eliminate: `OneOf`,
`AnyOf`, `AllOf`, `Not`, the conditionals, raw references, `YesNo`, and
`StringOf`.

Enums are exclusive `oneOf`s of constants, as the schema layer already
produces them. Nothing folds them into a value set.

Where two forms mean the same thing the normalizer picks one, so that
equal schemas produce equal graphs and normalizing twice changes nothing.
The choices we know about so far, all on arrays: `items` absent versus
`items` of `Anything`; `prefixItems` absent versus empty; a one-element
prefix with `maxItems: 1` versus `items` with `maxItems: 1`. These want
one decision, not three.

References are not collapsed. A reference carries metadata and records
that the source schema had an indirection there, which the policy pass
uses to decide whether a description belongs to the field or to the type.
A reference the normalizer introduces itself (a one-member `anyOf`
reduced to its member, say) is a different thing from one the author
wrote, and the form needs a way to say which is which. The old canonical
form called these `Reference` and `Note`.

## The loop

Every pass visits every node not yet done, in `BTreeMap` order, and calls
the rule for its variant. A rule reads the node, the graph, and the
observation table, and returns one of four things:

- `Progress { node, referenced }`: the node was rewritten. The loop
  inserts the new node at the same `SchemaRef` and adds any new nodes.
- `Observation(facts)`: the node is unchanged but its rule learned facts
  about it. The loop writes them to the table.
- `Stuck`: nothing to do yet; run again when something changes.
- `Done`: the node's form is final and no future change to any other node
  can alter it. The loop never visits it again.

A rewrite lands at the same key, so references into the node stay valid
and nothing is ever retargeted. New nodes get structural keys (`Merge`,
`YesNo`) that name them by content, so the same construction under two
parents is one node.

The rule that makes this work: **rules depend on facts about their
children, never on their children's form or state.** An array doesn't
wait for its items schema to be done; it waits to know whether the items
schema is satisfiable. That is what lets a recursive schema settle. The
root of the JSON Schema meta-schema contains `dependencies`, whose
`additionalProperties` is an `anyOf` whose first member is `$dynamicRef:
"#meta"`, which is the root. If the `anyOf` waited for the root to be
done, nothing would ever finish. It waits instead to know the root's type
set, which is "object or boolean" on about the third pass.

Done is consequently a strong statement. It means every fact the node
reads has been settled, not that the children are finished. A node that
is done is also satisfiable unless it is `Nothing`, by construction:
every container's done condition requires the children that could make
it unsatisfiable to be satisfiable. The loop records that fact when it
sees `Done`, so most nodes become satisfiable by becoming done and the
rules never say so explicitly.

## Observations

Observations are the facts. They live in a side table keyed by
`SchemaRef`, because a rewrite keeps its key and the entry survives it
with no bookkeeping. Two so far:

- **Satisfiable.** Recorded only as yes. No is a form, the `Nothing`
  node, and `get_satisfiable` reads it off the node before consulting the
  table. Anything else is unknown.
- **Types.** The set of JSON types a value may have. This is an upper
  bound: a member that later becomes `Nothing` reported `{string}` before
  it did, and the union that included it is now too big. That's fine. A
  disjointness proof using supersets is still a proof, so type sets never
  need retracting, only tightening.

Facts are about meaning, and rewrites preserve meaning, so a fact
recorded in pass three is still true after the node is rewritten in pass
seven. Facts move from unknown to known and never back. That
monotonicity is what makes caching them sound and what makes `Done`
stable.

A rule emits facts only about its own node, and only from facts its
children have already emitted, one level per pass. `Value` and
`Constant` know their type from their own content. A reference copies
its target. A union takes the union of its members; an intersection
takes the intersection. An `AllOf` that can't merge for ten more passes
reports its types the moment its members do, which is the point.

## Narrow, then expand

Some rewrites shrink the graph: trimming an array, propagating `Nothing`,
turning an `anyOf` into an exclusive `oneOf` when its members have
disjoint types. Some grow it: the yes/no permutation that makes
overlapping `anyOf` members exclusive. The loop runs these in phases:

1. **Narrow** until a pass changes nothing. Trims, propagation,
   observations, and rewrites that add no nodes.
2. **Expand** once. `anyOf` and `oneOf` permute within their overlap
   groups. A member whose types are unknown is read as "any type".
   If anything expanded, back to 1.
3. **Resolve** satisfiability: anything still unknown is unsatisfiable
   and becomes `Nothing`. If anything resolved, back to 1.
4. Nothing left. Every node is done, or what remains is an error: a
   construct with no rule, or a cycle of pure combinators.

Expansion comes before resolution because unknown-to-unsatisfiable is
only sound at the true fixpoint, and a node can be unknown because it's
waiting on an expansion.

Expansion waits for quiescence even when the types are already known,
because every pass of narrowing can only shrink the groups: a member
becomes `Nothing` and drops out, or its types tighten and it leaves a
group. Permuting early never gets a better answer, only a bigger one.

Termination: narrowing terminates because each rewrite strictly shrinks
something. Expansion grows the graph but consumes one `anyOf`, `oneOf`,
or `not`, and narrowing never creates those, so the count of expandable
nodes only decreases.

## The rules so far

**Array.** `maxItems`, the index of the first unsatisfiable prefix item,
and the prefix length when `items` is unsatisfiable each cap the array's
length. Take the smallest. Below `minItems` the array is `Nothing`; zero
is the constant `[]`; otherwise drop whatever the cap makes unreachable.
Satisfiable when the first `minItems` positions are; done when every
reachable child is. `{prefixItems: [A, B], items: false}` is the everyday
case.

**Object.** `Nothing` when a required property is unsatisfiable, stuck
while one is unknown, done otherwise. Optional properties never enter
into it. An optional property whose schema is `Nothing` can never be
present, and the property stays as the record of that; the object's form
doesn't change. Array positions are coupled (nothing at position three
without something at two) and object properties aren't, which is why the
two rules differ.

**References.** Done when the target is satisfiable, `Nothing` when it
isn't, stuck otherwise. The dynamic variant is identical: `add_nodes`
already resolved the dynamic scope when it built the node.

**`anyOf`.** Drop unsatisfiable members. Group the rest by overlapping
type sets, as connected components. Singletons go straight into the
exclusive `oneOf`; a group of two or more is permuted among its own
members, and that happens in the expansion phase. The full permutation
is the case where every member overlaps every other, not a separate
path.

**Exclusive `oneOf`.** Drop `Nothing` members. One member left is a
wrapper around it; none is `Nothing`. Done when every member is
satisfiable.

**`AllOf` and `YesNo`.** These compute intersections and subtractions,
and you can't subtract what you can't see. They wait for their members
to be `Value`, `Constant`, or exclusive `oneOf`s of those. This is the
one place a rule depends on a child's form, and it is intrinsic to the
operation.

## Testing

Each rule gets hand-built graphs: these nodes, these facts, this result.
The fixtures run the whole pipeline and check three things: the output
matches, the output validates against a meta-schema that defines
normalized form, and normalizing the output again is the identity. The
IR prototype built all three once; they come back.

## Open

- The wrapper variant for an introduced indirection.
- The three array representation choices, decided together.
- `not` and `if`/`then`/`else`: rules, errors, or silent drops. The
  schema layer drops them silently.
- `add_nodes` doesn't queue a dynamic reference's target document the
  way it does a static one's. Fine for `#meta`, dangling otherwise.
- The converter reads `NormalizedSchemaGraph`. Once the rules exist it
  reads the schemalet graph and the `Normalized*` types go away.
- The incoming-edges worklist. The visit-everything pass is the
  reference behavior; the index is an optimization that must agree with
  it.

## Terms to search for

Most of this has a name in the compiler or solver literature, and the
names are useful for finding the standard arguments.

- **Fixpoint iteration**, **chaotic iteration**, **worklist algorithm**:
  the loop. Kildall's 1973 paper is the origin; any dataflow analysis
  chapter covers it. The incoming-edges TODO is the worklist refinement,
  where only nodes whose inputs changed are revisited. In Datalog the
  same idea is **semi-naive evaluation**.
- **Monotone framework**, **lattice**: why observations can be cached.
  Facts only move one direction in a partial order, so iteration
  converges.
- **Abstract interpretation** (Cousot and Cousot): the type set is an
  abstract domain, and "upper bound" is **over-approximation**. Soundness
  means the abstraction never claims less than the truth, which is why a
  too-large type set is harmless and a too-small one would not be.
- **Optimistic analysis**, **sparse conditional constant propagation**
  (Wegman and Zadeck, 1991): start every value as unknown, lower on
  evidence, and at convergence treat whatever is still unknown as
  unreachable. That is the unknown-to-unsatisfiable resolution. In logic
  programming the same move is **negation as failure** under a
  **closed-world assumption**, and running positive rules to a fixpoint
  before applying it is **stratified negation**.
- **Unit propagation** then **case splitting**: DPLL and CDCL SAT solvers,
  and constraint programming's **propagate then label**. Narrow to a
  fixpoint, branch once, narrow again. The `anyOf` permutation is the
  branch.
- **Shannon expansion**, **disjunctive normal form**: the yes/no
  permutation is a DNF over "member matches" literals, with disjoint
  type sets acting as known-false conjunctions.
- **Term rewriting**: **normal form**, **confluence** (Church-Rosser),
  **termination** by a well-founded measure, **canonical form**.
  Idempotence of normalization is the practical test for confluence.
  Knuth-Bendix completion is the classical "normalize before adding
  rules" procedure.
- **Pass pipelines** that alternate size-increasing transforms (inlining,
  unrolling) with cleanup to a fixpoint: the engineering precedent for
  narrow-then-expand.
- **Equality saturation** and **e-graphs**: the other way to avoid order
  dependence, by keeping every equivalent form and extracting at the
  end. Not what we're doing, but the comparison sharpens why we commit
  to one form per rewrite.
