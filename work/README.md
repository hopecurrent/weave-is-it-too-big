# is-it-too-big: what is built, what is assumed, what is next

Every change request that comes to this weave is judged here, and the question is one: can it
be one change? Two rules answer it, and the weave is the whole of that decision.

## What is built

- The weave, `is-it-too-big.stol.json`. `stol check` finds no fault.
- Six cases. `stol test` passes 6 of 6: a request that fits, two purposes, the code that cannot
  hold it, a limit that waits, a command that could not run, and a command cut off.
- Two stand-in leaves, `leaves/one-purpose` and `leaves/holds-the-shape`, and a threading,
  `is-it-too-big.json`. The weave ran on the wire: four records were posted and all four landed
  where the weave says they should.
- `guidelines/too-big.tsv`, the two rules, each with the spec rule it comes from above it.

## What is assumed

1. **The two rules are stand-ins.** Both leaves answer from a `stub` field on the record. No model
   is asked, so nothing is proven about whether a cheap model can answer either rule.
2. **No code index is reached.** `holds-the-shape` needs the places the request names and the
   codebase's own rules of shape. It gets neither yet, so rule 2 has nothing to read.
3. **The repo is on the record.** Rule 2 is about one repository, so the record carries `repo`,
   and the shape rules are that repo's.
4. **The leaves share one door each.** When they are real, the model is reached through one
   helper and the code index through another, never directly from a leaf.

## The tasks

Each is one change, and each was held to the weave's own two rules. The verdict is what the gate
would say today.

| # | the change | rule 1 | rule 2 |
|---|---|---|---|
| 1 | The stand-in index, and the fixture repo it answers from | fits | holds |
| 2 | The contract suite: one suite against the stand-in and against a real loom loaded with the fixture | fits | holds |
| 3 | `lib/loom`: the one door to the code index, address and token from the environment | fits | holds |
| 4 | The real `leaves/one-purpose`: one small model call, the rule and the request | fits | holds |
| 5 | The real `leaves/holds-the-shape`: the code slice and the shape rules, one small model call | fits | holds |
| 6 | The stol decision that draws the adapter line: what ships with stol, what is its own repo | a document | not a code change |
| 7 | The adapter repo: the operations, the org and namespace and agent, the token scope | fits | holds |

The fixture is not a task of its own. It is test data, and none of the five purposes names test
data on its own, so it goes in with task 1, which is the change that uses it.

Task 6 is a document, so rule 2 does not bind it. A request that changes no code has no shape to
hold, and the gate says so rather than reading the codebase for nothing.
