# is-it-too-big

`is-it-too-big` is a weave: one file of weavecode a stol reads, holds records for, and moves as the file says. Every change request that comes to it is judged here, and the question is one: can it be one change?

## The two rules

**Rule 1 — one purpose.** A request that asks for more than one purpose is too big. One purpose is one of five, and the list is closed: code moved with nothing a test can see changed; one new behaviour with its tests; one fix with its test; a dependency added or moved; a document. This rule reads the request alone: no code, no repository.

**Rule 2 — the code holds it.** A request that cannot be made without breaking a rule the codebase states about its own shape is a reshape needed. It reads the places the request names and the codebase's own rules of shape: each part's pattern, who may reach whom, what a part may not do.

Neither rule reads what the request declares about itself. A declared size and a declared dependency are never taken on trust, because a request that tells on itself can also leave something out.

## The three outcomes

| outcome | rests | what it means | the remedy |
|---|---|---|---|
| `fit` | `finished` | one purpose, and the code holds it | go on to the weave that does the work |
| `too-big` | `returned` | more than one purpose | the sender splits it into lanes |
| `reshape-needed` | `failed` | one purpose, and the code cannot hold it | an ADR, then the reshape, then the request |

`reshape-needed` is a failure and not a refusal, because the sender cannot fix it by saying more. And it is the debt ledger: every one of them names a reshape the codebase wants, and the count says where the architecture is taxing the work.

A request that changes no code has no shape to hold, so rule 2 does not bind it. That is what the purpose decides.

## The states

| state | command | what it does |
|---|---|---|
| `one-purpose` | `take one-purpose` | the start; rule 1, the request alone |
| `waiting-one-purpose` | none | a limit at rule 1; waits an hour |
| `one-purpose-again` | `take one-purpose` | rule 1's command was cut off; one more run |
| `holds-the-shape` | `take holds-the-shape` | rule 2, the request and the code at its named places |
| `waiting-holds-the-shape` | none | a limit at rule 2; waits an hour |
| `holds-the-shape-again` | `take holds-the-shape` | rule 2's command was cut off; one more run |
| `fit` | none, rests `finished` | one purpose, and the code holds it |
| `too-big` | none, rests `returned` | more than one purpose; back to be split |
| `reshape-needed` | none, rests `failed` | one purpose, and the architecture blocks it |
| `broken` | none, rests `failed` | a command could not run; nothing decided |

`waiting-` and `-again` exist because weavecode has no `retry` yet. stol agreed to one (decision 0023, point 8) and the design loop wrote the brief for it (`weave-design-loop/work/for-stoe/27.1`). When it lands, four states go and each state's ways out carry `{ "retry": "1h" }` instead.

## What is here

| path | what it is |
|---|---|
| `is-it-too-big.stol.json` | the weave |
| `cases/` | the cases `stol test` runs: one JSON file a case |
| `guidelines/too-big.tsv` | the two rules, each with the spec rule it comes from |
| `design/README.md` | why the gate is what it is: the two rules, the three outcomes, the failure mode, and what is not the gate's |
| `leaves/` | the command of each call the weave names |
| `is-it-too-big.json` | the threading: the port, the data, the leaves, and the adapter that hears a verdict |
| `test/` | the fixture codebase, and the stand-in index that answers from it |
| `work/` | what is built, what is assumed, and the map |
| `LANES.md` | the lanes, in one table |

## What is not real yet

The two leaves are stand-ins. Both answer from a `stub` field on the record, so the weave runs and decides nothing. No model is reached and no code index is asked. `LANES.md` says what closes that.

## Check it, and run it

```sh
stol check is-it-too-big.stol.json
stol check --host is-it-too-big.json
stol test cases/*.json
stol --host is-it-too-big.json
```

`stol check` prints every fault and exits 0 when there is none. `stol test` runs each case with no command run and no wait. `stol --host` serves the weave on the port the threading names.

## Loading the rules

The gate reads its two rules from loom, not from the file beside this one. They sit there as one knowledge document, tagged `rules:hopecurrent/weave-is-it-too-big`. A person loads them once, by hand.

```sh
sh scripts/load-rules
```

The script reads `guidelines/too-big.tsv` and posts the whole text to the loom named by `CLICKHOUSE_LOOM_URL`, with `CLICKHOUSE_LOOM_TOKEN` as the bearer header. Both come from the environment, or from a `.env` at the repository root. It exits 0 when loom took the document, and 1 on any failure. Running it again versions the same document rather than adding a second.

The minimizer reads a weave's rules back with that tag and proposes a change to them, so this step is the one that puts the rules where a rule change can reach the gate.

## Recording the worker's cost

A verdict says what the gate judged; it says nothing about what the worker then spent building the change. `scripts/worker-cost` adds that, so the minimizer's ledger can count what a judgement was worth.

It reads one event on stdin, `{"repo": "…", "record_id": "…", "tokens_spent": 123}`, where `tokens_spent` is the worker's total for the run. It reads the verdict memory at `verdict/<repo>/<record-id>` from loom under the agent `design-loop` — the agent the verdict adapter writes it under — merges `worker_tokens` into the verdict JSON, and writes the memory back under the same key and the same agent. The verdict's own fields are kept.

```sh
echo '{"repo": "hopecurrent/weave-is-it-too-big", "record_id": "12", "tokens_spent": 4210}' | bash scripts/worker-cost
```

It reads `CLICKHOUSE_LOOM_URL` and `CLICKHOUSE_LOOM_TOKEN` from the environment, or from the `.env` at the repository root. It exits 0 when the memory was updated, and 1 on any failure. It is a `bash` script.

`test/worker-cost-test` proves it: it writes a verdict the way the adapter does, runs the script, and reads the memory back.

## The language

A weave is written in weavecode. [The guide](https://github.com/hopecurrent/stol/blob/main/guides/weavecode.md) says the language, and the `$schema` at the top of the weave gives an editor completion. A weave's file ends in `.stol.json`.
