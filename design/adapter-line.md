# The adapter line: what ships with stol, and what is its own repo

**Status.** Proposed, 2027-01-01. It waits on the owner's word, and its home is a decision in
`hopecurrent/stol`. Until that decision exists, this note is the summary, and this repo is where
the summary lives because this weave is the first thing the line affects.

## The three things that are being confused into one

**The language word.** A built-in call that reaches an address by a name the threading binds. That
is stol's, because the meaning of the language is stol's. Decision 0056 already promises it, since
one of the three built-in forms of a call is an HTTP request, and decision 0058 built the first of
them: `ask`, where the threading names a model by `url`, `model`, `key` and `limit`.

**The binding.** The address, the token, the name. That is the threading's, and it is where a
secret lives, never a file, per decision 0031.

**The adapter.** The operations, what each answer means, the org and namespace and agent on every
call, the token's scope, and the fixture and contract suite it proves itself with. That is the
service's business, not the language's, and it changes when the service changes.

So stol ships the first two and the seam for the third. The adapter is its own repo.

## Why loom is not the ClickHouse events adapter

stol's tree already holds an adapter, `adapters/clickhouse`, and the two are not alike. That one is
a sink: a table, two users, a URL, and a contract test, and it changes when stol's events change.
The loom adapter is an API surface, a memory model and a code index, and it changes when loom
changes, on loom's schedule. Putting it in stol's tree makes every loom API change a change to
stol's history, which is the fault ADR 0037 named when the design loop was living in thread-flow's
tree. And the owner's own words in 0056, point 7, lean this way already: adapters are maintained
for each platform, which means their own life.

## What the line buys

- stol stays a language, and its rules and its coverage floor stay about the language.
- The adapter versions on its own, and a change to loom's API is one commit in one repo.
- A second code index gets its own adapter repo the same way, so the choice of index is the user's
  rather than stol's.
- A weave's leaves still reach it through one door.

## The shape it takes

The adapter ships one command, `loom <op>`, with the address and the token from the environment.
Then the adapter is the door, and a weave needs no `lib/loom` of its own: a leaf calls `loom` the
way it calls any other command, and the threading names it the way it names a model.

## What it changes in this repo

- `lib/loom`, lane 3, folds into the adapter and goes away.
- The fixture, `test/fixture/tiny`, and the stand-in index, `test/stand-in-index`, move out of this
  repo into the adapter's.
- The contract suite, lane 2, is written in the adapter's repo and not here, because the adapter
  owns the contract it proves.

So the lanes become: 1 done; 6 and 7 next, and the adapter holds the client, the fixture, the
stand-in, the contract suite and its own docs; then 4 and 5, the two rules made real; then 9, the
gate judging on its own. Lane 8 is a model address and key in a leaf's environment, and it is the
owner's.

## Where the decision goes

A decision in `hopecurrent/stol`, in the form 0056 and 0058 take: the decision in the owner's words,
what was read without asking, what stands, what was considered and not taken, and the consequences.
Until it exists, this note is the summary.

## What is not decided here

- The adapter's name, and whether it is `loom` or something that does not collide with stol's old
  name for itself.
- What the adapter does with a token it cannot read, and whether a weave may run with no index at
  all.
- Whether the adapter is a script, an image, or both, since decision 0056 has stol publish images.
