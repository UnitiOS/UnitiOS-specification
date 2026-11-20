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
