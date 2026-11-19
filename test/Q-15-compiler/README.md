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

## Result

*(D-137)* Built and compared on 18 Nov 2026, within the budget. The compiler is in `compiler/` (Rust, about 4,200 lines); the Python side in `tool/`.

| Failure criterion | Measured |
|---|---|
| 1. A compiled model differs from the reference's | **None.** 83 module sets of the standard's cases and content; 964 dumps of linking sets spoiled on purpose — a name in two used modules, a module not used, another version, a lost card, letters — of which the reference refuses 224; 246 module sets of the system's samples, 29 of them refused by both. Every dump the same, byte for byte |
| 2. A fingerprint differs | **None**, over every document accepted |
| 3. Accepted by one, refused by the other | **None.** 4,661 documents — 117 real, 4,544 spoiled on purpose: 834 accepted, 3,008 refused, 819 not JSON text; the same verdict and the same problem paths. **Against the standard's reader too:** of the 834 the draft accepts, the reader reads 817 and refuses 17; the compiler takes the same 817 |
| 4. A planted fault not caught | **None:** 12 faults (`tool/faults.sh`), every one caught |
| 5. Not built within the brake | Built in one day of 3.5 |

**Measured** (D-127), on the session's machine in Docker, 4 cores:

| Measure | Result |
|---|---|
| Time to read, check, link, and dump one module set | about **3.1 ms** for the standard's sets; about **4.4 ms** for the system's samples |
| Memory of a compiled model | about **73 KiB** a module (263 modules in 31 sets) |
| One model shared by 100,000 organisations with the same set | **768 KiB** more in all |

The eight proofs of step 2 still pass with the draft as changed below.

## What the compiler found

1. **The letters of a name were missing from the draft.** The draft accepted a concept written in small letters and a property with a capital; the standard refuses them (`form/02` §2.4, ADDRESS-2). Added to the draft, its check, and the compiler.
2. **The draft accepted about 85 documents that the standard's reader refuses.** The draft checked the shape of a document, not the standard's rules on how a name, a call, a value type, a version, a bridge, and a unit are written — for example a number with no direction (CONCEPT-5), `sum()` with no argument (NOTATION-15), a version with a space (NOTATION-16), a choice with the name of a card (ADDRESS-3). Each rule is now checked where its kind belongs ([the table in the format](../Q-15-module-format/format.md#formulas)): how a thing is written, in the well-formed check; whether a part is there at all, in the compiler (principle 7). The measure is now the reader itself, kept as part of the check (`tool/agreement.py`, criterion 3).
3. **The Python check failed with an error on 52 documents** — a name or a form written as a list or an object. Fixed; it now refuses them, as the compiler did.
4. **The draft is stricter than the standard's reader in two places.** The reader reads an example and a contribution whose names break the letters of ADDRESS-2; the draft refuses them, as the rule says. A hole of the reference calculator, not of the draft (CF-39). Such a document is refused by the draft, so it is not set before the reader, and the measure does not count it.
5. **A record with a part written twice** is refused by the reader, but appendix A §2.6 does not say so: a hole of the standard's text (CF-40).

## The blind check — result

A fresh agent, with no context of the discussion, answered 140 blanks in 58 examples of the system's forms, across all seven forms and their domains, from the cards and the documents alone (`blind/`: the documents given, the answers, its notes on unsure points, and the comparison). **135 the same, 2 differing only in order, 3 different.** Every difference classed with Fareza:

| Difference | Class | What was done |
|---|---|---|
| A cancelled order approved (`demo.sales`) | The example's: the document lacked the constraint its title promises | The constraint `only_a_draft_is_approved` added, with the starting facts the standard then requires |
| An ended value of a property with one value (`demo.team`) | The draft's: silent | A fact that ends or retracts the value of a property with one value carries no value ([the format](../Q-15-module-format/format.md#the-example-of-a-kind-of-action-a-call)) |
| The names of entities created by a mapping (`demo.shop`) | The judge's: compared as written | Two results are compared up to the names of the entities created — in the comparison of step 4 |
| The reasons of a refusal, in another order (2) | The draft's: silent | Compared without their order |

Also from the notes: `demo.work` named a concept it did not hold — added; an example of `demo.clinic` had a title that promised more than it showed — retitled. One question no source answers — whether an agent's task that has ended still reads — is open with the agent workflow ([Q-35](../../spec/3-components/c2-model-store/README.md#q-35--whether-an-ended-task-still-reads)).

## Verdict

*(D-138)* Judged by Fareza on 19 Nov 2026: **passed**. None of the five failure criteria is met.

- **Time:** about 1 working day (18 Nov 2026), under the budget of 3.5.
- **Kept** (D-135): the compiler in git as a reference, never the starting code base of v1; the Python side, the agreement with the standard's reader, and the planted faults as part of the check; the blind check's material in `blind/`.
- Two holes of the standard found here are noted as candidates for v0.2 ([CF-39, CF-40](../../standard-findings.md)).
- **Next:** step 4, the core.

## How to run it again

From `test/`, with Python 3 and the standard beside `system-design/`, and Docker:

```
cd Q-15-compiler
python -I -X utf8 tool/dump.py            # the standard's sets -> expected/
python -I -X utf8 tool/links.py           # spoiled linking sets -> links/
python -I -X utf8 tool/system_dump.py     # the system's samples -> system/
python -I -X utf8 tool/corpus.py          # documents, spoiled -> corpus/, expected/wellformed.json
python -I -X utf8 tool/agreement.py       # the standard's reader -> expected/reference.json
cd ..
docker run --rm -v "$PWD:/work" -v uniti-compiler-target:/target -e CARGO_TARGET_DIR=/target -w /work rust:1-bookworm sh -c '
  cd Q-15-compiler/compiler && cargo build --release && cd /work && B=/target/release/compiler &&
  $B dump Q-15-module-format/out Q-15-compiler/actual &&
  $B dump Q-15-compiler/links/cases Q-15-compiler/actual/links &&
  $B dump Q-15-compiler/system/cases Q-15-compiler/actual/system &&
  $B check Q-15-compiler/corpus/list.txt Q-15-compiler/actual/wellformed.json &&
  sh Q-15-compiler/tool/faults.sh'
cd Q-15-compiler
python -I -X utf8 tool/compare.py                   # criteria 1-3
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do python -I -X utf8 tool/compare.py faults/$n; done   # each must fail
```

`tool/dump.py` needs `../Q-15-module-format/out/`, written by that check's `tool/prove.py`. What the tools write is not kept in git.
