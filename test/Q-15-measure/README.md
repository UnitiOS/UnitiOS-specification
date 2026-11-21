# Q-15 — Measuring

| | |
|---|---|
| **Question** | Q-05 and Q-15 ([C1](../../spec/3-components/c1-kernel/README.md#open), [§5](../../spec/5-technology.md#open)), the session's third question (D-125): is the speed of the core reasonable against [the targets](../../spec/6-implementation.md#targets-and-failure-criteria) — met at Nusantara's volume on this machine, and estimated for the insurer from a curve? |
| **Serves** | The joint session on storage and speed, step 5 of its [six steps](../../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench): parts S5 and S6 of [its plan](../../spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed), as narrowed by D-124 and D-125 (D-141) |
| **Time limit** | **4 working days** *(D-141; was 2)*, in six stages below. The brake falls at 6 days |
| **Date** | Specified 20 Nov 2026 |
| **Failure criterion** | Below (D-141) |

## What is measured

The core passed in [step 4](../Q-15-core/README.md) — module → small compiler → write gate → evaluator → kernel on stack B — on **the bench of D-128**: one model shaped like the insurer, a generator writing one file of actions from a fixed seed, the judge's ladder, and three measuring tools. Shared tools — the generator, the load player, the timer — are kept in the session's shared folder, created with its first tool, as [the session's rules](../README.md#the-joint-session-on-storage-and-speed) ask.

**In six stages** (D-141), each with a short report to Fareza; when all is green the next starts, when anything is red work stops and the question is brought to Fareza:

| Stage | Content | Budget |
|---|---|---|
| 5.1 The tools | The speed of the disk measured first — one wait for the disk, guessed at 1 – 3 ms (D-128); a control of the machine (D-130); the timer (99 of 100 requests under what) and a sheet of results per run | 0.25 day |
| 5.2 The model and the data | Modules shaped like the insurer — policies thirty years old, a cap read by every claim, a valuation — using the system's forms too; their examples proved by the reference first. The generator: one file of actions, a fixed seed, the [reference loads](../../spec/6-implementation.md#reference-loads) as knobs, backdated corrections 2% of actions (70% within 30 days, 25% within a year, 5% beyond), hard cases marked | 1 day |
| 5.3 The core, running on | Filled through the path of writing, the cards and the kept values updated per action; the judge on the synthetic data: the Python calculator on about 1,000 questions, half of them hard cases (rung 2); the fast paths against the slow path over all data (rung 3); a replay in order (rung 4); faults planted for this stage | 1 day |
| 5.4 Nusantara's volume | *D-142:* first, the recovery of the index and the cards from the journal on start, built and tested by stopping the process in the middle of writing. About 6.5 million actions, on 4 cores and 16 GB: writing (p99, p50, actions a second), light and medium reads, the heavy report at two times, migration, rebuilding derived storage, kept values keeping up; backdated corrections at 0.5%, 2%, and 10% | 0.75 day |
| 5.5 The curve | 15 and 30 million actions, memory limited so that the data stays about ten times the memory; the rates at several levels of filling, and from 1 to 10 cores; the insurer estimated — the valuation from a slice of 30,000 policies, the bulk mode of migration, 200 actions a second | 0.75 day |
| 5.6 Closing | Everything run again from the start; the result written | 0.25 day |

**Within the limits of the bench** (D-124): this machine only; at most 3 hours per process — filling stops and goes on later, and filled data is used again.

## Failure criterion

*(D-141)*

- **Correctness, as in step 4:** one result different from the reference calculator, from the slow path, or from a replay is a failure; a fault planted on purpose and not caught is a failure. An expected result is never changed only to agree; every difference is classed and brought to Fareza.
- **Speed: the ten [failure criteria of §6](../../spec/6-implementation.md#targets-and-failure-criteria)**, as far as this machine can measure them, with their three outcomes — **met**; **missed**, at most 3 times slower than the target, tuned, no decision reopened; **failed**, a named decision reopened. Not measured here: reading rights in two layers, which wait for the read gate (D-134). The targets for reading count as met only after the read gate is designed (D-134).
- **The insurer's numbers are estimates from the curve** (D-124), never a failure of this step: a target the curve says may be missed is written down as an open risk.
- **Room to spare** (D-124, made a number by D-141): a target met with less than **twice** the room — the time measured more than half the target — is marked **thin**. Not a failure; brought to step 6.
- **Not built within the brake.**

**In every stage**, as in step 4 (D-139): no step back; faults planted per stage; a stage past 1.5 times its budget stops and is brought to Fareza.

## Where it runs

On the one machine of the session, on Linux in Docker, with limits on cores and memory (D-124, D-128). The version of SQLite used is stated with the result; the one named in [the facts of the products](../../spec/3-components/c1-kernel/README.md#product-facts-checked-for-part-s3-13-nov-2026) is preferred.

## Result

### Stage 5.1 — the tools

Run on 20 Nov 2026. The tools are in [`../shared/`](../shared/README.md); every measure is a line of [`results/sheet.jsonl`](results/sheet.jsonl). Limited to 4 cores and 16 GB, as for Nusantara.

**The timer is proved by a test.** Two faults planted in it: the share rounded down instead of up, and the share read one sample too high. The second was caught at once; the first escaped, since every count in the test divided evenly. A count that does not divide was added (99% of 150 is the 149th sample), and both are caught.

**The wait for the disk** — 5,000 waits each (1,000 on the Windows folder; 2,000 natively), in ms:

| Where | Wait | p50 | p99 | p99.9 |
|---|---|---|---|---|
| **A Docker volume** — where the kernel's data will be | A record appended and made durable (256 B to 64 KiB alike) | **4.0** | **8.5 – 10.1** | 18 – 22 |
| | A SQLite commit, WAL, `synchronous=FULL` | 4.0 | 10.1 – 10.5 | 20 – 30 |
| | A SQLite commit, WAL, `synchronous=NORMAL` — no wait for the disk | 0.005 | 0.015 | 4.0 |
| Memory (tmpfs), no disk — a control | Any of the above | ≤ 0.03 | ≤ 0.05 | ≤ 0.12 |
| A Windows folder shared into Docker | A record made durable | 2.0 | 4.0 – 6.0 | 6 – 11 |
| **Windows itself, no Docker** — the SSD | A record made durable (`fsync`) | **2.0** | **4.1 – 4.6** | 7.6 – 9.4 |

Rare long waits on the volume: once in 5,000 a record took 298 ms, and once a commit 76 ms; every other wait within 31 ms.

**The control of the machine** — 4 threads, 60 seconds, two runs:

| Control | p50 | p99 | p99.99 | Longest |
|---|---|---|---|---|
| Threads that only read the clock: gaps over 20 µs | 0.035 ms | 0.28 – 0.42 ms | 2.4 – 6.2 ms | 10.7 – 11.4 ms |
| A fixed unit of work (about 6 µs) | 0.0059 ms | 0.0073 ms | 0.11 ms | 5.7 – 10.3 ms |

The threads were stopped by the machine about 1% of the time. As in [the gate for Rust](../Q-15-rust-gate/README.md#the-pauses): the machine alone stalls for 10 – 11 ms now and then.

Read by Claude:

- **The SSD meets the guess of 1 – 3 ms; the virtual machine doubles it.** Natively, a wait takes about 2 ms. Inside Docker, on a volume, about 4 ms — sharply at 4.0 ms, which looks like the tick of the virtual machine's clock, not the disk. Every number of writing in this step is stated against 4 ms, as D-128 asks.
- **What it means for the path of writing**, to be measured in stage 5.3: the kernel built in step 4 waits for the disk **three times** per group — the value store, the journal, and the index — about 12 ms here. A commit with `synchronous=NORMAL` does not wait at all. Which stores must wait is a question of the kernel's physical form, brought to Fareza when stage 5.3 meets it.
- **The machine's own floor**: 99 in 100 of a fixed unit of work lie within 1.25 times its usual time; the rare stalls of 10 ms belong to the machine, not to any program measured here.

### Stage 5.2 — the model and the data

Run on 20 Nov 2026. The model, the generator, and its judge are in [`../shared/insurer/`](../shared/README.md).

**The model** — one module, `insurer/policy@v1`: policies, the insured, claims, bills, payments; **a cap on the claims of a policy, read by every claim**; **a valuation** — the sum insured discounted over the months left, less the premiums still due — over terms of up to 480 months; the system's forms: two settings per policy and eight kinds of action. Proved before any measure (`tool/prove.py`):

| Judge | Result |
|---|---|
| The well-formed check of step 2 | 0 problems |
| The reference calculator, through the tools of step 4 | **All 20 examples as they state** — 11 compute, 4 accept and reject, 5 calls |
| The core of step 4, judged as in step 4 | The same answers, byte for byte; through storage and both fast paths, 0 differences |
| Three faults planted in the model (`MODEL_FAULT`) | **All caught** — after two examples were added: one claim reaching the cap exactly, one policy with no claim. Without them, a cap read as "below" and a sum of money with no unit would have passed |

**The file of actions** — 6.5 million actions, seed 1, 1.86 GB, fingerprint `bb0fa6ab…59cb` ([summary](results/insurer-6.5m.summary.json)), written in 4 minutes:

| Part | Actions | Content |
|---|---|---|
| Migration | 5,455,092 (84%) | The full history of 15,026 policies — 15 of them group policies — recorded over the weekend before the live part, valid times up to 30 years back |
| Live | 1,044,908, over 487 days | Bills 33.2%, payments 30.2%, claims 32.3%; 16,000 new policies; **backdated corrections 2.01%** — 71.3% within 30 days, 24.3% within a year, 4.3% beyond; 1,058 corrections of corrections; 145 retractions |
| Hard cases marked | | 304,343 claims on group policies, about 20,000 a policy, each read by its cap (**hot**); 691,428 actions on policies more than 20 years old (**long histories**) |

**The generator's judge** (`check.py`): every call fits the model, names entities that exist, and keeps the valid times of the rules; the mix follows the knobs — **PASS**. It caught one real fault of the generator on its first run — a claim dated before its policy began — and the four planted on purpose (`GEN_FAULT`).

Read by Claude:

- **The model was wrong twice; the reference was right both times.** (1) A sum of money over no members is a zero without a unit, so the claims of a policy with none could not be computed: the standard asks the author to write `+ 0 IDR` (`form/06` §2.8). (2) An example read "undo a wrong correction" as a retraction; by the format, a retraction leaves the claim with no amount, and restoring a value is a correction of the correction (D-76). The example was the fault: it was replaced by one of the decided meaning, and a real retraction — a date of birth entered by mistake — was added.
- **A fault of the stand-in of step 2 was found:** writing a document with the system's forms as the standard writes it, it dropped the modules the document uses. Fixed; every proof of step 2 holds, and the reference answers of step 4 are the same, byte for byte ([recorded there](../Q-15-module-format/README.md)). Two limits of the reference side met, and served without changing it: a compute example holds one question (so 5 examples became 11), and the stand-in does not follow "facts as in" for a call.
- **Assumptions of the data**, not decisions: each step of a claim counted as a claim of its own; a quarter of the claims asked for group policies, 18% reached, since group policies are younger; new business at 1.6% of actions doubles the policies over the live part, since no policy ends; redaction left out (S7).

### Stage 5.3 — the core, running on

Run on 20 – 21 Nov 2026, in about 9.5 hours of its day. The core is a copy of step 4's, in [`core/`](core/); step 4's own is kept as it was. After every change, step 4's judge was run on the copy: **PASS**, 0 cases differ, 9,928 fact stores through storage. The tools of the stage are in [`tool/`](tool/): `rung2.py` (the questions, the reference's answers, the comparison, the refusals foreseen), `slice.py` (a slice of the hard cases), `traps.py` (actions only one path of the gate refuses), `faults.sh` (the faults, one run each).

**What was added to the core** — the two-range cards kept per action on disk, in DuckDB beside the kernel; the kept values of the write gate kept as timelines per member and updated by the difference each action makes; and the judge's rungs 3 and 4 (`core judge`).

**The whole file filled through the path of writing** — 6.5 million actions in 66 minutes; 6,498,932 accepted, **1,068 refused, exactly those foreseen** (an overpaid payment); 9.5 GB in memory at the end, of it 2 GB the cache of SQLite; the store 11 GB (journal 5.3 GB, index 5.3 GB, cards 0.4 GB).

**The judge**

| Rung | Over | Result |
|---|---|---|
| 2. The reference calculator | 1,000 questions, 500 of them hard cases; 745 answered by kept values | **0 differ**; the refusals 1,068 foreseen, 1,068 by the core |
| 3. The fast paths against the slow path | All data: 23,820,956 pairs of entity and property, 95,349,740 questions of facts, 47,738,846 cards | **0 differ**, in 8 minutes |
| 4. Built again from the journal | Every fingerprint followed; 23,853,914 facts and 6,469,802 references rebuilt and set against those written | **0 differ**, in 4 minutes |

**The faults planted** — each run over a slice of the hard cases (158,103 actions: every action of the policies with 40 each of a corrected claim, a corrected payment, a change of cover, a retraction) and over 24 traps (5 to be refused). **All caught:**

| The fault | Caught by |
|---|---|
| A reference left out of what a rule reads; the readers of a fact dropped; the breakpoints of a pair dropped | The traps, run without kept values only |
| The table of references not written | Rung 4 |
| The last reference of an action dropped | The refusals; rung 2 (200 differ) |
| A retraction that does not discard | Rung 3 (164 differ); rung 2 (25 differ) |
| The difference of the first member lost | The refusals; the kept values set against a calculation from the facts |
| A count one too few | Rung 2 (229 differ) |
| The breakpoints of a total dropped | The traps, with kept values |
| A correction that keeps what it corrects | Rung 3 (759 differ) |
| The closing of a card skipped | Rung 3 (894 differ) |
| The keys of a member not checked again | The refusals |
| The cards kept with a group's facts both written and waiting | The guard on reading a fact twice; rung 3 |

Clean, every run: the slice — 9 of 9 refusals, rungs 3 and 4 at 0 differ; the traps — 5 of 5 refused, with kept values and without; the kept values set against a calculation from the facts at every question, on the traps and the first 30,000 actions of the slice — 0 differ.

**Two real faults found, and fixed:**

1. **The cards kept too early.** They were kept while a group's facts were both in storage and still waiting, so a property read then held a fact twice; the first full filling stopped at action 5,559,019. Fixed by the order; a guard stops the core if a fact is ever read twice, rung 3 counts a card kept twice, and a fault was planted to prove both.
2. **The heap corrupted when the program ends.** Step 4's column engine holds its connection to DuckDB in the thread's own storage; closed at the end of the thread, after DuckDB's own state of the thread was gone, it read freed memory (found by valgrind). After all data was stored, so no result was touched. Fixed by closing it before the program ends. Step 4's core holds the same pattern but does not meet it: it opens no file of cards. Valgrind still reports two uses of unset bytes inside DuckDB's own checkpoint — not corrupted memory, not fixed.

**The waits for the disk** — the kernel waits four times per group: the values (SQLite), the journal, the index (SQLite), the cards (DuckDB). With SQLite not waiting, two remain:

| Actions per group | All four wait | Two wait |
|---|---|---|
| 1 | 18 ms an action (5,000 actions) | 9.6 ms |
| 100 | 77 s per 200,000 actions | 62 s |

**Decided by Fareza (D-142):** in the prototype only the values and the journal wait; the index and the cards do not, and on start the core builds again from the journal what they lack. The recovery is built and tested first in stage 5.4.

Read by Claude:

- **A group policy slows as its claims grow** — 2,318 actions a second with 5,000 claims, 688 with 30,000 — and stays correct; a cost per member remains in the gate. Left to be measured in stage 5.4. The slowest single action of the filling took 2.1 s.
- **In this model, three paths of the gate are covered by others:** a reference dropped, the readers dropped, and the breakpoints of a pair dropped give the same answers, since the kept values let a rule read its own entity; only the traps without kept values show them. The judge is not blind to them, but the data alone would be.
- **Rung 2 needed the questions fixed twice**, both on the side of the questions: a payment asked about before its bill existed, and the form of a value of the reference. No expected result was changed.
