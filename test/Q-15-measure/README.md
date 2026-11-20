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
| 5.4 Nusantara's volume | About 6.5 million actions, on 4 cores and 16 GB: writing (p99, p50, actions a second), light and medium reads, the heavy report at two times, migration, rebuilding derived storage, kept values keeping up; backdated corrections at 0.5%, 2%, and 10% | 0.75 day |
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
