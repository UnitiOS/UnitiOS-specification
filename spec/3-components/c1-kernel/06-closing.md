# C1 — Kernel: Closing of the joint session on storage and speed

*In short:* how the joint session on storage and speed was closed — its three questions answered, its open risks each with a trigger, the numbers this specification leaves open.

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
| Nusantara's heavy report at two times, ≤ 10 seconds | 66 – 74 s; reachable only with summaries kept ready (D-148) | The load test of the whole system ([testing](../../../implementation/3-testing.md#speed-and-load)) |
| Writing one after another in little memory | 42 actions a second at 15 million in 2.5 GB, measured with a warm cache (D-150) | The same |
| The insurer's valuation, ≤ 1 hour | An estimate of about 1.4 – 5.8 hours (D-147) | The insurer's scale in full, before v1 is offered to a large organisation (D-124) |
| Stack B's reliability — replication and backup assembled by us; SQLite at the scale of terabytes, RocksDB in reserve | Designed on paper (D-153, D-154) | Its tests in implementation; if they fail, stack A (D-151) |

*(D-124)* **The insurer's scale is an estimate from a curve, not a proof.** Its full test, on a reference machine, is due **before v1 is offered to a large organisation**; if it misses, only the technology of storage is reopened — it sits behind the kernel's doors. The prototype's numbers are read with headroom: the read gate and reactions were not in it, and both add work per read and per write.

**Numbers not fixed by this specification** ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)): the limit "too costly" of the evaluator, in counts of work (D-102); when hot items are queued (D-97); what counts as cheap (D-102).

*For building* — the kernel's build sheet, when each part is built, and its tests: [C1 — for building](../../../implementation/components/c1-kernel.md).
