# Q-15 — Measuring

| | |
|---|---|
| **Question** | Q-05 and Q-15 ([C1](../../spec/3-components/c1-kernel/README.md#open), [§5](../../spec/5-technology.md#open)), the session's third question (D-125): is the speed of the core reasonable against [the targets](../../spec/6-targets-and-conformance.md#targets-and-failure-criteria) — met at Nusantara's volume on this machine, and estimated for the insurer from a curve? |
| **Serves** | The joint session on storage and speed, step 5 of its [six steps](../../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing): parts S5 and S6 of [its plan](../../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing), as narrowed by D-124 and D-125 (D-141) |
| **Time limit** | **4 working days** *(D-141; was 2)*, in six stages below. The brake falls at 6 days |
| **Date** | Specified 20 Nov 2026; closed 24 Nov 2026 (D-145); step 6's try run and closed 24 Nov 2026 (D-147) |
| **Failure criterion** | Below (D-141) |

## What is measured

The core passed in [step 4](../Q-15-core/README.md) — module → small compiler → write gate → evaluator → kernel on stack B — on **the bench of D-128**: one model shaped like the insurer, a generator writing one file of actions from a fixed seed, the judge's ladder, and three measuring tools. Shared tools — the generator, the load player, the timer — are kept in the session's shared folder, created with its first tool, as [the session's rules](../README.md#the-joint-session-on-storage-and-speed) ask.

**In six stages** (D-141), each with a short report to Fareza; when all is green the next starts, when anything is red work stops and the question is brought to Fareza:

| Stage | Content | Budget |
|---|---|---|
| 5.1 The tools | The speed of the disk measured first — one wait for the disk, guessed at 1 – 3 ms (D-128); a control of the machine (D-130); the timer (99 of 100 requests under what) and a sheet of results per run | 0.25 day |
| 5.2 The model and the data | Modules shaped like the insurer — policies thirty years old, a cap read by every claim, a valuation — using the system's forms too; their examples proved by the reference first. The generator: one file of actions, a fixed seed, the [reference loads](../../spec/6-targets-and-conformance.md#reference-loads) as knobs, backdated corrections 2% of actions (70% within 30 days, 25% within a year, 5% beyond), hard cases marked | 1 day |
| 5.3 The core, running on | Filled through the path of writing, the cards and the kept values updated per action; the judge on the synthetic data: the Python calculator on about 1,000 questions, half of them hard cases (rung 2); the fast paths against the slow path over all data (rung 3); a replay in order (rung 4); faults planted for this stage | 1 day |
| 5.4 Nusantara's volume | *D-142:* first, the recovery of the index and the cards from the journal on start, built and tested by stopping the process in the middle of writing. About 6.5 million actions, on 4 cores and 16 GB: writing (p99, p50, actions a second), light and medium reads, the heavy report at two times, migration, rebuilding derived storage, kept values keeping up; backdated corrections at 0.5%, 2%, and 10% | 0.75 day |
| 5.5 The curve | 15 and 30 million actions, memory limited so that the data stays about ten times the memory; the rates at several levels of filling, and from 1 to 10 cores; the insurer estimated — the valuation from a slice of 30,000 policies, the bulk mode of migration, 200 actions a second | 0.75 day |
| 5.6 Closing | Everything run again from the start; the result written | 0.25 day |

**Within the limits of the bench** (D-124): this machine only; at most 3 hours per process — filling stops and goes on later, and filled data is used again.

## Failure criterion

*(D-141)*

- **Correctness, as in step 4:** one result different from the reference calculator, from the slow path, or from a replay is a failure; a fault planted on purpose and not caught is a failure. An expected result is never changed only to agree; every difference is classed and brought to Fareza.
- **Speed: the ten [failure criteria of §6](../../spec/6-targets-and-conformance.md#targets-and-failure-criteria)**, as far as this machine can measure them, with their three outcomes — **met**; **missed**, at most 3 times slower than the target, tuned, no decision reopened; **failed**, a named decision reopened. Not measured here: reading rights in two layers, which wait for the read gate (D-134). The targets for reading count as met only after the read gate is designed (D-134).
- **The insurer's numbers are estimates from the curve** (D-124), never a failure of this step: a target the curve says may be missed is written down as an open risk.
- **Room to spare** (D-124, made a number by D-141): a target met with less than **twice** the room — the time measured more than half the target — is marked **thin**. Not a failure; brought to step 6.
- **Not built within the brake.**

**In every stage**, as in step 4 (D-139): no step back; faults planted per stage; a stage past 1.5 times its budget stops and is brought to Fareza.

## Where it runs

On the one machine of the session, on Linux in Docker, with limits on cores and memory (D-124, D-128). The version of SQLite used is stated with the result; the one named in [the facts of the products](../../implementation/components/c1-kernel.md#product-facts-checked-for-part-s3-13-nov-2026) is preferred.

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

### Stage 5.4 — Nusantara's volume

Run on 21 – 22 Nov 2026, in about 8 hours — past its budget of 0.75 day, within the brake. On 4 cores and 16 GB (the container's limits), SQLite 3.54.1. After every change to the core, step 4's judge was run on it: **PASS**, 0 cases differ. The tools of the stage are in [`tool/`](tool/): `recovery.sh` (the stops and the faults of the recovery), `latency.py` (the time of writing, from a filling's own record of every action), `reads.py` (the reads: chosen from a fixed seed, then summed), `stage54.sh` (the measures, one after another). The sheet of results is [`results/sheet.jsonl`](results/sheet.jsonl).

**The recovery first (D-142)** — on start, the core puts right what a stop in the middle of writing left: a record cut short at the end of the journal dropped, the records the index lacks built into it from the journal, the values no fact names dropped, and the cards built again from the index as far as they lack. A filling keeps where it came, before and after each group, and on start takes back what the journal does not hold. Each test is set against a filling never stopped, over the slice of the hard cases (158,103 actions):

| Test | Result |
|---|---|
| Stopped on purpose at each of four points of writing a group — after the values, half a record of the journal written, after the journal, after the index — then started again | The journal the same, byte for byte; the same 9 refusals; rungs 3 and 4 at **0 differ** |
| Killed six times at random | The same |
| The index and the cards cut back to action 50,000, then started again | The same |
| The index and the cards dropped, built again from the journal | The same; 23 s |
| A second process started on the same store | Refused |

**The faults planted** — five, **all caught:** a record cut short kept (the start stops, the record unreadable); the references not built again (rung 4, 200 differ); the cards not built again (rung 3, 611,397 differ); the place of the filling not taken back (the refusals differ); the lock of the store skipped (the test of two processes).

**A real fault found, and fixed:** the kernel did not keep a second process from writing to the same store; only DuckDB's own lock on the cards refused it, and too late. Found when a test killed the shell around the core instead of the core. The kernel now holds a lock of its own while the store is open.

**The measures**, on the whole file of 6.5 million actions. Writing one action at a time — a group of one, the values and the journal waiting for the disk — is measured over the first 100,000 live actions, each time on a copy of the migrated store, with backdated corrections at three levels (the generator's `--corrections`):

| Path | Measured | Target (§6) | Outcome |
|---|---|---|---|
| Correctness | Rungs 3 and 4 over the whole store: **0 differ**; again after derived storage was built again: **0 differ**. The reads: kept values set against a calculation from the facts, 0 differ | 0 | Met |
| Writing one action, corrections 0.5% / 2% / 10% | p99 **66 / 61 / 66 ms**; p50 11 / 10 / 11 ms | p99 ≤ 200 ms, p50 ≤ 50 ms | Met |
| Writing, as fast as one after another | **68 / 70 / 65 actions a second** | Failed below about 55 | Met, **thin** |
| Writing on a hot item | p99 59 – 68 ms | p99 ≤ 1 s | Met |
| Writing, growth | p99 about the same at 0.5% and at 10% backdated; a backdated correction p99 71 – 79 ms against 61 – 66 ms for all; a long history p99 75 – 82 ms | Not slower with the data or the history | Met |
| Kept values keeping up | Built 16 – 18% of the time of writing; the difference and applying it 0.1% | Not most of the time | Met |
| A light read (8,536) | p99 **30 ms**; p50 0.2 ms; of them the claims of a policy p99 45 ms | p99 ≤ 50 ms | Met, **thin**; counts only after the read gate (D-134) |
| A medium read (1,464) | p99 **30 ms** | p99 ≤ 300 ms | Met; counts only after the read gate |
| Migration | 5,455,092 actions in 41 minutes: **2,200 a second**; 915 refused | ≥ 40 a second | Met |
| Rebuilding derived storage | The index and the cards dropped and built again from the journal: **19 minutes** | ≤ 1 hour | Met |
| **Nusantara's heavy report at two times** | **About 78 s after tuning** (about 1,000 s before) | ≤ 10 s; failed above 60 s | **Failed** |

Of the time of writing one action, 77 – 79% is writing the group — mostly the two waits for the disk — and of it the cards 15 – 17%; the gate's check 19 – 20%, most of it building the kept values. In groups of 100 the rest of the file was written at 755 actions a second.

**The heavy report** — the valuation and the claims of every one of 31,022 policies at the end of 2024, as known now and as known at mid-2024, the process started fresh. As first built, it asked each policy alone, and each of its bills and claims alone: about 4 queries for every member, so 230 – 270 s for one property at one time. **Tuned**, with no decision reopened: who refers to a policy is read in bulk, one query per property for all its members; the policies are shared among 4 threads, the cores of Nusantara's machine, each with its own reading connection; a small index lists the entities by their type. The answers are the same as before tuning and with one thread or four, by a fingerprint of all of them:

| The report: valuation and claims, 31,022 policies | Time |
|---|---|
| Before tuning, one property at one time | 230 – 270 s |
| As known at mid-2024, started fresh | 37.5 s |
| As known now, started fresh | 47.5 s; then at mid-2024, 26.4 s more |
| The policies listed | 3.8 – 4.6 s |
| **At two times, started fresh, with the listing** | **about 78 s** |
| One time with every fact already in memory | 9 – 12 s |
| One thread instead of four, at mid-2024 | 143.6 s |

Tuning cannot reach the target: with every fact already in memory, one time still takes 9 – 12 s on 4 cores — the evaluator computes each policy over each of its members — and reading the facts from the disk adds 25 – 40 s. By §6, criterion 5, what is reopened first is **the analytical copy (a columnar form), and who computes — the evaluator in memory, or rules translated for the database**.

**Decided by Fareza (D-143):** the heavy report is recorded as failed after tuning; reopening the analytical copy and who computes is brought to the closing of the joint session, not done in this step; step 5 goes on to stage 5.5, whose estimate of the insurer's valuation runs on the same tuned path.

Read by Claude:

- **The slowest actions.** A few took 1 – 7 s, most of them the first after the start, with the caches empty; on a hot item, 1 in 1,000 took more than 1 s. The longest time cannot be judged on this machine (D-130); noted.
- **A group policy is still slow to read** — two reads of one, 0.27 s and 0.98 s, above the light read's failure line of 250 ms, too few to move its p99. The cost per member in the gate, noted in stage 5.3, shows in reading too.
- **The caches have fixed limits.** With one thread the report overflows them and its second run is slower than its first (391 s); with four, each holds its share. Their size is still a number, not a rule.
- **"Who read what" is not kept between runs.** The write gate's list of what each result read lives in memory only, so after a start a later action does not check again what was read before it. In this data the journal came out the same, byte for byte, since other paths cover it; in general it is a hole. It belongs to the evaluator.

### Stage 5.5 — the curve

Run on 22 – 23 Nov 2026, in about 7.6 hours of work — past its budget of 0.75 day, within the brake. SQLite 3.54.1. The tool of the stage is [`tool/stage55.sh`](tool/stage55.sh): the filling in processes of at most 6 million lines, then each measure in its own container with its own limits. The reads are [`reads/questions-15m.jsonl`](reads/questions-15m.jsonl) (and `-30m`, chosen but not run). The lines of the stage in [`results/sheet.jsonl`](results/sheet.jsonl) are those of the run "5.5 15m".

**The data.** The generator wrote two files from the same seed: **15 million** actions (12,591,711 of migration, 71,538 policies, 34 group policies; 4.3 GB) and **30 million** (25,095,302 of migration, 144,447 policies, 69 group policies; 8.6 GB). The generator's judge passed on both. **Only 15 million was measured** (D-144): the two fillings side by side ran the machine short of memory, and the 30 million could not be finished within the brake. Its store is kept, filled to about 13.2 million actions.

**The limits.** The 15 million store is about 25 GB; the measures run in **2.5 GB of memory** — the data about ten times the memory — on 4 cores unless said. The filling itself is not a measure: 4 cores and 16 GB.

> **Found in stage 5.6:** the limit of memory did not hold for the store. Its filling, in 16 GB, left the store in the cache of the virtual machine, outside the 2.5 GB of each measure, which read it from there. **The numbers of 15 million below were measured with a warm cache.** With the cache empty the report is about 16 times slower and the valuation slice about 30 times — see [stage 5.6](#stage-56--closing).

| Path | Measured at 15 million, 2.5 GB | At 6.5 million, 16 GB (stage 5.4) | Target (§6) |
|---|---|---|---|
| Correctness | The heavy report: the same answers on 1, 2 and 4 cores, by a fingerprint of all of them; step 4's judge **PASS** after every change to the core | — | 0 |
| Writing one action, the first 100,000 live actions | p99 **118 ms**; p50 13 ms; a long history p99 177 ms; a backdated correction p99 90 ms | p99 61 – 66 ms; p50 10 – 11 ms | p99 ≤ 200 ms, p50 ≤ 50 ms |
| Writing, as fast as one after another | **42 actions a second** — 52 at first, 30 at the end | 68 – 70 | Failed below about 55 |
| The parts of the time of writing | The gate's check **47%**, most of it building the kept values (42%); the group written 51% | Check 19 – 20%; the group 77 – 79% | Kept values not most of the time |
| A light read (8,540) | p99 **37 ms**; p50 0.3 ms | p99 30 ms | p99 ≤ 50 ms; flat as data grows |
| A medium read (1,460) | p99 **33 ms** | p99 30 ms | p99 ≤ 300 ms |
| A group policy read (3) | 0.54 – 0.60 s | 0.27 – 0.98 s | — |
| Writing in groups of 100, 16 GB | 550 – 600 actions a second | 755 | The insurer: ≥ 200 a second |
| **The heavy report at two times, 71,538 policies, 4 cores** | **About 220 s** (121 s as known now, 96 s as known at mid-2024, each started fresh) | About 78 s, 31,022 policies | Nusantara: ≤ 10 s, failed above 60 s |

**The rates as the store fills** — migration in the bulk mode, two fillings side by side, each on 4 cores and 16 GB, in actions a second:

| Filled | 0 – 2 M | 2 – 4 M | 4 – 6 M | 6 – 8 M | 8 – 10 M | 10 – 12 M | 12 – 14 M |
|---|---|---|---|---|---|---|---|
| 15 million file | 2,028 | 1,920 | 1,847 | 2,014 | 1,863 | 1,883 | 1,194 (the end of its migration) |
| 30 million file | 2,028 | 1,925 | 1,850 | 2,015 | 1,864 | 1,885 | 2,244 |

**The heavy report on 1 to 10 cores** — valuation and claims of every policy, each time in a process started fresh, 2.5 GB, without swap:

| Cores | 1 | 2 | 4 | 10 |
|---|---|---|---|---|
| As known now | 428 s | 211 s | 121 s | **Ran out of memory** |
| As known at mid-2024 | 340 s | 174 s | 96 s | **Ran out of memory** |

**The insurer, estimated** (D-124: estimates from the curve, never a failure of this step; a target the curve says may be missed is an open risk):

| Target (§6) | Estimate | Outcome |
|---|---|---|
| The valuation of all 3 million policies at a past time ≤ 1 hour | A slice of the first 30,000 policies, at mid-2024, started fresh: 47.7 s on 4 cores, 40.6 s on 10; times 100: **about 80 and 68 minutes** — growth with the policies assumed even, in 2.5 GB, not on the insurer's machine (32 cores, 256 GB) | **May be missed: an open risk**; below the failure line of 4 hours |
| Migration ≥ 1,000 actions a second in the bulk mode | 1,850 – 2,030 a second up to 12 million actions, flat as the store fills | Met |
| ≥ 200 actions a second sustained | Writing in groups of 100: 550 – 600 a second at 15 million (16 GB) | Met, at 16 GB; one at a time in 2.5 GB, 42 a second |

**The core of the measure, changed for the report only** — the write path untouched; step 4's judge **PASS** after each change:

1. **The policies listed without every entity's name held.** The listing kept the names of all typed entities, 2.4 GB at 15 million; now only the policies: 0.3 GB, 1.6 s instead of 21 s.
2. **A limit on the kept timelines in the report** (`CORE_CACHE_KEPT`). The kept values of the latest time stayed in memory without a limit — about 0.9 GB for 8,000 policies on one thread. Past the limit they are dropped and built again from the facts. The answers are the same with and without the limit.
3. **A cache overflowing drops the groups read with it.** A thread's facts were dropped from its cache while it still held which groups it had read, so their members were read one by one: 5.6 million reads of single facts per thread, and the report slower on more cores (2,215 s on 4). Now 59,000, and 96 s.
4. **Each time asked once, the process started fresh** (`CORE_NO_WARM`), and in the containers of the report no swap, so memory run out stops the process instead of stalling it.

**The faults planted** — three, **all caught:** the policies listed in the order of their names (the fingerprint differs); a cache overflowing without dropping who refers to whom (single reads 105,000 instead of 59,000, and slower); a kept timeline given a share it does not have (the fingerprint differs, one answer missing). Two faults first planted — the listing taking a policy twice, and the groups not dropped — changed nothing: no policy in the data is typed twice, and the second path already covers the first. They were replaced.

**Decided by Fareza (D-144):** stage 5.5 measures 15 million only; the 30 million is not run, its store kept. The results are recorded as they are; writing one after another in a tenth of the memory and the insurer's valuation are brought to the closing of the joint session with the heavy report (D-143), not tried in this step; step 5 goes on to stage 5.6.

Read by Claude:

- **One root under the three that fall short.** The kept values and the evaluator's work live in memory without a limit. In writing, the process reached the 2.5 GB of its container by the 20,000th action, and writing slowed from the 50,000th. In writing one at a time swap was still allowed, so part of the slowing may be swap.
- **On 10 cores the whole report does not fit in 2.5 GB;** the slice of 30,000 does. Each thread holds its own caches and its own connection.
- **The heavy report scales with the cores** — 2.0 times on 2, 3.5 times on 4 — and is about 2.8 times slower at 2.3 times the policies than at 6.5 million, in a sixth of the memory.
- **A group policy is still slow to read**, as in stage 5.4.
- **Writing at 15 million is set against 6.5 million with two things changed at once,** the data and the memory; the growth of writing alone is not separated here.

### Stage 5.6 — closing

Run on 23 – 24 Nov 2026, in about 8.5 hours of work — past its budget of 0.25 day. Scope set by Fareza: correctness run again from the start, Nusantara's measures run again on the final core; the 15 million store not filled again, but used again for its report and its faults. The tool of the stage is [`tool/stage56.sh`](tool/stage56.sh), one step at a time; the lines of the stage in [`results/sheet.jsonl`](results/sheet.jsonl) are those of the runs "5.6 …".

**From the start.** Step 4's reference and the bench's model made again: the same as committed; the model proved by the reference, its three faults caught. The three files of 6.5 million actions, the slice and the traps written again: **the same, byte for byte**; the generator's judge PASS, its four faults caught. The core built again from an empty target: **the same bytes as the last core of stage 5.5**. The disk: one wait p50 4.0 ms, p99 6.1 – 7.1 ms; the control of the machine as in stage 5.1.

**Correctness — all green:**

| Check | Result |
|---|---|
| Step 4's judge on the final core | **PASS**, 0 cases differ; **42 of 42** faults caught |
| Rung 2, on the store filled by migration and then live writing (stage 5.3's was filled in one go) | **0 differ** of 1,000; 1,068 refusals, exactly those foreseen; the answers the same as committed, the times aside |
| Rungs 3 and 4 over the whole store | **0 differ**; again after derived storage was built again: 0 differ |
| The faults of stage 5.3, over the slice and the traps | All caught, each by the same rung and with the same count as in stage 5.3; the clean runs at 0 |
| The recovery of stage 5.4 | The journal and the refusals the same after every stop; rungs 3 and 4 at 0; a second process refused; **its five faults caught** |
| The report at 15 million | The fingerprints the same as stage 5.5's; **its three faults caught** (the fingerprint 03fe29419b53041b; single reads 67,000 – 158,000 a thread against about 59,000; one answer missing) |

**Nusantara's measures on the final core** — 4 cores, 16 GB:

| Path | Stage 5.6 | Stage 5.4 |
|---|---|---|
| Migration | 5,455,092 actions in 41.6 minutes; 915 refused | 41 minutes; 915 |
| Writing one action, corrections 0.5% / 2% / 10%, p99 | 68 / 69 / 82 ms; **the 10% again, alone: 65 ms** | 66 / 61 / 66 ms |
| Writing, as fast as one after another | 66 / 66 / 58 actions a second; the 10% again: 65 | 68 / 70 / 65 |
| A light read / a medium read, p99 | 32 / 32 ms | 30 / 30 ms |
| Rebuilding derived storage | 20.6 minutes | 19 minutes |
| The heavy report, each time started fresh | 50.9 s now; 37.7 s at mid-2024; one thread 144.9 s | 47.5 s; 37.5 s; 143.6 s |
| The heavy report, both times in one process | **117 s** | about 78 s |

The work of writing was the same as stage 5.4's to the last count — the same facts and pairs loaded, the same caches — so the slower first run at 10% is the machine: run again alone, it is 65 ms. Both times in one process cannot be repeated: on the final core the second time no longer gains from the facts the first read (cold 64 – 66 s each, warm 10 – 11 s). Stage 5.4's core cannot read the store any more (no answers), so the cause is not separated. Each time alone is as in stage 5.4. The heavy report fails as before (D-143).

**The cache at 15 million.** Opening the 15 million store took 150 – 420 s, against 1.2 s in stage 5.5, and listing the policies 16 s, against 1.5 s, with the same store and the same core. On this machine the cache of a file read in a container with no limit stays for the next container (2 GB read again at 8.1 GB/s, against 63.5 MB/s from the disk); a single read of the index from the disk takes about 1 ms. In stage 5.5 the store was measured after its filling in 16 GB, so it was read mostly from that cache — outside the 2.5 GB. **With the cache empty first** (as known at mid-2024, 2.5 GB, as in stage 5.5):

| Measure | Cache empty | Stage 5.5 (warm) |
|---|---|---|
| The report, reserve and claims of 71,538 policies, 4 cores | **1,481 – 1,643 s** | 96 s |
| The valuation of a slice of 30,000 policies, 4 cores | **1,434 s** | 47.7 s |
| The same slice, 10 cores | **1,131 s** | 40.6 s |

The answers are the same, by the fingerprints. By stage 5.5's method — the slice times 100 — the insurer's valuation of 3 million policies would take **about 31 – 40 hours**, against the failure line of 4 hours. The method is shaky with the cache empty: the whole report of 71,538 policies took about as long as the slice of 30,000.

**Two faults of the closing's own script, found and fixed;** no result changed: rung 2 was first asked over the reference's cases (70 MB of examples), not the model's, and loaded them for an hour before it was stopped; and its refusals were first set against the store's alone, without the 915 of the migration.

**Decided by Fareza (D-145):** step 5 is closed. The results are recorded as they are; the numbers of 15 million in stage 5.5 stand as measured with a warm cache. The insurer's valuation stays an open risk (D-124), as a range — about 68 – 80 minutes with a warm cache to about 31 – 40 hours with the cache empty on this machine's disk, the bad end above the failure line of 4 hours. The heavy report, writing one after another in little memory, and the insurer's valuation go to step 6, deciding (D-143, D-144).

Read by Claude:

- **The heavy report and the insurer's valuation are read from the disk.** With the cache empty, most of their time is reading, not computing: in stage 5.4 one time took 9 – 12 s with every fact in memory.
- **Writing and the reads at 15 million in 2.5 GB** (stage 5.5) were measured with the same warm cache, and are not measured again here.

## Step 6 — the heavy report through the cards

*(D-146)* A short try within step 6 of the joint session, specified on 24 Nov 2026 before it runs.

**Why.** Step 5's heavy report read the facts one entity at a time from the per-entity index — the path of the light reads. The analytical copy designed for heavy reports ([C1, path 3](../../spec/3-components/c1-kernel/05-physical-form.md#physical-form), D-117) — the two-range cards in DuckDB, filtered by range, handed sorted per entity, computed by the evaluator in batches — was written for every action and proved by rung 3, but never read for speed. The failure of D-143 judges the first path, not the design.

| | |
|---|---|
| **What changes** | Only the report's path: the cards of many policies and their members read at once, filtered by valid at *T* and known at *R*, sorted per entity, computed by the evaluator in batches over threads. The path of writing untouched; rules computed by the evaluator, none translated into SQL |
| **Correct** | The fingerprints of the answers equal those of the present path; step 4's judge PASS; rung 3 at 0 differ. One answer different is a failure |
| **Measured** | (1) Nusantara's heavy report at two times, 4 cores, 16 GB, the cache empty and then warm. (2) The valuation slice of 30,000 policies at 15 million, 2.5 GB, 4 and 10 cores, the cache empty and warm |
| **Outcome, Nusantara** | ≤ 10 s **met**; ≤ 30 s **missed** — tuned, nothing reopened; > 60 s **failed** — then who computes is reopened (criterion 5) |
| **The insurer** | An estimate still (D-124): its range updated, set against 1 hour and the failure line of 4 hours |
| **Faults planted** | Two or three — among them a range filter one off, and a closed card still read — each must be caught |
| **Budget** | **1.5 days; the brake at 2.25** — past it, decided with the numbers at hand |


### The result of the try

Run on 24 Nov 2026, in about 1.5 days of work — within its budget. The code is [`core/src/cardreport.rs`](core/src/cardreport.rs) with its hooks in [`core/src/live.rs`](core/src/live.rs); the tool is [`tool/step6.sh`](tool/step6.sh); the logs are in `data/step6/`.

**What was built.** The cards of step 5 hold only the number of a fact, so the facts' contents and who refers to whom were copied into DuckDB beside them once, from the index, as derived storage (`core cards-build`); the path of writing was not changed, and keeping the copy as actions are written is not measured. The report (`core report-cards`), per *R*: the members of every policy — the entities whose `policy` fact in force names it — then the cards in force at (*T*, *R*) of the policies and their members, with their contents, written into a work file beside the store, ordered by policy; threads take batches of policies from it and compute them with the evaluator. The properties handed are those the evaluator asked for in a first batch handed whole; any other would be read from the index and counted — none was.

| The copy beside the cards | Facts | References | Built in | The file of the cards |
|---|---|---|---|---|
| Nusantara, 6.5 million actions | 23,853,914 | 6,469,802 | 77 s | 384 MB → 903 MB |
| 15 million actions | 55,075,989 | 14,930,585 | 183 s | 893 MB → 1,952 MB |

**Correct.** On the final core:

| Check | Result |
|---|---|
| The fingerprints | Nusantara now a95922783c38d6bc, mid-2024 c4d3c0f183f48e88; the slice at 15 million e1111048054eeaa0 — **all the same as the present path's**, cold and warm, on 4 and 10 cores |
| Step 4's judge | PASS, 0 cases differ |
| Rungs 3 and 4 on Nusantara's store | 0 differ |
| Fault 66: the valid range read one too far | Caught as known now (25 answers not computable); as known at mid-2024 the answers were the same |
| Fault 67: a card closed in knowledge still read | Caught at both times (14,487 and 5,303 answers not computable) |
| Fault 68: a member of a policy lost | Caught at both times (other fingerprints; which member is lost differs from run to run) |

**Nusantara's report, 4 cores, 16 GB** — 31,022 policies, reserve and claims:

| | Now | Mid-2024 |
|---|---|---|
| The present path, each time started fresh (stage 5.6) | 50.9 s | 37.7 s |
| The cards, the cache emptied | 66.4 s | 70.2 s |
| The cards, warm | 68.3 s | 73.9 s |
| Of it, the cards handed by DuckDB | 15.0 – 15.3 s, 12.2 million cards | 17.6 – 20.4 s, 11.3 million cards |

Per thread over both times, about 21 s reading and arranging the batches and **about 52 s computing**, of which about 11 s making the facts from their contents. **The outcome: failed** (> 60 s). The time is the evaluator's, about 26 s a time a thread over about 130 members a policy (4.0 million members now, 3.7 million at mid-2024) — not storage's.

**The valuation slice at 15 million, 2.5 GB** — 30,000 policies, reserve, as known at mid-2024; DuckDB given 1.6 GB while it hands the cards and 256 MB while the threads compute:

| | 4 cores | 10 cores |
|---|---|---|
| The present path (stage 5.6) | 1,481 – 1,643 s cold; 96 s warm | — |
| The cards, the cache emptied | 71.3 s | 58.2 s |
| The cards, warm, twice | 165.6 s; 100.4 s | 132.6 s; 49.8 s |
| Of it, the threads reading and computing | about 38 s | about 20 s |

The cache no longer decides. What varies is one step: DuckDB joining the 13.9 million cards in force with their contents and ordering them, **26 – 168 s over nine runs** with the same settings. Settings tried: with 1 GB it was 66 – 116 s; with 1.4 – 1.6 GB, 24 – 168 s; writing the disk back between runs was not the cause. The cause was not found within the budget; the likeliest is DuckDB and the cache of the 2 GB file sharing 2.5 GB.

**The insurer**, an estimate (D-124) by stage 5.5's method — the slice times 100: **about 1.4 – 5.8 hours**, against about 31 – 40 hours with the cache empty on the present path; the target is 1 hour and the failure line 4 hours. The worst end is a run whose join took 168 s.

**Decided by Fareza (D-147):** the try is closed as measured. Nusantara's heavy report failed criterion 5, and the cause is computing, not storage: **who computes is reopened** (criterion 5) as the next decision of step 6. The path through the cards is kept as the path of heavy reports and the valuation. The insurer's valuation stays an open risk (D-124), its range now about 1.4 – 5.8 hours.

**Read by Claude** (not decided):

- The cards did what they were designed for: reading at two times became a range filter, the same answers, and the empty cache stopped mattering — the insurer's range moved from tens of hours to hours.
- Nusantara's ≤ 10 s cannot be reached by reading: computing alone took about 26 s a time a thread on 4 cores.
- About 5,000 pairs a thread at Nusantara were still read from the index although no reading fell back from the cards; not traced.
- The copy beside the cards and the work file of each report are costs on disk not counted in D-117's design; keeping the copy as actions are written is not measured.

**Decided by Fareza (D-148):** who computes is answered without a further try — the evaluator in memory, alone; rules are not translated. Making the evaluator faster is work for implementation; reports asked again and again use summaries kept ready. Nusantara's heavy report stays failed here, an open risk measured again in the load test of the whole system ([§6](../../implementation/3-testing.md#the-method), stage 3). No more code is written in this session (D-149).

**Decided by Fareza (D-150):** writing one after another in little memory (stage 5.5: 42 actions a second, building kept values 42% of the time) is answered by a direction, not a try — kept values get a limit of memory and, past it, are kept on disk as derived storage and read back, not built again from the facts. Tested in implementation; at the insurer's scale an open risk (D-124). The numbers of stage 5.5 were measured with a warm cache (stage 5.6); with the cache empty writing may be slower.
