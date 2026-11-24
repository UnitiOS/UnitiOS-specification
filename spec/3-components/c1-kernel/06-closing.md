# C1 — Kernel: Closing of the joint session on storage and speed

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Closing

*(D-155)* Part S9 of the joint session on storage and speed ([its plan](README.md#plan-of-the-joint-session-on-storage-and-speed), D-111), closed on 24 Nov 2026. The rest of the session was decided on paper, without new code (D-149), within its budget of about 3 days; the session took about 20 working days in all.

**The three questions of the session** (D-125):

| # | Question | Answer |
|---|---|---|
| 1 | Can the language and the technology be used? | **Yes.** Rust passed its gate (D-129); the module format (D-131), the small compiler (D-138), and the core (D-140) passed; the stack of v1 is decided (D-151) |
| 2 | Do the components already designed run together, with correct results? | **Yes.** The flow module → compiler → write gate → evaluator → kernel gave the reference's results byte for byte, every planted fault caught, run again from the start (D-140, D-145) |
| 3 | Is the speed reasonable against the targets? | **Mostly.** At Nusantara's volume every target met — two thin — except the heavy report, failed by computing, not storage (D-147, D-148); the insurer's scale an estimate (D-124). What falls short is an open risk with a trigger, below |

**The hypotheses of part S2** ([result of S2](README.md#result-of-part-s2--hypotheses-to-measure), D-117; [reading needs](README.md#reading-needs-added-after-s2), D-119):

| | Hypothesis | Where it stands |
|---|---|---|
| **Confirmed by measuring — now decided** | Path 1: a single writer per kernel, storing checked actions **in groups** | Measured (D-140 – D-145); only the values and the journal wait for the disk (D-142) |
| | Path 2: light and medium reads from kept values or **the per-entity index** | Met at Nusantara's volume and at 15 million (D-143, D-144); they count fully only after the read gate (D-134) |
| | Path 3: heavy reports through **the two-range cards**, computed by the evaluator in batches | The same answers, the cache no longer deciding (D-147); who computes: the evaluator alone (D-148) |
| | Path 5: migration **in bulk** | About 1,850 – 2,200 actions a second, flat as the store fills (D-144) |
| | Path 7: rebuilding derived storage **in bulk** | Nusantara's index and cards in 19 minutes ([stage 5.4](../../../test/Q-15-measure/README.md#stage-54--nusantaras-volume)) |
| | Path 8: **the journal and the value store** as the truth, the per-entity index following | Run in the core (D-140); its physical form decided (D-153) |
| **Not measured — kept as design, tested in implementation** | Path 4: the copy machine at most 5 seconds behind; a giant action holding other writers | [§6](../../6-implementation.md#testing), stage 3 |
| | Path 5: imports and real writing running together — the steps of migration stay an assumption (D-53) | The same |
| | Path 6: many organisations — sleep and wake, a noisy neighbour, the fixed cost per organisation | The same |
| | The four reading needs added after S2: work lists, reading one's own writes, search, indexes by action — decided by analysis (D-125) | The same |

**What changes, as agreed for the closing** ([result of S2](README.md#result-of-part-s2--hypotheses-to-measure)):

| Change | Where |
|---|---|
| Kernel door 1 accepts **a group of actions**, under the same order guard | [04 doors](04-doors.md#doors) |
| Kernel door 3 gains a variant: **several properties at once, sorted per entity**, served from the cards; the kernel filters and hands, the evaluator joins and computes — no door for computing inside the database (D-148) | [04 doors](04-doors.md#doors) |
| The evaluator is **a long-lived process per organisation**, its kept values limited in memory and kept on disk past the limit (D-150), with snapshots for sleep and recovery | [C3, what is kept ready](../c3-evaluator.md#what-is-kept-ready) |

**Questions answered:** Q-05, how the kernel stays fast as facts grow — by this session: kept values, the per-entity index, the cards, the evaluator in memory, and the risks below. Q-25, the speed target for the write gate and the kernel — the targets set (D-115) and met at Nusantara's volume, writing one after another thin. Q-16, what the PoC leaves — in [§5](../../5-technology.md#specification) (D-156).

**Open risks, each with its trigger:**

| Risk | Where it stands | Trigger |
|---|---|---|
| Nusantara's heavy report at two times, ≤ 10 seconds | 66 – 74 s; reachable only with summaries kept ready (D-148) | The load test of the whole system ([§6](../../6-implementation.md#testing), stage 3) |
| Writing one after another in little memory | 42 actions a second at 15 million in 2.5 GB, measured with a warm cache (D-150) | The same |
| The insurer's valuation, ≤ 1 hour | An estimate of about 1.4 – 5.8 hours (D-147) | The insurer's scale in full, before v1 is offered to a large organisation (D-124) |
| Stack B's reliability — replication and backup assembled by us; SQLite at the scale of terabytes | Designed on paper (D-153, D-154) | Its tests in implementation; if they fail, stack A (D-151) |

**Numbers left to implementation**, set in the load test: the limit "too costly" of the evaluator, in counts of work (D-102); when hot items are queued (D-97); what counts as cheap (D-102).

**The minimal mechanical tests** are those of [§6](../../6-implementation.md#testing): the method of proof and the checks kept (D-135), the judge as a ladder (D-128). Nothing is added.

**Next:** the paper test across the main paths — write, read, reaction (D-91).
