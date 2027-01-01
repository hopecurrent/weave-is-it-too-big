# The gate's design: why it is what it is

**Status.** Current. Written 2027-01-01, from the design conversation of the same day. This is the
gate's own reasoning. What is not the gate's says so at the end, and points where it goes.

## The question

One question, asked of every change request that comes to this weave: can it be one change?

Every request goes through the gate. The gate has three answers, and one of them is a failure.

## Why not a count

The first design counted things, and it was wrong, for two reasons the owner gave.

A declared size means nothing, because an agent can write XS on any request. A rule that reads a
declaration is a rule the requester writes, and a request that tells on itself can also leave
something out.

A count of files means nothing either, because it depends on the kind of change. Thirty files can
be the smallest change a tree allows, and three files can be too big when the tree stays broken
until a fourth change lands.

So no mechanical check reaches this. The rules are readings, and each is held to rules the
codebase and the org state in writing.

## The two rules, and both are one-sided

A yes means too big. A no means nothing at all: the request may still be too big for a reason no
rule here names. Neither rule ever says "small enough".

**Rule 1, one purpose.** A request that asks for more than one purpose is too big. One purpose is
one of five, and the list is closed: code moved with nothing a test can see changed; one new
behaviour with its tests; one fix with its test; a dependency added or moved; a document. Work
with more than one purpose is more than one lane.

This rule reads the request alone. No code, no repository. That is what makes it the cheap rule,
and why it goes first: a request refused here never touches the codebase at all.

**Rule 2, the code holds it.** A request that cannot be made without breaking a rule the codebase
states about its own shape is a reshape needed. It reads the places the request names, and the
repo's rules of shape: each part's pattern, who may reach whom, what a part may not do.

Rule 2 reads the code. There is no way around that, because "can this be one change" is a fact
about a particular tree. It runs only on the requests that pass rule 1, so the code slice is paid
for rarely.

## The three outcomes

| outcome | rests | what it means | the remedy |
|---|---|---|---|
| `fit` | `finished` | one purpose, and the code holds it | go on to the weave that does the work |
| `too-big` | `returned` | more than one purpose | the sender splits it into lanes |
| `reshape-needed` | `failed` | one purpose, and the code cannot hold it | an ADR, then the reshape, then the request |

`fit` and `too-big` are both the gate doing its job. `too-big` is a refusal, and a refusal says
"say it differently", which the sender can do.

`reshape-needed` is a failure, and it is the owner's word that it be one. The sender cannot fix it
by saying more, because the codebase is in the way. The shape changes through an ADR, then the
reshape, then the request: three small changes, each one purpose, instead of one change that
quietly breaks the design.

## The failure mode is the instrument

`reshape-needed` is what makes a codebase improve. It is paid at the moment it blocks a feature,
which is exactly when it is worth paying, and debt that blocks nothing is never paid.

Every one of them names a reshape, so the list of them is the tech-debt ledger, and the gate
produces it rather than a person. The count per area says where the architecture is taxing the
work, which is the measurement a debt-against-features decision needs.

## What a reshape is

A reshape is not a purpose. It is a relationship between two changes. But a reshape done for its
own sake is one of the five purposes, because it is code moved with nothing a test can see
changed.

Its signature is free to check: a reshape changes no test, so the suite stays green. That is why a
reshape is cheap to verify and worth doing early, and why it lowers the cost of every change after
it rather than raising it.

## Granularity

The right grain for a change is not known, and it does not need to be chosen. It falls out. The
smallest self-contained change is the one that holds the codebase's rules and leaves the tree
good. So the rules define the grain, and the gate finds it by asking whether a request holds them.

## What the rules are held to

`guidelines/too-big.tsv`, one rule a line, each with the spec rule it comes from above it. Both
always apply: with two rules there is nothing to choose between, so they are not picked by the
request's words.

The rules are the owner's sentences, and they change at the owner's word. A rule that goes stale is
retired by citing the change that made it stale, which is why each keeps its citation.

## The rule lifecycle, which is not built yet

Every rule should carry its own count: how often it fires, and how many reshapes followed. A rule
that never fires is dead weight and is retired. A rule that fires constantly means one of two
things, and the ADR decides which: the codebase needs reshaping, or the rule is wrong.

## What is not the gate's, and where it goes

**The adapter.** stol ships the language word and the seam; the adapter is its own repo, because it
changes when the service changes. It owns the operations, the org and namespace and agent, the
token's scope, and the fixture and contract suite it proves itself with. [`adapter-line.md`](adapter-line.md)
beside this file is the full summary. Its home is a decision in `hopecurrent/stol`, which is not
written yet.

**The context layer.** The blurb store, the batching and the cache ordering are how a request's
context is assembled before any gate or model sees it. That is the harness's, not this weave's. The
design, as decided on 2027-01-01: the context is an ordered list of immutable blurb ids; the order
is what a batch shares, not stability in the abstract, because the cache lives minutes; the
outgoing requests are sorted by their longest common prefix of ids; and the order is measured from
the traffic and then frozen, because the model is order-sensitive.

**The measures.** Blurbs, turns and escapes. Blurbs is how much context a change needed, which is
"easy to reason about". Turns is how many steps it took, which is "easy to edit". Escapes is
changes that passed and later broke, which is the guard, because a fall in cost with a rise in
escapes means the context got worse, not the codebase better. These measure a codebase, not a gate,
so they belong to the harness or the org.

## What is not decided here

- The adapter line, and where each piece of it lives.
- Whether the five purposes gain a sixth for test-only work. Test data is not one of the five
  today, so a fixture rides with the change that uses it.
- The rule lifecycle's counts, and what a rule's retirement looks like.
