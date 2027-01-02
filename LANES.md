# Lanes

The work in progress, in one table. A row is one line. A lane opens, starts and closes with a
commit that changes its row.

| id | what it covers | state | waits on | branch | doc |
|---|---|---|---|---|---|
| 1 | the stand-in index and the fixture | done | — | `main` | — |
| 4 | the real `leaves/one-purpose` | done | — | `main` | `leaves/one-purpose` |
| 5 | the real `leaves/holds-the-shape` | done | — | `main` | `leaves/holds-the-shape` |
| 6 | the adapter-line decision in stol | done | — | `main` | `stol/design/decisions/0063` |
| 7a | adapter repo + CLI (`loom`) | done | — | `main` | `stol-adapter-loom/loom` |
| 7d | adapter: `symbol` and `impact` ops | done | — | `main` | `stol-adapter-loom/loom` |
| 7b | adapter: contract suite against real loom | done | — | `main` | `stol-adapter-loom/test/contract-test` |
| 8 | model address + key in leaf env | done | — | — | Ollama `gpt-oss:20b` |
| 9 | gate judges for real (first run) | done | — | `main` | three records, all processed |
| 10 | `holds-the-shape`: mechanical context pattern | done | — | `work/mechanical-context` | `leaves/holds-the-shape`, `design/mechanical-context-pattern.md` |
| 11 | `one-purpose`: tighten prompt for multi-purpose detection | done | — | `work/tighten-one-purpose` | `leaves/one-purpose` |
| 12 | test case: two-purpose request refused | open | 11 | — | `cases/` |
| 13 | test case: shape violation caught | open | 10 | — | `cases/` |
| 14 | README + LANES cleanup (stale text) | open | — | — | `README.md`, `LANES.md`, `work/README.md` |
| W1 | cost tracking: `tokens_spent` on both leaves | done | — | `work/cost-ledger` | `leaves/one-purpose`, `leaves/holds-the-shape` |
| W2 | the verdict adapter writes a loom memory, with `verdicts.log` as its fallback | done | — | `work/verdict-adapter` | `leaves/hears-verdict` |
| W3 | the rules loaded into loom | done | — | `work/rule-loading` | `scripts/load-rules`, `README.md` |
| W4 | worker cost: `scripts/worker-cost` adds `worker_tokens` to a verdict memory | done | W2 | `work/worker-cost` | `scripts/worker-cost` |

Lanes 2, 3, 7c folded into 7a/7b/7d. Lanes 8 and 9 closed with the first real run.

## The order

10 and 11 are done. 12 waits on 11. 13 waits on 10. 14 runs last.

Wave B: 12, 13 (parallel, after 10 and 11)
Wave C: 14 (cleanup)

## What each lane is for

10 rewrites `holds-the-shape` to call `loom symbol` and `loom impact` instead of
`context-pack`, read shape rules from DESIGN.md, and assemble a tight prompt where the model
compares two mechanical artifacts. The pattern is in `design/mechanical-context-pattern.md`.

11 tightens the `one-purpose` prompt. The first run showed the model passing a two-purpose
request as `clean`. The system message needs explicit examples of what two-purpose looks like,
and a rule that says "a sentence joined by AND is two purposes until proven otherwise."

12 and 13 are new `stol test` cases. 12 posts a two-purpose request without a stub and
expects `too-big`. 13 posts an IO-in-domain request without a stub and expects
`reshape-needed`. Both exercise the real leaves through stol's test harness.

14 removes stale text: the README's "What is not real yet," old lane rows 2/3/6/7/8/9, and
the old ordering paragraph. The map in `work/README.md` needs the same.
