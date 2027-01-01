# Retry: what the weave needs from stol

**Status.** Not built. Written 2027-01-01 so a later session can pick it up.

## What retry is

A state in weavecode should be able to say `"retry": "1h"` instead of being followed by two
extra states that re-run the same command after a wait. Today a state that hits a rate limit or
a timeout must route to a `waiting-<name>` state (which sleeps on an `after` timer) and then to
a `<name>-again` state (which re-runs the command once more). That is four states where one
would do.

## Where it is tracked

stol decision 0023, point 8: "a state may retry its command, at most once, after a written
time." The design loop weave wrote the brief for it at
`weave-design-loop/work/for-stoe/27.1`. Not yet built in stol.

## What this weave does today

`is-it-too-big.stol.json` has eight states that exist only because retry is missing:

| state | why it exists |
|---|---|
| `one-purpose` | the real state |
| `waiting-one-purpose` | `after: 1h` timer — rate limit |
| `one-purpose-again` | re-runs the command once |
| `broken` | second failure → terminal |
| `holds-the-shape` | the real state |
| `waiting-holds-the-shape` | `after: 1h` timer |
| `holds-the-shape-again` | re-runs the command once |
| `broken` | (shared) |

With retry, these collapse to three:

| state | what it does |
|---|---|
| `one-purpose` | runs the command; retries after 1h on `limited` or `timeout`; `broken` on second failure |
| `holds-the-shape` | runs the command; retries after 1h on `limited` or `timeout`; `broken` on second failure |
| `broken` | terminal |

## What stol needs to build

A `retry` field on a state, beside `take`/`run`/`ask`/`query`:

```json
"one-purpose": {
  "take": "one-purpose",
  "retry": "1h",
  "move": [
    { "completed": "too-big", "when": { "eq": ["result", "refused"] } },
    { "completed": "holds-the-shape" },
    { "failed": "broken" }
  ]
}
```

`retry` means: when the command ends `limited` or `timeout`, wait the written time, then run
it one more time. A second `limited`/`timeout` goes to `broken`. Other failures go straight to
`broken`. `completed` lands as normal.

This keeps the language: one state, one command, one written retry policy, and no
`waiting-`/`-again` machinery in the weave itself.

## What the weave must do when retry lands

1. Collapse eight states to three in `is-it-too-big.stol.json`
2. Remove the `waiting-` and `-again` states from the cases
3. Update the cases to expect retry behaviour through stol's test harness
4. The gate's semantics do not change — only the state count does
