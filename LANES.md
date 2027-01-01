# Lanes

The work in progress, in one table. A row is one line; the doc says more. A lane opens, starts
and closes with a commit that changes its row.

| id | what it covers | whose | state | waits on | branch | doc |
|---|---|---|---|---|---|---|
| 1 | the stand-in index and the fixture it answers from | session | done | — | `main` | `test/stand-in-index`, `test/fixture/tiny` |
| 2 | the contract suite: one suite run against the stand-in, and against a real loom loaded with the same fixture | session | open | 1 | — | `test/contract` |
| 3 | `lib/loom`: the one door to the code index, its address and token from the environment | session | open | 2 | — | `lib/loom` |
| 4 | the real `leaves/one-purpose`: one small model call, the rule and the request | session | done | — | `work/real-one-purpose` | `leaves/one-purpose` |
| 5 | the real `leaves/holds-the-shape`: the code slice and the shape rules, one small model call | session | done | — | `work/real-holds-shape` | `leaves/holds-the-shape` |
| 6 | the stol decision that draws the adapter line: what ships with stol, what is its own repo | owner | open | — | — | a decision in `hopecurrent/stol` |
| 7 | the adapter repo: the operations, the org and namespace and agent, the token's scope, and the fixture and the suite it owns | session | waiting | 6 | — | `hopecurrent/loom-adapter` |
| 8 | a model address and key in a leaf's environment | owner | open | — | — | the vault |
| 9 | the gate judges for real: rules 1 and 2 together, on the fixture, with no stub | session | waiting | 4, 5 | — | this repo's cases, made real |

Lane 1 closed with the merge on `main`. A lane's worktree lives only while the lane is open.

## The order

1 is done. 2 next, then 3, then 5. 4 runs beside them once 8 is answered. 9 closes the first
real judgment. 6 opens 7, and 7 takes the fixture and the contract suite with it, since the
adapter owns the contract they prove.

## What each lane is for

1 and 2 are the test scaffolding every coding weave needs: a codebase small enough to know by
heart, and a stand-in for the index, so a rule can be developed and tested with no server, no
network and no nondeterminism. 3 is the seam a leaf uses, so no leaf talks to the index directly.

4 and 5 are the two rules, made real. 4 needs no code at all, which is why it is cheap and why
it is the first rule. 5 needs the code slice, so it waits on 3.

6 and 7 are the line between stol and the adapter: stol keeps the language and the seam, the
adapter keeps the service's operations and its own tests.

8 is not code. A leaf reaches a model through one helper with the address and the key in its
environment, and there is none today, so the gate cannot judge anything for real until it is
there.

9 is the point of all of it: the gate judging a request on its own, with no stub, on a codebase
it can see.
