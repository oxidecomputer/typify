# Normalizer2

Draft, 2026-12-12. This describes the design we're converging on for the
second normalizer. The code in this directory is behind it in
places; this doc should move with the code.

The normalizer takes the schemalet graph that the bundler and schema layer
produce and rewrites it, in place, until every node is in normalized
form. `Schemalet` is the IR. Normalized form is the same type with most
JSON Schema keywords intact (`required` is still an array, bounds are
still bounds) and one structural promise: the only subschema construct
left is the exclusive `oneOf`. References stay. After normalization a
short policy pass decides things like where a description attaches, and
then conversion to types begins.

The mechanism is small: a loop, four outcomes, and a table of facts. The
substance is per variant, each simplify function reasoning locally about
its own node and testable on its own. Read the first section once; the
rest is a catalog.

## The shared pieces

### In-place rewriting

Every node has a `SchemaRef` and a rewrite lands at the same `SchemaRef`,
so references into the node stay valid and nothing is ever retargeted.
New nodes get structural keys (`Merge`, `YesNo`) that name them by
content, so the same construction under two parents is one node.

### The loop

A pass visits nodes and calls the simplify function for each node's
variant. The function reads its node, the graph, and the fact table, and
returns one of four outcomes:

- `Progress { node, referenced }`: the node was rewritten. The loop
  inserts the new node at the same `SchemaRef` and adds the new nodes.
- `Observation(facts)`: the node is unchanged but its simplify function
  learned facts about it. The loop writes them to the table.
- `Stuck`: nothing to do yet; visit again when something changes.
- `Done`: the node's form is final and no future change to any other
  node can alter it. The loop never visits it again.

A node that is `Done` is also satisfiable unless it is `Nothing`. That
holds by construction: every container's done condition requires the
children that could make it unsatisfiable to be satisfiable. The loop
records the fact when it sees `Done`, so most nodes become satisfiable by
becoming done and their simplify functions never say so.

The goal is to visit a node only when something it read has changed,
driven by an index from each node to the nodes that read it. For now a
pass visits every node not yet done, in `BTreeMap` order; the index is an
optimization that must produce the same result.

A simplify function never waits for a child to be `Done`. Most of them
read facts about their children instead of form. Merging reads form,
because an intersection needs the operands, and that is fine: a rewrite
preserves meaning, so whatever form a member has at the moment is a
correct operand. What a function must not do is make its own outcome
depend on a child reaching a particular state, because that is the
deadlock. The root of the JSON Schema meta-schema contains
`dependencies`, whose `additionalProperties` is an `anyOf` whose first
member is `$dynamicRef: "#meta"`, which is the root. The `anyOf` needs to
know the root's type set, which is "object or boolean" on about the third
pass. It never needs the root to be done.

### Facts

Facts live in a side table keyed by `SchemaRef`. A rewrite keeps its key,
so the entry survives it. A simplify function emits facts only about its
own node, and only from facts its children have already emitted, one
level per pass. Two facts so far:

- **Satisfiable.** Recorded only as yes. No is a form, the `Nothing`
  node, and `get_satisfiable` reads it off the node before consulting the
  table. Anything else is unknown.
- **Types.** The set of JSON types a value may have. This is an upper
  bound. A member that later becomes `Nothing` reported `{string}` before
  it did, and the union that included it is now too big. That's fine: a
  disjointness proof using supersets is still a proof, so type sets never
  need retracting, only tightening.

Facts are about meaning, rewrites preserve meaning, so a fact recorded in
pass three is still true after the node is rewritten in pass seven. Facts
move from unknown to known and never back. That is what makes caching
them sound and what makes `Done` stable.

### Narrow, then expand

Some rewrites shrink the graph: trimming an array, propagating `Nothing`,
turning an `anyOf` into an exclusive `oneOf` when its members have
disjoint types. One grows it: the yes/no permutation that makes
overlapping `anyOf` members exclusive. The loop runs these in phases:

1. **Narrow** until a pass changes nothing. Every simplify function.
2. **Expand** once. The expand functions, for `anyOf` and `oneOf`. A
   member whose types are unknown is read as "any type". If anything
   expanded, back to 1.
3. Nothing left. Every node is done, or what remains is an error: a
   variant with no simplify function, a cycle of pure combinators, or a
   node whose satisfiability is still unknown (see Open).

Expansion waits for quiescence even when the types are already known,
because every pass of narrowing can only shrink the groups: a member
becomes `Nothing` and drops out, or its types tighten and it leaves a
group. Permuting early never gets a better answer, only a bigger one.

Termination: narrowing terminates because each rewrite strictly shrinks
something. Expansion grows the graph but consumes one `anyOf` or `oneOf`,
and narrowing never creates those, so the count of expandable nodes only
decreases.

### Testing

Each simplify function gets unit tests on hand-built graphs: these nodes,
these facts, this outcome. Each is a few lines and reads without
reference to any other variant.

Where two forms mean the same schema the normalizer picks one, so equal
schemas produce equal graphs. The chosen forms are stated under
"Normalized form" below. The tests for them build each equivalent input,
normalize both, and assert the graphs are equal, without pinning which
form won, so the choice can change without touching the tests.

The fixtures run the whole pipeline and check three things: the output
matches, the output validates against a meta-schema that defines
normalized form, and normalizing the output again is the identity.

## Normalized form

A normalized node is one of `Anything`, `Nothing`, `Constant`, `Value`
(one JSON type with its keywords), `ExclusiveOneOf`, a reference
(`ResolvedRef`, `ResolvedDynamicRef`), or a wrapper (see below).
Everything else in `SchemaletDetails` is a construct the normalizer
eliminates.

Enums are exclusive `oneOf`s of constants, as the schema layer produces
them. Nothing folds them into a value set.

References are kept. A reference carries metadata and records that the
source schema had an indirection there, which the policy pass uses to
decide whether a description belongs to the field or to the type.

A **wrapper** is an indirection the normalizer introduces: an `anyOf` or
`oneOf` reduced to one member, say, where the reduced node had a title or
description that has to go somewhere. It means "same as the target, with
this metadata". It is a new `SchemaletDetails` variant, distinct from
`ResolvedRef` so the policy pass can tell an author's indirection from
ours. The old canonical form called these `Reference` and `Note`.

### Constants fold (deferred 2026-12-16)

A node with one instance is a `Constant`. That is the motivation, not
the invariant: a string pinned by a pattern has one instance and no rule
sees it. The promise is the list. These fold:

- an exclusive `oneOf` of one constant;
- `Value::Null`;
- an array with `minItems` equal to `maxItems` and a constant in every
  position;
- an object with every property required, every property a constant,
  and no additional properties allowed;
- an integer or number whose inclusive `minimum` equals its `maximum`;
- a string with `minLength` and `maxLength` both zero.

So `{type: array, minItems: 1, maxItems: 1, items: {const: 42}}` is
`const: [42]`. The 0..=1 version is not: it has two instances, and
producing a `oneOf` of them means enumerating, which is not a rule and
does not stay linear. Folding stops at one constant.

Folding is its own pass, run once every node has its final form, not a
simplify function: it reads child form, and simplify functions never
wait for a child.
It walks bottom up. A node on a cycle is never a constant, since a
constant has finite depth, so members of a non-trivial strongly
connected component are skipped. The pass runs inside
`to_normalized_graph`; normalized means folded.

A sameness test to write with it: an `anyOf` of a fixed array of
constants and a constant goes through type grouping as two arrays and
folds afterwards. It must produce the same exclusive `oneOf` of
constants as the enum spelled directly.

### Synthetic nodes collapse (planned 2026-12-19)

A synthetic ref (`Merge`, `YesNo`, a `Child` of either, a `Partial` type split)
appears in the final graph only when its node is a form of its own: a merged
object, a subtracted value, a permuted branch that did not reduce. One that
ends as a wrapper, a one-member exclusive `oneOf`, or `Nothing` is scaffolding.
A node under an input `Id` stays regardless of its form: consumers might
reasonably expect to reference it.

We remove these redundant nodes in a cleanup pass. Whereas the main pass (XXX
name the pass?) modifies the node under examination, this pass modifies the
referring node (i.e. parent nodes), the reference to the synthetic wrapper with
the Id it references.

Equivalent forms and the choice made for each. These are the decisions
the sameness tests protect:

- `items` absent versus `items` of `Anything`: undecided.
- `prefixItems` absent versus empty: undecided.
- a one-element prefix with `maxItems: 1` versus `items` with
  `maxItems: 1`: undecided.
- a prefix array whose length range starts below the prefix length
  stays one node with its range. typespace models it directly (a tuple
  struct with optional trailing positions, 2026-12-16), so the
  normalizer does not split it into a `oneOf` of fixed-length arrays,
  and sameness with that hand-spelled `oneOf` is not promised.
- exclusive versus inclusive bounds on integers: undecided.

## The variants

For each variant: what its simplify function reads, the condition for
each outcome, what facts it emits, its expand function if it has one, and
what the tests build. Variants that survive into normalized form come
first.

### `Anything`, `Nothing`, `Constant`, `Value::Boolean`, `Value::Null`

Read nothing. `Done` on first visit. Emit their type set: everything,
nothing, the constant's type, boolean, null. `Nothing` is unsatisfiable
by form. Tests: one each.

### `Value::String`, `Value::Integer`, `Value::Number`

Read their own keywords. A contradiction (`minLength` above `maxLength`,
a lower bound above an upper bound) is `Progress` to `Nothing`. Otherwise
`Done`. Emit their type. Whether a pattern can match anything is not
decided. Tests: a consistent node, each contradiction.

### `Value::Array`

Reads the satisfiability of each prefix item and of `items`. `maxItems`,
the index of the first unsatisfiable prefix item, and the prefix length
when `items` is unsatisfiable each cap the array's length; take the
smallest.

- cap below `minItems`: `Progress` to `Nothing`.
- cap zero: `Progress` to the constant `[]`.
- cap makes anything unreachable (a prefix item past it, `items` when the
  prefix fills it): `Progress` to the trimmed array.
- every reachable child satisfiable: `Done`.
- the first `minItems` positions satisfiable and the node not yet known
  satisfiable: `Observation(satisfiable)`.
- otherwise `Stuck`.

Emits type array. `{prefixItems: [A, B], items: false}` is the everyday
case, a closed tuple. Tests: each bullet, plus the equivalent-form pairs.

### `Value::Object`

Reads the satisfiability of each required property's schema. A required
name with no `properties` entry is governed by `additionalProperties`;
with neither, any value is permitted. `patternProperties` is not
consulted.

- any required property unsatisfiable: `Progress` to `Nothing`.
- any required property unknown: `Stuck`.
- otherwise `Done`.

Optional properties never enter into it. An optional property whose
schema is `Nothing` can never be present, and the property stays as the
record of that; the object's form doesn't change. Array positions are
coupled (nothing at position three without something at two) and object
properties aren't, which is why the two differ. Emits type object.
Tests: each bullet, a required name with no property entry, an optional
`Nothing` property.

### `ExclusiveOneOf`

Members are already mutually exclusive. Reads each member's
satisfiability.

- any member unsatisfiable: `Progress` with that member removed.
- no members: `Progress` to `Nothing`.
- one member: `Progress` to a wrapper around it.
- every member satisfiable: `Done`.
- otherwise `Stuck`.

Emits the union of the members' type sets once all are known. Tests: each
bullet.

### `ResolvedRef`, `ResolvedDynamicRef`, wrapper

Read the target's satisfiability. The dynamic variant is identical:
`add_nodes` resolved the dynamic scope when it built the node.

- target unsatisfiable: `Progress` to `Nothing`.
- target satisfiable: `Done`.
- otherwise `Stuck`.

Emit the target's type set. Chains are not collapsed; the policy pass
reads them. Tests: each bullet, a chain.

### `AnyOf`

Eliminated. Reads each member's satisfiability and type set.

Simplify:

- any member unsatisfiable: `Progress` with that member removed.
- no members: `Progress` to `Nothing`.
- one member: `Progress` to a wrapper around it.
- all type sets known and pairwise disjoint: `Progress` to
  `ExclusiveOneOf` of the members.
- otherwise `Stuck`.

Expand: group the members by overlapping type sets, as connected
components, reading an unknown type set as every type. Each singleton
group is one member of the result. Each group of two or more is permuted:
for every non-empty subset of the group, a `YesNo` node whose `yes` is
the subset (a `Merge` node when it has more than one member) and whose
`no` is the rest of the group. `Progress` to an `ExclusiveOneOf` of all
of them. The full permutation is the case where every member overlaps
every other, not a separate path.

Emits the union of the members' type sets once all are known. Tests: each
simplify bullet; expansion of two objects and a string (three `YesNo`
nodes plus the string, not seven); expansion with an unknown member.

### `OneOf`

Eliminated. Same as `AnyOf` with one difference in the expansion: `oneOf`
means exactly one member matches, so the permutation has no subsets of
size two or more. Each member of a group becomes a `YesNo` whose `yes` is
that member alone and whose `no` is the rest of the group. The disjoint
case, where every group is a singleton, is the same rewrite as `anyOf`
and is the common one. Tests: as `anyOf`.

### `AllOf`

Eliminated. Reads each member's form, through references.

- any member `Nothing`: `Progress` to `Nothing`.
- every member a `Value`, `Constant`, `Anything`, or `ExclusiveOneOf` of
  those: `Progress` to the intersection. Two `Value`s of one type merge
  keyword by keyword; of different types, `Nothing`. A member that is an
  `ExclusiveOneOf` distributes: `A and (B xor C)` is `(A and B) xor
  (A and C)`, each a new `Merge` node.
- otherwise `Stuck`.

Never `Done`: it rewrites or waits. Emits the intersection of the
members' type sets once all are known, which it can do long before it can
merge. Tests: two compatible objects, two strings with different
patterns, an object and a string, distribution over an xor, a member
still an `AnyOf`.

### `YesNo`

Eliminated. The expansion creates these: `yes and not no_1 and not
no_2 ...`. Reads the `yes` form and each `no` member's form and type set.

- a `no` member whose type set is disjoint from `yes`'s: `Progress` with
  it dropped. This is where the type-set fact pays for itself a second
  time.
- `no` empty: `Progress` to a wrapper around `yes`.
- `yes` and the remaining `no` members all `Value`s of one type:
  `Progress` to the subtraction. Subtracting an object from an object
  produces the object with a property that the `no` requires made
  forbidden, or with its `required` extended; subtracting a constant
  from an enum removes it. The cases are the old `merge_yes_no`, carried
  over one at a time with a test each.
- otherwise `Stuck`.

Emits `yes`'s type set. Tests: one per subtraction case, a disjoint `no`.

### `StringOf`

Eliminated. The schema layer produces it for `propertyNames`: a string
whose values satisfy the target schema. Reads the target's form.

- target `Nothing`: `Progress` to `Nothing`.
- target `Anything`: `Progress` to an unconstrained `Value::String`.
- target a `Value::String`: `Progress` to it.
- target an `ExclusiveOneOf` of string constants: `Progress` to it.
- target anything else of type string, through references: `Stuck` until
  it is one of the above.
- target's type set excludes string: `Progress` to `Nothing`.

Emits type string. Tests: each bullet.

### `RawRef`, `RawDynamicRef`

Never reach the normalizer. `add_nodes` resolves both when it builds the
graph. The simplify functions are `unreachable!()` with that reason.

### `Not`, `IfThen`, `IfThenElse`

No simplify function. The schema layer destructures `not`, `if`, `then`,
and `else` to `_` (`src/schema/generic.rs:562`), so a schema using them
is accepted and the constraint is silently lost. Nothing constructs these
variants. Deferred until the corpus shows them; the design has to stay
sound around the stub, which means the eventual choice is a simplify
function or a rejection, not a quiet drop. Tracked in TASKS.md.

## Open

- **The wrapper variant.** Name and whether it is one variant or a flag
  on `ResolvedRef`. Needed by `ExclusiveOneOf`, `AnyOf`, `OneOf`, and
  `YesNo` the moment any of them reduces to one member.
- **Equivalent forms.** The four undecided pairs under "Normalized form".
  Decide, state the choice there, write the sameness tests.
- **Satisfiability still unknown after every rewrite has run.**
  `A: {required: [a], properties: {a: A}}` has no finite witness and no
  simplify function can prove it. Two choices: resolve every remaining
  unknown to `Nothing` (sound only after expansion is exhausted, so it
  adds an ordering constraint), or report an error naming the node. The
  error is simpler and the schema is almost certainly a mistake.
- **Constant folding.** Deferred by ahl 2026-12-16. Listed under
  "Constants fold"; nothing in the code yet.
- **Easy, then hard.** Idea from 2026-12-16, not adopted yet. The
  phases are not "narrow" and "expand" but effort levels. The reason
  expansion waits for quiescence is that its output size depends on
  how far the cheap rules have already shrunk its inputs, and that
  holds for anything expensive or growing: the `anyOf`/`oneOf`
  permutation, `allOf` distribution over an exclusive `oneOf`, and
  whatever negation becomes. One function per variant with an effort
  argument instead of separate expand functions, and an outcome
  distinct from `Stuck` meaning "I could proceed at a higher effort",
  so the loop knows whether a hard pass is worth running, and when
  nothing is left to try it can tell a waiting node from a deferring
  one.
- **Bounds instead of type sets.** Idea from 2026-12-16, not adopted
  yet; pause until a simplify function needs it. `bound(node, depth)`
  returns a conservative over-approximation of a node as a `Schemalet`,
  computed on demand from current form and never stored. Depth is the
  cycle guard and the effort knob: depth 0 is `Anything`; each step
  through a reference or into a child spends one. Rules: `Anything`,
  `Nothing`, `Constant` are themselves; a `Value` is itself with each
  child replaced by its bound at depth minus one; `anyOf`, `oneOf`,
  and the exclusive form are the union; `allOf` the conjunction;
  `YesNo` its `yes`; `Not` is `Anything`; references and the wrapper
  are the target's bound at depth minus one. Because rewrites preserve
  meaning, a bound from any pass stays valid later. It replaces the
  Types fact (`Satisfiable` stays a fact: it needs a witness, not a
  bound) and lets a disjointness function on two bounds see
  discriminators: objects requiring the same name with different
  constants, a name required here and forbidden there, differing
  constant prefixes. Unsure means not disjoint, and the hard phase
  permutes. Example: in the 2019-09 meta-schema, `dependencies` is an
  `anyOf` of `$recursiveRef: "#"` and `stringArray`; the root is an
  `allOf` with `type: [object, boolean]` on one member, so depth 1 is
  `Anything` and depth 2 is "object or boolean", disjoint from
  `{array}` with no permutation.
- **Negation.** Decided 2026-12-19: `Not(leaf)` is a normalized form.
  Negation pushes through structure, where it is free and
  meaning-preserving: De Morgan over `anyOf`, `allOf`, `oneOf` (none,
  or two at once), the exclusive form (`allOf` of negations),
  `if`/`then`/`else`, double negation, and a reference via a memo from
  target to its negation node. It pushes into a value only where the
  result has a finite positive form: a bare type becomes the xor of the
  other types (except `integer`, whose complement includes non-integral
  numbers), bounds flip, a required name becomes the name forbidden,
  `properties` and `prefixItems` move the negation to the child. What
  remains, `pattern`, `format`, `multipleOf`, constants, `items`,
  `additionalProperties`, `not integer`, stays as `Not(X)` with `X` a
  normalized leaf, and the converter renders it as a newtype whose
  deserializer rejects what `X` accepts. A `YesNo` that subtraction
  cannot reduce rewrites to `yes` with `Not(no)` pushed to where it
  applies, as `subtract_objects` does for a `no` that constrains a
  property: the branch that keeps the name gets `allOf` of the `yes`
  schema and `Not` of the `no` schema, or the type complement when
  that is finite. Not yet built: the `Not` simplify function and the
  reference memo; `not` is still dropped at the schema layer.
- **Exclusive allOf.** Future direction from ahl, 2026-12-19: an
  `allOf` whose members are known to be independent (no shared
  property names, no overlapping positions), so merging is a plain
  union with no new `AllOf` nodes. The converter could render it as a
  struct that flattens its member structs. Nothing in the loop needs
  it yet.
- **Dynamic reference targets.** The `RawDynamicRef` branch of
  `add_nodes` does not queue its target document the way the `RawRef`
  branch does. The end-of-`add_nodes` assertion catches the dangling case
  with a panic. Fix is a `wip.push`; wants a test. Tracked in TASKS.md.
- **The converter.** `Typify::typify` hands the converter a
  `NormalizedSchemaGraph` from the old normalizer. Normalizer2's output is
  the schemalet graph. The converter's input type changes to `Schemalet`
  and the `Normalized*` types in `normalizer.rs` go away.
- **The dependency index.** Replace visit-everything with visit-on-change.

## Terms to search for

Most of this has a name in the compiler or solver literature, and the
names find the standard arguments.

- **Fixpoint iteration**, **worklist algorithm**, **chaotic iteration**:
  the loop. Kildall (1973) is the origin; any dataflow analysis chapter
  covers it. The dependency index is the worklist refinement. In Datalog
  the same idea is **semi-naive evaluation**.
- **Monotone framework**, **lattice**: why facts can be cached. They move
  one direction in a partial order, so iteration converges.
- **Abstract interpretation** (Cousot and Cousot): the type set is an
  abstract domain, and an upper bound is an **over-approximation**.
  Soundness means never claiming less than the truth, which is why a
  too-large type set is harmless and a too-small one would not be.
- **Optimistic analysis**, **sparse conditional constant propagation**
  (Wegman and Zadeck, 1991): start everything unknown, lower on evidence,
  and at convergence treat what is still unknown as unreachable. That is
  the resolve-to-`Nothing` option for unknown satisfiability. In logic
  programming the same move is **negation as failure** under a
  **closed-world assumption**, and running positive rules to a fixpoint
  before applying it is **stratified negation**.
- **Unit propagation** then **case splitting**: DPLL and CDCL SAT
  solvers, and constraint programming's **propagate then label**. Narrow
  to a fixpoint, branch once, narrow again. The permutation is the
  branch.
- **Shannon expansion**, **disjunctive normal form**: the yes/no
  permutation is a DNF over "member matches" literals, with disjoint type
  sets as known-false conjunctions.
- **Term rewriting**: **normal form**, **confluence** (Church-Rosser),
  **termination** by a well-founded measure, **canonical form**.
  Idempotence of normalization is the practical test for confluence.
- **Pass pipelines** that alternate size-increasing transforms (inlining,
  unrolling) with cleanup to a fixpoint: the engineering precedent for
  narrow-then-expand.
- **Equality saturation**, **e-graphs**: the other way to avoid order
  dependence, by keeping every equivalent form and extracting at the
  end. Not what we're doing; the comparison sharpens why we commit to one
  form per rewrite.
