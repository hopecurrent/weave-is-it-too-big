# How a leaf assembles context: the mechanical pattern

**Status.** Design note, 2027-01-01. Written after the first real run of the gate showed
the model judging everything as `fit`. This note states the pattern. The leaf it describes is
not built yet.

## The problem

A small local model (`gpt-oss:20b`, 500 tokens of context, ~170 tok/s) judged three test
records. All three came back `fit` — including a two-purpose request and an IO-in-domain
request. The model was not wrong. It was given almost nothing to work with: the request text,
the shape rules, and 15 tokens of repo map from `code.context_pack`. It could not see the code
the request named, so it could not compare the change against the shape rules. It shrugged.

The answer is not a frontier model with 500k tokens of context. The answer is mechanical
assembly: the leaf gathers exactly the code the request touches, formats it beside the
rule it must hold, and asks a yes/no question. The model does zero discovery. It is a
diff between two mechanical artifacts.

## The pattern

A leaf that judges a code change against a shape rule does five things, and only the fifth
reaches a model:

1. **Parse the request.** Extract the symbols it names — functions, structs, files. A cheap
   model can do this, or a grep when the request is a single sentence. For the gate, the
   sender names the places: `files`, `symbols`, or both, on the record.

2. **Read the code.** For each named symbol, call `loom symbol <name>` to get its definition
   (body, signature, file). For each, call `loom impact <name>` to get its callers and
   tests. The loom adapter runs at the treesitter tier — no model needed.

3. **Read the shape rule.** Find the DESIGN.md for the part the named file belongs to. A
   repo's parts declare their own rules: `src/domain/DESIGN.md` says "the domain holds no IO."
   The leaf matches the file path to the part's root and reads its DESIGN.md. One shape rule,
   one sentence.

4. **Cut the context.** Assemble a tight prompt: the shape rule (one sentence), the code
   (the symbol body, its callers, the files it touches), and the request. Under 1000 tokens.
   No repo map, no guidelines dump, no discovery.

5. **Ask one question.** "Does this change break the rule? Answer yes or no, with one
   sentence." The model compares two things the leaf already gathered and answers one bit.

## What this replaces

The current `holds-the-shape` leaf calls `loom context-pack` once and sends whatever comes
back to the model alongside the full guidelines file. `context-pack` returns synthesized
context — it needs a model key in loom, and without one it returns a sparse repo map. The
leaf gets 15 tokens of signal and 485 tokens of guidelines. That is the wrong ratio.

The new leaf calls `loom symbol` and `loom impact` instead, reads DESIGN.md directly, and
builds the prompt from mechanical pieces. No synthesis, no guidelines file in the prompt
(the shape rules ARE the DESIGN.md files), and no discovery asked of the model.

## What changes in the weave

The record gains `files` or `symbols` — the places the request touches. Rule 1 sets them
when the request names them. Rule 2 reads them and calls loom for each.

`leaves/holds-the-shape` is rewritten to this pattern. The stub bypass stays. The model
call stays. Only the context assembly changes.

## What does not change

The weave's states, the three outcomes, the threading, and `leaves/one-purpose` are
untouched. Rule 1 still reads the request alone. Rule 2 still reads the code through loom.
The pattern is about how the leaf gathers what it sends to the model, not about what the
weave asks.
