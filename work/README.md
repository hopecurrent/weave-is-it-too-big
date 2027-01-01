# The work: what we are doing, and why

## The goal

A codebase that gets easier to work on, with agents doing the coding. The weave is what keeps it
that way: every change request is judged before any code is written, and the two rules are what
the judgment rests on. A request that asks for more than one thing goes back to be split. A
request that cannot be made without breaking a rule the codebase states about its own shape is a
reshape needed, which is a failure and not a refusal, because the sender cannot fix it by saying
more.

## The moment

We are building the test scaffolding a coding weave needs. The first rule reads the request alone,
so it is cheap and needs nothing. The second rule reads the codebase, so its tests need a codebase
— a fixture small enough to know by heart, and a stand-in for the code index, so the rule can be
built and tested with no server, no network and no nondeterminism. That scaffolding is lanes 1 and
2, and lane 1 is done.

## The pieces, and how they fit

| piece | where | what it is |
|---|---|---|
| the gate | this repo | the weave: two rules, three outcomes |
| the code index | clickhouse-loom, running at `CLICKHOUSE_LOOM_URL` | definitions, callers, impact, context packs, and memories against files |
| the adapter | `hopecurrent/loom-adapter`, to come | the operations, the org and namespace and agent, the token's scope, and the fixture and contract suite it owns |
| the fixture and the stand-in | here now, moving to the adapter | a small codebase, and a stand-in that answers from it |
| `lib/loom` | each weave that uses the index | the one door, so no leaf talks to the index directly |
| the measures | later | blurbs, turns and escapes, the numbers that say whether the codebase is getting easier |

## What is built

- The weave, `is-it-too-big.stol.json`. `stol check` finds no fault.
- Six cases. `stol test` passes 6 of 6: a request that fits, two purposes, the code that cannot
  hold it, a limit that waits, a command that could not run, and a command cut off.
- Two stand-in leaves, `leaves/one-purpose` and `leaves/holds-the-shape`, and a threading,
  `is-it-too-big.json`. The weave ran on the wire: four records were posted and all four landed
  where the weave says they should.
- `guidelines/too-big.tsv`, the two rules, each with the spec rule it comes from above it.
- The fixture, `test/fixture/tiny`: two parts, one shape rule, one symbol and its two callers.
- The stand-in index, `test/stand-in-index`: `POST /v1/<op>`, eight ops, answering from the fixture.

## What is assumed

1. **The two rules are stand-ins.** Both leaves answer from a `stub` field on the record. No model
   is asked, so nothing is proven about whether a cheap model can answer either rule.
2. **No model is reachable from a leaf.** There is no address and no key in the environment, so the
   gate cannot judge anything for real yet. Lane 8.
3. **No code index is reached.** The stand-in answers, but nothing calls it from a leaf yet.
4. **The repo is on the record.** Rule 2 is about one repository, so the record carries `repo`,
   and the shape rules are that repo's.
5. **The leaves share one door each.** When they are real, the model is reached through one
   helper and the code index through another, never directly from a leaf.

## The lanes

[`../LANES.md`](../LANES.md) holds the table and the order. The short of it: lane 1 is done, 2 and
3 are next, 4 and 5 are the two rules made real, 6 and 7 draw the line between stol and the
adapter, 8 is a model in the environment, and 9 is the gate judging on its own.

## A note on the dogfood

Every lane above was held to the weave's own two rules by hand, because the rules are stand-ins
and the gate cannot judge yet. Two findings came out of it. Making the fixture is not a change of
its own by rule 1 — test data is not one of the five purposes — so it rides with the change that
uses it. And a document is one of the five purposes, so rule 1 passes it, but rule 2 does not bind
it: a request that changes no code has no shape to hold. Lane 6 is that case.
