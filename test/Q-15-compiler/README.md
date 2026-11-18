# Q-15 — The small compiler

| | |
|---|---|
| **Question** | Q-15, language and stack ([§5](../../spec/5-technology.md#open)): can the compiler of the graph be written in Rust, reading the module text in JSON into one compiled model per module set, with exactly the meaning the reference gives — for the standard's forms and the system's own forms alike (D-127, D-132, D-133)? |
| **Serves** | The joint session on storage and speed, step 3 of its [six steps](../../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) (D-125, D-136) |
| **Time limit** | 3.5 working days: 3 for the compiler, 0.5 for the blind check of the expected results. The brake falls at 5.25 days (D-136) |
| **Date** | Specified 18 Nov 2026 |
| **Failure criterion** | Any of the five below (D-136) |

| # | Fails if |
|---|---|
| 1 | **The compiled model of any module set differs from the reference's**, compared as one neutral dump: for the standard's forms, the model the standard's reference calculator builds from the notation; for the system's forms, the model the Python tools of [the module format](../Q-15-module-format/README.md) read. Stricter than comparing results: a difference no example sees still fails. The results of the examples are compared again in step 4, when the evaluator runs on the model |
| 2 | **A fingerprint differs** from the one the Python tools give for the same document |
| 3 | **A document or a module set is accepted by one and refused by the other** |
| 4 | **A fault planted in the compiler on purpose is not caught** (D-128) |
| 5 | Not built and passing within the brake |

## What is built

A small compiler in Rust, on the shape of [the graph's compiler](../../spec/3-components/c2-model-store/02-shape.md#compiler): form readers, the intermediate representation with its fingerprint, the checks, the linker per module set, and one emitter — the neutral dump. Not product code; kept as a reference when the session closes, never the starting code base of v1 (D-135).

| Part | Content |
|---|---|
| A. The neutral dump, in Python | The model of a module set written as one plain document, the same for both sides: from the reference calculator for the standard's forms; from the Python tools of step 2 for the system's forms |
| B. The compiler, the standard's forms | Readers of the JSON document; the intermediate representation; the fingerprint over the canonical form; the checks of a well-formed document; the linker per set — "applies to" across modules, contributions, the order of choices, the dependency index; the dump |
| C. Compared | Every module set of the standard's conformance cases and content; then faults planted on purpose |
| D. The system's forms, one at a time | The mark for settings, kinds of action, the extensions of the rule language, reactions, mappings, read rules, agent workflows — each read, checked, linked, and compared as in C |
| E. The blind check | Below |

Measured too, as D-127 asks: the memory of a compiled model, the time to compile, one model shared by organisations with the same set.

Not in this step: the evaluator (step 4); compiling only what changed; emitters other than the dump; a second version of any form.

## The blind check of the expected results

*(D-136)* The expected results of the system's forms were all written by Claude, who also wrote the forms and the Python judges (D-132). So a fresh agent with no context of the discussion writes, **from the cards and the documents alone**, the expected results of about **a third of the examples** of the system's forms — chosen across all seven forms and all domains. Its results are set beside those in the documents; every difference is classed — a fault of the example, of the card, of the draft, or of the blind reader — and brought to Fareza. An expected result is never changed only to agree.

## Where it runs

On the one machine of the session, on Linux in Docker, as the gate for Rust (D-124, D-128).
