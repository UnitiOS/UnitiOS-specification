# Q-15 — The first gate for Rust

| | |
|---|---|
| **Question** | Q-15, language and stack ([§5](../spec/5-technology.md#open)): can the core be written in Rust — fast enough, lean enough, and built smoothly by coding agents? |
| **Serves** | The joint session on storage and speed, step 1 of its [six steps](../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) (D-125, D-126) |
| **Time limit** | 1 working day; the brake falls at 1.5 days |
| **Date** | Specified 13 Nov 2026. Not started |
| **Failure criterion** | Any threshold below missed, or not built and passing within the time limit |

## What is built

A mini evaluator in Rust. Not product code; discarded when the session closes (D-112).

| Part | Content |
|---|---|
| The exact number | A type for exact fractions (VALUE-4, CALC-20): a fast path for small numbers, falling back to large numbers when they overflow |
| Rules | Three kinds: a formula per item, a sum over children, a yes/no condition. **Read as data** — a tree — not written in the code: the real evaluator reads its rules from the graph, so a rule written in code would measure too well |
| A heavy formula | Compound interest over 360 steps, as in the valuation of a life policy. The fractions swell to hundreds of digits, where the fast path no longer serves |
| Two patterns of work | One action arrives and 5–50 values are computed again; all values computed again on every core |
| Data | Millions of values held in memory |

Not in it: storage, the two times, reading rights, the compiler.

## Thresholds

The numbers are Claude's assumptions, derived from the [targets](../spec/6-implementation.md#targets-and-failure-criteria), agreed by Fareza.

| Measure | Passes if |
|---|---|
| Correct | Identical to Python's exact fractions (`fractions.Fraction`) on the same test data. One difference fails |
| Speed | At least 1 million evaluations of a simple rule a second, per core |
| Memory | At most 100 bytes per kept value |
| Pauses | No pause longer than 10 ms with about 30 GB in memory |
| Built smoothly | Built by a coding agent and passing every test within the time limit |

Recorded without a threshold: the time of one evaluation of the heavy formula and the size its numbers reach — it feeds the guess of about 1 ms per policy in the insurer's valuation ([result of part S2](../spec/3-components/c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure), path 3); and the cost of 1 million small reads from SQLite.

## Where it runs

On the one machine of the session, on Linux in Docker (D-124, D-128).

## If it fails

The work stops here. First the cause is judged: the language, or the design — exact fractions cost the same in any language, and that goes back to the evaluator, not to another language. Only then is an alternative tried, Go first (D-126).

## Result

Not run yet.
