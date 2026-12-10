# C1 — Kernel: Closing of the joint session on storage and speed

*In short:* how the joint session on storage and speed was closed — its three questions answered, its open risks each with a trigger, the numbers left to implementation — and the kernel's build sheet.

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Closing

*(D-155)* The joint session on storage and speed (D-111) was closed by its part S9; what was left after measuring was decided on paper, without new code (D-149). Its hypotheses are settled in [physical form](05-physical-form.md#physical-form) — which were confirmed by measuring and which are tested in implementation; the changes it brought are in [doors](04-doors.md#doors) 1 and 3, and in [C3, what is kept ready](../c3-evaluator.md#what-is-kept-ready) — the evaluator a long-lived process per organisation, its kept values limited in memory and kept on disk past the limit (D-150).

*(D-125)* **The three questions of the session:**

| # | Question | Answer |
|---|---|---|
| 1 | Can the language and the technology be used? | **Yes.** Rust passed its gate (D-129); the module format (D-131), the small compiler (D-138), and the core (D-140) passed; the stack of v1 is decided (D-151) |
| 2 | Do the components already designed run together, with correct results? | **Yes.** The flow module → compiler → write gate → evaluator → kernel gave the reference's results byte for byte, every planted fault caught, run again from the start (D-140, D-145) |
| 3 | Is the speed reasonable against the targets? | **Mostly.** At Nusantara's volume every target met — two thin — except the heavy report, failed by computing, not storage (D-147, D-148); the insurer's scale an estimate (D-124). What falls short is an open risk with a trigger, below |

**Open risks, each with its trigger:**

| Risk | Where it stands | Trigger |
|---|---|---|
| Nusantara's heavy report at two times, ≤ 10 seconds | 66 – 74 s; reachable only with summaries kept ready (D-148) | The load test of the whole system ([§6](../../6-implementation.md#testing), stage 3) |
| Writing one after another in little memory | 42 actions a second at 15 million in 2.5 GB, measured with a warm cache (D-150) | The same |
| The insurer's valuation, ≤ 1 hour | An estimate of about 1.4 – 5.8 hours (D-147) | The insurer's scale in full, before v1 is offered to a large organisation (D-124) |
| Stack B's reliability — replication and backup assembled by us; SQLite at the scale of terabytes, RocksDB in reserve | Designed on paper (D-153, D-154) | Its tests in implementation; if they fail, stack A (D-151) |

*(D-124)* **The insurer's scale is an estimate from a curve, not a proof.** Its full test, on a reference machine, is due **before v1 is offered to a large organisation**; if it misses, only the technology of storage is reopened — it sits behind the kernel's doors. The prototype's numbers are read with headroom: the read gate and reactions were not in it, and both add work per read and per write.

**Numbers left to implementation**, set in the load test: the limit "too costly" of the evaluator, in counts of work (D-102); when hot items are queued (D-97); what counts as cheap (D-102).

**The minimal mechanical tests** are those of [§6](../../6-implementation.md#testing): the method of proof and the checks kept (D-135), the judge as a ladder (D-128). Nothing is added.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | Ten numbered doors, and finding an action by its request key: [its doors](04-doors.md#doors) (D-48). To the write gate (C4) — 1 add an action, or a group, under the order guard; 2, 5, 10; 7 does an attachment exist; 8 record a rejection. To the evaluator (C3) — 2 – 6 and 10; door 6 the stream of changes, C3 its one follower for meaning (D-109). To the module lifecycle (C10) — 2, installation facts (D-65); 9, managing kernels and the register of the number of values (D-46). To the read gate (C12) — 7 fetch a file and its holders, 8 read rejections, 10 (D-110, D-355). To the doors in (C6) and presentation (C13) — 7 store a file (D-194, D-354). To identity (C7) and operator procedures — 9. To export, once released by C12 — 6. To redaction and migration — 10 |
| **Doors it uses** | Not stated: the text names no call of the kernel to another component. The recorded time and the order number are given to it by C4 ([action and fact](03-content.md#action-and-fact)) |
| **What it keeps** | **Per organisation, in its folder** ([physical form](05-physical-form.md#physical-form), row 1): **the truth** — the journal in closed segments, each action chained to the one before, each record with its format's version; the value store, every value; the rejection records, a journal of their own; the attachments by fingerprint, each with its list of holders (D-306), orphan files removed after 24 hours (D-196); the register of the number of values (D-46); installations as ordinary facts. **Derived, rebuilt:** the per-entity index, the indexes by action, by outside identifier, and for search, in SQLite; the two-range cards, in DuckDB. **Held in the folder for others:** the local module store and the drafts (D-171), the record of releases (C12, D-179), the store of identity (C7, D-174, D-177), the notes "attempt started" of the doors out (C11, D-211). Only the truth is backed up — continuously, recovery to any position of the last 30 days, backups encrypted per organisation (D-219) |
| **Kinds of action or forms it owns** | **Forms:** the form of an action and of a fact (D-43); the standard's six fact kinds and seven value types, the rules that keep the record whole checked again (D-44); the four kinds of kernel (D-40); the format of the journal (D-153). **Kinds of action:** none of its own — the kernel knows no meaning (D-32); the birth action (D-41), redaction (D-55), and "restore the previous value" (D-76) pass the write gate; the base modules it rests on are listed in [relation to the model](03-content.md#relation-to-the-model) |
| **Codes of refusal** | `writing_closed`, with C4 (D-240) ([§4, the catalogue of codes](../../4-cross-cutting.md#the-catalogue-of-codes)). The kernel's own refusals — the order guard, a rule of form found again — are errors to C4, never rejection records (D-44, D-48); a code for them: not stated. `redacted` is a mark of a value, not a code (§4) |
| **Stages** ([§6](../../6-implementation.md#stages)) | **1** — the kernel: the journal, the value store, two times, corrections (D-322); the birth of a main kernel at founding, and the bare birth of an example kernel ([what stage 1 takes from later stages](../../6-implementation.md#what-stage-1-takes-from-later-stages), D-350). **6** — scenario kernels. **8** — the tests of reliability, the load test at Nusantara's size, many organisations on one server, export and relocation verified, erasure and retention. Per door: fetching a file for C12 from **1**, reading rejections for C12 from **3**, storing the file of a document issued from **7** (D-354); the other doors, test kernels, and destruction: not stated |
| **Tests** | The standard's conformance examples on reading facts and the system's own cases beyond them ([reading at two times](03-content.md#reading-at-two-times)); the tests named per row of [physical form](05-physical-form.md#physical-form) and for [the standby](05-physical-form.md#replication-and-the-standby-machine); the four needs of reading and the paths kept as design, in the load test of the whole system ([§6](../../6-implementation.md#testing), stage 3); the triggers of the open risks above; the minimal mechanical tests of §6 (D-128, D-135) |
