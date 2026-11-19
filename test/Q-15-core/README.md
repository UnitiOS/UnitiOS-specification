# Q-15 — The core

| | |
|---|---|
| **Question** | Q-05 and Q-15 ([C1](../../spec/3-components/c1-kernel/README.md#open), [§5](../../spec/5-technology.md#open)), the session's second question (D-125): do the components already designed — the kernel on stack B, the write gate, the evaluator — run together behind the small compiler, with results exactly those of the reference, for the standard's forms and the system's own forms alike (D-132, D-133)? Speed is step 5's |
| **Serves** | The joint session on storage and speed, step 4 of its [six steps](../../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) (D-125, D-136, D-139) |
| **Time limit** | 4.5 working days, in six stages below. The brake falls at 6.75 days (D-136) |
| **Date** | Specified 19 Nov 2026 |
| **Failure criterion** | Any of the five below (D-139) |

| # | Fails if |
|---|---|
| 1 | **One example gives a result other than its expected one** — of the standard's cases and content (about 195), or of the system's suite (about 155, D-132). Compared as decided (D-137): the entities created up to their names; the reasons of a refusal without their order |
| 2 | **A fast path differs from the slow path**: kept values, the per-entity index, or the two-range cards answer other than a calculation straight from the facts |
| 3 | **A replay differs**: writing in groups gives other than writing one at a time; rebuilding gives other than following the stream |
| 4 | **A fault planted on purpose is not caught** (D-128) |
| 5 | Not built and passing within the brake |

## What is built

**One flow** (D-125): module → [the small compiler](../Q-15-compiler/README.md) → write gate → evaluator → kernel, in Rust, on Linux in Docker. Stack B (D-121): a journal file of our own, the per-entity index and the value store in SQLite, the two-range cards in DuckDB, embedded. The system's forms run in the core itself, replacing the Python stand-ins of [the module format](../Q-15-module-format/README.md): where their component is not designed, by a stand-in in Rust that applies only what is decided (D-133). Not product code; kept in git as a reference, never the starting code base of v1 (D-135).

**Meaning first, then storage, then the fast paths** (D-139): the meaning is built and proved in memory first, then storage is put under it, so that every change of storage is judged by every example already passed.

| Stage | Content | Done when | Budget |
|---|---|---|---|
| 4.1 The evaluator | Rules computed from the compiled model: exact fractions, two times, every kind of rule, the extensions of the rule language | Every compute example of the standard's cases and of the extensions as expected | 1 day |
| 4.2 The write gate, in memory | Actions accepted or refused by constraints; kinds of action and their calls; settings | Every accept, reject, and call example as expected | 0.75 day |
| 4.3 The system's forms in the core | Mappings, read rules, agent workflows; reactions as far as their meaning is decided | Every example of the system's forms as expected | 1 day |
| 4.4 The kernel on storage | The journal file, the per-entity index and the value store in SQLite, a single writer storing in groups | Every example still as expected, through storage; criterion 3 | 0.75 day |
| 4.5 The fast paths | Kept values read by the write gate, the per-entity index, the two-range cards in DuckDB | Criterion 2 | 0.75 day |
| 4.6 Closing | Everything run again from the start; the result written | All five criteria green; the verdict is Fareza's | 0.25 day |

**In every stage** (D-139):

- **No step back:** the examples of earlier stages stay as expected.
- **Faults planted per stage**, so that its judge is tested when it is built, not only at the end.
- **An early warning:** a stage that passes 1.5 times its budget stops and is brought to Fareza.
- **An expected result is never changed only to agree**; every difference is classed — a fault of the core, of the example, of the draft, or a hole in the standard — and brought to Fareza.
- **Between stages:** a short report to Fareza; when all is green, the next stage starts; when anything is red or differs, work stops and the question is brought to Fareza.

**Moved to step 5** (D-139): the second rung of the judge's ladder (D-128) — the Python calculator on about 1,000 questions over the synthetic data, half of them hard cases — runs in step 5, where the generator makes that data, and before any speed is measured.

Not in this step: speed, the disk, the load player (step 5); work lists, search, the indexes by action (decided by analysis, D-125); reliability — crashes, cutting the power, replication (S7, D-125); the parts of reactions whose meaning is not decided (D-133).

## Where it runs

On the one machine of the session, on Linux in Docker (D-124, D-128).
