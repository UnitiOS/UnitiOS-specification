# Q-15 — The first gate for Rust

| | |
|---|---|
| **Question** | Q-15, language and stack ([§5](../../spec/5-technology.md#open)): can the core be written in Rust — fast enough, lean enough, and built smoothly by coding agents? |
| **Serves** | The joint session on storage and speed, step 1 of its [six steps](../../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing) (D-125, D-126) |
| **Time limit** | 1 working day; the brake falls at 1.5 days |
| **Date** | Specified 13 Nov 2026. Run 13 Nov 2026 |
| **Failure criterion** | Any threshold below missed, or not built and passing within the time limit |

## What is built

A mini evaluator in Rust. Not product code; *since D-135* kept as a reference when the session closes.

| Part | Content |
|---|---|
| The exact number | A type for exact fractions (VALUE-4, CALC-20): a fast path for small numbers, falling back to large numbers when they overflow |
| Rules | Three kinds: a formula per item, a sum over children, a yes/no condition. **Read as data** — a tree — not written in the code: the real evaluator reads its rules from the graph, so a rule written in code would measure too well |
| A heavy formula | Compound interest over 360 steps, as in the valuation of a life policy. The fractions swell to hundreds of digits, where the fast path no longer serves |
| Two patterns of work | One action arrives and 5–50 values are computed again; all values computed again on every core |
| Data | Millions of values held in memory |

Not in it: storage, the two times, reading rights, the compiler.

## Thresholds

The numbers are Claude's assumptions, derived from the [targets](../../spec/6-targets-and-conformance.md#targets-and-failure-criteria), agreed by Fareza.

| Measure | Passes if |
|---|---|
| Correct | Identical to Python's exact fractions (`fractions.Fraction`) on the same test data. One difference fails |
| Speed | At least 1 million evaluations of a simple rule a second, per core |
| Memory | At most 100 bytes per kept value |
| Pauses | No pause longer than 10 ms with about 30 GB in memory |
| Built smoothly | Built by a coding agent and passing every test within the time limit |

Recorded without a threshold: the time of one evaluation of the heavy formula and the size its numbers reach — it feeds the guess of about 1 ms per policy in the insurer's valuation ([result of part S2](../../spec/3-components/c1-kernel/05-physical-form.md#physical-form), path 3); and the cost of 1 million small reads from SQLite.

## Where it runs

On the one machine of the session, on Linux in Docker (D-124, D-128).

## If it fails

The work stops here. First the cause is judged: the language, or the design — exact fractions cost the same in any language, and that goes back to the evaluator, not to another language. Only then is an alternative tried, Go first (D-126).

## Result

Run on 13 Nov 2026. Raw output: [`runs.txt`](runs.txt). **The gate passed** *(D-129, judged by Fareza on 13 Nov 2026)*: four thresholds passed; the fifth, pauses, cannot be judged on this machine as it was written, and was restated *(D-130)*: 9,999 in 10,000 actions within 1 ms with about 30 GB in memory, set against a control — measured 0.22 – 0.31 ms. The longest pause is left to the load test at the insurer's scale in full ([§6](../../spec/6-targets-and-conformance.md#targets-and-failure-criteria)).

| Measure | Passes if | Measured | Verdict |
|---|---|---|---|
| Correct | Identical to Python's exact fractions | **0 different** in 300,000 single operations, 147,741 results of the three kinds of rule in each of two layouts, and 300 heavy formulas in each of two ways of computing | Passed |
| Speed | ≥ 1 million evaluations of a simple rule a second, per core | **9.26 million** (values found by position) and **5.72 million** (values found by key) on one core; 8.47 and 5.33 million per core on four | Passed |
| Memory | ≤ 100 bytes per kept value | One number: 16 bytes. **16.9** by position; **49.1** by key at 87.5 million values; **70.3** by key at 482 million values, the maps 56% full | Passed |
| Pauses | No pause longer than 10 ms with about 30 GB in memory | Longest, in five runs of three minutes: 14.49, 10.93, and 8.04 ms with 31.5 GB; 9.31 ms with 2 GB. **The machine alone, with no memory and no work, stalls for 11.42 and 10.46 ms** | Cannot be judged here as written; **passed as restated** (D-130) — see below |
| Built smoothly | Built by a coding agent and passing every test within the time limit | About 1,900 lines, written and measured in one sitting on 13 Nov 2026. One compile error (a missing bound). The first run against Python's results had no difference | Passed |

### What was built, more exactly

- **Two layouts for kept values**, both cut into parts that one thread touches at a time, so no lock is needed: *by position* (one array per field — the leanest) and *by key* (a hash map from entity and field to the value — the general one, as a store of facts finds a value). Both read the same rules from [`rules.json`](rules.json).
- **The judge** is [`gen.py`](gen.py): it makes the test data from a fixed seed and computes the expected results with its own small interpreter of `rules.json` on `fractions.Fraction`. The test numbers include the edges of the fast path (around 2^63), unreduced fractions, negatives, and numbers of 30 digits.
- **Data of the speed runs:** 1,000,448 orders with 5–50 lines each, 87.5 million values; 1 line in 100 is large and fine, so that its amount leaves the fast path (0.6% of all values).

### Recorded without a threshold

| Measure | Result |
|---|---|
| The three kinds of rule together, everything again | 3.99 million values a second per core by position, 3.17 million by key |
| One action arrives, 7–52 values again | By key: 59,737 actions a second per core; half within 14 µs, 99 in 100 within 53 µs. By position: 116,418; 5 µs; 41 µs |
| The heavy formula, 360 steps, **reduced at every step** | **18.5 – 41.1 ms** an evaluation; the same in Python: 0.8 – 1.0 ms |
| The heavy formula, **reduced once at the end** | **0.15 – 0.33 ms** an evaluation; 4,382 evaluations a second per core. The same number, to the last digit |
| The size its numbers reach | 864 – 1,331 digits in the numerator, 855 – 1,323 in the denominator |
| 1 million small reads from SQLite 3.46, a table of 5 million rows | 2.15 µs a read from a file with the default cache; 1.75 µs with a cache of 1 GB; 1.05 µs in memory |

### The pauses

| Run, 4 threads, 3 minutes | Memory | Longest | Over 10 ms | 9,999 in 10,000 within |
|---|---|---|---|---|
| Actions, the store growing — first run | 31.5 → 33.9 GB | 14.49 ms | 6 of 37.8 million | 0.22 ms (growing: 2.10 ms) |
| Actions, the store growing — second run | 31.5 → 33.9 GB | 8.04 ms | 0 | 0.24 ms (growing: 1.97 ms) |
| Actions, no growth | 31.6 GB | 10.93 ms | 1 of 37.0 million | 0.31 ms |
| Actions, the store growing | 2.1 GB | 9.31 ms | 0 | 0.31 ms |
| **Control: threads that only read the clock** | none | **11.42 ms** | 1 | — |
| Control, second run (2 minutes) | none | 10.46 ms | 0 | — |

Read by Claude:

- **The bench cannot hold a threshold of 10 ms.** It is a desktop PC running Windows, with Linux inside a virtual machine. A thread that does nothing but read the clock is stopped for 10–11 ms now and then. The longest pauses of the program lie in the same range.
- **No pause that grows with the memory was found.** With 31.5 GB the times are the same as with 2 GB, up to 9,999 actions in 10,000. Rust has no garbage collector, so nothing in the language walks the memory.
- **One pause is real, and it belongs to the design, not the language: a hash map that grows.** A part of about 30,000 values takes about 1 ms to grow (99 in 100 of the new orders within 1.0 ms). The time rises with the size of the part: one map for all 482 million values would stop for seconds.
- **Not separated:** in the first run with growth, 4 new orders took over 10 ms; in the second run, none. Whether the machine or the first use of fresh memory in the virtual machine caused them is not known.

### What it showed beyond its question

Noted in the specification on 13 Nov 2026, with Fareza's consent.

| Finding | Belongs to |
|---|---|
| **A long iteration must not reduce its fraction at every step.** With the usual open-source library for large numbers in Rust, that costs 18–41 ms; reducing once at the end gives the same number in 0.15–0.33 ms. CALC-19 allows any way of calculating that gives the identical result. Faster libraries for large numbers exist but are, from memory and not checked, under the LGPL, which the licence filter (D-120) does not accept | The evaluator (C3) |
| **Kept values must grow in small pieces**, or in a structure that never moves what it holds | The evaluator (C3) and the kernel's value store (C1), part S5 of the joint session |
| **This bench cannot judge a longest time**, only shares (99 in 100, 9,999 in 10,000) set against a control | The conditions of measuring ([§6](../../implementation/3-testing.md#the-method)), step 5 of the six steps |
| Finding a value by key costs about 3 times the memory and 1.6 times the time of finding it by position | The evaluator (C3), part S5 |

### How to run it again

From this folder, with Docker running (`$W` is the path of this folder):

```
docker run --rm -v "$W:/work:ro" -v uniti-gate-data:/data python:3.12-slim-bookworm python /work/gen.py /data/cases
docker run --rm --cpus 4 --memory 16g -v "$W:/work" -v uniti-cargo-registry:/usr/local/cargo/registry   -v uniti-gate-target:/target -v uniti-gate-data:/data -e CARGO_TARGET_DIR=/target -w /work/gate   rust:1-bookworm sh -c "cargo build --release && /target/release/gate verify"
```

Then, in the same way: `gate speed store=dense`, `gate speed store=keyed`, `gate heavy`, `gate sqlite`, and — with `--cpuset-cpus 0,2,4,6,8,10 --memory 37g` in place of the limits — `gate pause gb=30 inserts=5` and `gate stall`.
