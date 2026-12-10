# Q-15 — The core

| | |
|---|---|
| **Question** | Q-05 and Q-15 ([C1](../../spec/3-components/c1-kernel/README.md#open), [§5](../../spec/5-technology.md#open)), the session's second question (D-125): do the components already designed — the kernel on stack B, the write gate, the evaluator — run together behind the small compiler, with results exactly those of the reference, for the standard's forms and the system's own forms alike (D-132, D-133)? Speed is step 5's |
| **Serves** | The joint session on storage and speed, step 4 of its [six steps](../../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing) (D-125, D-136, D-139) |
| **Time limit** | 4.5 working days, in six stages below. The brake falls at 6.75 days (D-136) |
| **Date** | Specified 19 Nov 2026; passed 20 Nov 2026 (D-140) |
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

## Result

Built 19 Nov 2026 in stages 4.1 – 4.5; everything run again from the start on 20 Nov 2026 (stage 4.6): the generated folders removed, the core built from a clean target, the reference side, the core, the judge, and every planted fault run anew. The core is in `core/` (Rust, about 8,000 lines); the Python side in `tool/` (about 1,100 lines).

| Failure criterion | Measured |
|---|---|
| 1. An example not as expected | **None.** 195 examples of the standard's cases and content (136 compute, 59 accept and reject) and 155 of the system's suite (22 compute, 7 accept and reject, 35 calls, 91 of the system's forms): every one gives its stated result, and the core's answer is the reference's, byte for byte. Also the same: 9 examples of the core's own probes, a sweep of 3,028 further questions in 164 examples, and 5,671 examples in 804 sets spoiled on purpose |
| 2. A fast path differs from the slow path | **None.** 489,872 questions of facts, each answered by the per-entity index and by the two-range cards beside the slow path — 35,215 of them at a past R, served by the cards; 28 kept values used by the write gate, each set against a calculation from the facts |
| 3. A replay differs | **None.** 9,928 fact stores, 273,906 actions, 296,123 facts through storage: written in groups (of 1 to 5) and one at a time, the same journal and index; read back, the same facts and actions; the fingerprints hold; rebuilt in bulk from the journal, the same index |
| 4. A planted fault not caught | **None:** 42 faults, 6 to 12 per stage (`tool/faults.sh`), every one caught |
| 5. Not built within the brake | Built on 19 Nov 2026 and closed on 20 Nov 2026, within the budget of 4.5 days; no stage reached the early warning |

**How the examples are judged** (`tool/compare.py`): per stage, the core's answers set against the reference's — compute, the sweep, accept and reject, calls, the system's forms, the spoiled sets — then the report of storage and the fast paths (`core-replay.jsonl`). The reference is the standard's calculator for compute, accept, and reject; for calls and the system's forms, the Python stand-ins of [the module format](../Q-15-module-format/README.md), with the action of a call judged by the calculator (D-133).

**The judge's own tests.** The cases held no example that some planted faults would change. Two additions closed that, each proved by the reference before it judged the core:

- **Probes** (`tool/probes.py`, `probes/`): 9 examples of the core's own — a third that does not end, an iteration one step short of its limit, two values tied in time, two members failing at once (stage 4.1); a value stated twice at one valid time, and two actions of one stream (stage 4.5).
- **Spoiled sets** (`tool/spoiled.py`): the spoiled documents of step 2 run as cases, with every firing on time marked late added in step 4.

**How the faults are caught** (run again on 20 Nov 2026). Every fault makes the judge fail, but not all alike:

- **Fault 1** (a cycle not found) is caught by the core stopping, not by a differing answer: the cycle recurses without end.
- **Faults 6 and 8**, of the slow path's reading of facts, are caught since stage 4.5 by criterion 2 alone. The answers are now served by the fast paths, so a fault of the slow path shows as a fast path that differs from it.
- **Faults 6, 37, and 41 are caught by one case each** — 37 and 41 by the probe of stage 4.5. Thin, but caught; the long histories of step 5 will test kept values and cards more.

**Versions.** DuckDB 2.0.0, embedded, as in [the facts of the products](../../spec/3-components/c1-kernel/README.md); SQLite 3.46.0, bundled by the Rust crate used (`rusqlite` 0.32.1), not the 3.54.1 of those facts.

## What the core found

1. **Three samples of the system were not whole** (stage 4.2). `demo.payments`, `demo.restaurant`, and `demo.work` lacked concepts, properties, `applies_to`, or starting facts that their examples need. Made whole by Fareza's choice; no expected result changed; steps 2 and 3 run again with no difference.
2. **A fault of the workflow stand-in of step 2** (stage 4.3). A value that cannot be computed made it stop, where it should count as reached. Fixed; W1 – W9 hold ([recorded there](../Q-15-module-format/README.md)).
3. **The example of the kind `sees` in `demo.assistant`** had been judged by no proof of step 2. Judged here, it is as it states.
4. **The faults of step 2 did not reach every rule of reactions.** No spoiled document marked a firing on time as late. Added to the spoiled sets (stage 4.3).
5. **The examples are short**, so kept values are hardly exercised: 28 uses. Their real test is a long history, in step 5.

## What this check does not cover

Each is either out of the step by its specification, or a hole of the check noted for the step it belongs to:

- **Redaction** is not exercised: no example holds one, and destroying a value in storage is not built. The other kinds, as far as the examples hold them, give on the cards the results of the slow path. Redaction is S7's.
- **Kept values are not updated by adding a difference** (a sum, a count). A value is computed again from the facts, which the design allows; whether a difference is needed is a question of speed, for step 5.
- **A kept value at a past R** is guarded in the code, but never reached: the write gate always judges as known now.
- **The values of the state before an action are kept ready** for the constraints that judge it: a choice made in building, not a decision of the design.
- **Calls:** the concept of an existing entity named by a call is not checked; nor `which_property: setting`; nor "as known when recorded" for a call.
- **Storage runs in memory** (`--tmpfs /tmp`), and every value goes to the value store; one DuckDB engine serves a whole run. The disk and speed are step 5's.

## Verdict

*(D-140)* Judged by Fareza on 20 Nov 2026: **passed**. None of the five failure criteria is met.

- **Time:** built on 19 Nov 2026 and closed on 20 Nov 2026, under the budget of 4.5 days.
- **Passed for now:** what this check does not cover, and the faults caught thinly, stay noted above; their solutions are looked for as the later steps meet them.
- **Next:** step 5, measuring.

## How to run it again

From `test/`, with Python 3, the standard beside `system-design/`, and Docker. About 5 minutes to build the core from a clean target, 4 to run it, and 23 for the faults:

```
cd Q-15-core
python -I -X utf8 tool/probes.py      # the core's own probes -> probes/
python -I -X utf8 tool/spoiled.py     # spoiled sets of step 2 -> spoiled/, answers/reference-spoiled.jsonl
python -I -X utf8 tool/cases.py       # every case -> cases/
python -I -X utf8 tool/answers.py     # the reference calculator -> answers/reference*.jsonl
python -I -X utf8 tool/forms.py       # the stand-ins of the system's forms -> answers/reference-forms.jsonl
cd ..
docker run --rm -v "$PWD:/work" -v uniti-core-target:/target -v uniti-cargo-registry:/usr/local/cargo/registry \
  -e CARGO_TARGET_DIR=/target -w /work/Q-15-core/core rust:1-bookworm cargo build --release
docker run --rm --tmpfs /tmp --ulimit nofile=65536:65536 -v "$PWD:/work" -v uniti-core-target:/target -w /work \
  rust:1-bookworm sh -c '/target/release/core run Q-15-core/cases Q-15-core/answers && sh Q-15-core/tool/faults.sh'
cd Q-15-core
python -I -X utf8 tool/compare.py                                              # criteria 1-3
for n in $(seq 1 42); do python -I -X utf8 tool/compare.py faults/$n; done     # each must fail
```

On Windows, prefix the `docker` commands with `MSYS_NO_PATHCONV=1` in Git Bash.
