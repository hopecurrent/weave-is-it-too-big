# is-it-too-big

`is-it-too-big` is a weave: one file of weavecode a stol reads, holds records for, and moves as the file says. It answers one question about a problem that comes to it, and one only: is it too big to be one change?

Every problem that arrives is judged. The answer is one of two. Too big rests `returned`, with the reasons on the record, and whoever sent it takes it to the weave that splits it. Not too big rests `finished`, with what was counted kept on the record.

The decision is made by counting, so the whole weave costs nothing and waits for nothing: no model is asked, no clock is read, no network is reached.

## The three counts, in order

| state | what it counts | the line |
|---|---|---|
| `checking` | the size the sender declared, and the paths it named | XS or S, and 8 paths or fewer |
| `counting` | the diff at the record's commit, against its base: the changed lines of code with tests set aside, and the files it touches | 8 files or fewer |
| `weighing` | the changed lines of code against the house's number | 300, unless the record says in one sentence why it is still one purpose |

`checking` is the free one and the first, and it reads a claim. `counting` reads the diff, which cannot lie, so it can overrule the claim. `weighing` holds the exception the org's spec gives: a change over the number goes on when it is still one purpose, and the record says why.

A count that could not be taken decides nothing. The record goes to `broken` and rests `failed`, because a fault of the run is never a verdict on the problem.

## What is here

| path | what it is |
|---|---|
| `is-it-too-big.stol.json` | the weave |
| `cases/` | the cases `stol test` runs: one JSON file a case |
| `leaves/` | the command of each call the weave names, one file a call (not written yet) |
| `lib/` | what the leaves share, a script or a library (empty) |
| `guidelines/` | the guidelines a weave's checks read (empty) |
| `prompts/` | the prompt of each state that asks a model (empty) |

The weave names three calls, `declared`, `diff` and `weigh`. Their leaves are not written yet, so the weave passes its own cases and runs nothing. That is the next brief.

## Check it, and run it

```sh
stol check is-it-too-big.stol.json
stol test cases
stol is-it-too-big.stol.json
```

`stol check` prints every fault and exits 0 when there is none. `stol test` runs each case with no command run and no wait. `stol is-it-too-big.stol.json` serves the weave on 127.0.0.1:3000.

## The language

A weave is written in weavecode. [The guide](https://github.com/hopecurrent/stol/blob/main/guides/weavecode.md) says the language, and the `$schema` at the top of the weave gives an editor completion. A weave's file ends in `.stol.json`.
