# tiny

The fixture codebase. Small on purpose: two parts, one shape rule, one symbol and the two
places that call it, and one test.

## The shape rules

- **The domain holds no IO.** Nothing under `src/domain/` reads a file, the clock, a socket or
  the environment. What the domain needs is handed to it.

## The parts

| part | where | its pattern |
|---|---|---|
| domain | `src/domain/` | pure functions, no IO |
| service | `src/service/` | reads and writes, and calls the domain |
