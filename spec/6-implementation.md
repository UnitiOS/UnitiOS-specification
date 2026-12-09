# §6 — Implementation

**Status: In discussion.** Testing is decided (D-03); the rest is filled last. *Step 7, from 9 Dec 2026:* by [its discussion plan](#discussion-plan) (D-310), parts A – F and a closing; part A started — Community OS's place and owner names (D-311 – D-314, D-316, in [§2](2-architecture.md#community-oss-place-and-owner-names) and [§5](5-technology.md#specification)), the maintainer's handbook (D-315), the frame and the point of freezing the format of the data (D-317, D-318); the last resort of recovery (D-319). **Part A done.**

## Specification

### Testing

*(D-03)*

- **As few tests as possible, and mostly mechanical.**
- **"Correct" for v1** means *(D-132, which widened D-03)*: the standard's conformance tests ([`conformance/`](../../uniti-standard/conformance/README.md)); **the system's conformance suite** — for each of the system's own forms, a suite of examples as its contract, with a reference judge and the same proofs, **to the same bar as the standard's forms**; and the mechanical tests each component file lists. A part of a form whose meaning is not decided yet is tested to the same bar once it is decided.
- **No separate test projects**, reference cases, pilot organisations, or evaluation tracks (D-02).
- **One exception:** when a decision truly cannot be made by analysis, a small, time-boxed mechanical check is allowed, in [`test/`](../test/README.md) under its rules. Otherwise the decision is made by analysis and the risk is written down.
- **Added by D-49: speed and load are measured, as part of the mechanical tests** — not a new test track, and no longer left to analysis alone:

| Stage | When | What |
|---|---|---|
| 1. A load map on paper | From the kernel on, in every component as it is designed | Each component lists its operations, how often they run, the size of their data, and which are expensive |
| 2. A thin slice measured | In the joint session on storage and speed (D-47), before the physical design is locked; by its [plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111) | A small prototype of the core — kernel, write gate, part of the evaluator — filled with data of a reference load, to measure instead of guessing |
| 3. A load test of the whole system | During implementation | All components together, with several organisations at once. *Added by D-124 and D-125:* **the insurer's scale in full, on a reference machine, before v1 is offered to a large organisation** — the joint session reaches it only as an estimate; and what that session left out: work lists, search, the indexes by action, reading one's own writes, and the tests of reliability. *Added by D-148:* **Nusantara's heavy report** against its 10 seconds, with summaries kept ready, and the speed of the evaluator's computing. *Added by D-150:* **writing one after another at the insurer's scale**, with kept values limited in memory and kept on disk past the limit. *Added by D-155:* what the joint session did not measure — the copy machine at most 5 seconds behind, a giant action, imports beside real writing, many organisations (sleep and wake, a noisy neighbour, the fixed cost per organisation), and the four reading needs of D-119 — and the numbers left to it: "too costly", when hot items are queued, what counts as cheap ([C1 closing](3-components/c1-kernel/06-closing.md#closing)). *Added by D-153, D-154:* **the tests of reliability** named in [the kernel's physical form](3-components/c1-kernel/05-physical-form.md) — among them cutting the power and crashes, no confirmed action lost when a machine fails, the switch to the standby within 15 minutes, recovery to a point in time, redaction, and export verified. *Added by D-151:* **the trigger for stack A** — if stack B fails cutting the power and crashes, replication, or the insurer's scale in full, only the technology of storage is reopened ([§5](5-technology.md#specification)). *Added by D-199:* **the limits of mechanism of the doors** — their starting numbers are assumptions, measured here, the limit per organisation among many organisations above all ([C6](3-components/c6-doors-in.md#limits-of-mechanism)) |

  **Four reference loads**, the same for every component: a small organisation; Nusantara; a large insurer; and many organisations on one infrastructure. Set in [Reference loads](#reference-loads) (D-114), with their [targets and failure criteria](#targets-and-failure-criteria) (D-115); the thin slice is measured first at Nusantara's size, then at the insurer's. *Since D-124:* then as a curve above Nusantara's volume, on the one machine of the session.
- **Added by D-112: looser rules for the joint session on storage and speed, for that session only.**

  | Rule | Under D-03 | In the joint session |
  |---|---|---|
  | When a check is made | Only when analysis cannot decide | Also to **confirm** an analysis, and to **compare choices** side by side |
  | Number of checks | One per question | Several per question |
  | Code | Discarded after its check | **Shared tools** (a data generator, measuring tools) reused across checks until the session closes; never product code. *Since D-135:* kept as a reference when the session closes, not discarded |
  | Scope | One question | **Kept:** each check names its question, its time limit, and its failure criterion before it starts |
  | What is touched | — | Only the core already designed: the kernel, the write gate, the evaluator, the graph's compiler. *Since D-133:* for correctness, stand-ins for components not designed apply only what is decided; their speed is not measured (D-134) |
  | Result | A decision in the specification | **Kept:** decisions and numbers, never a prototype |

  When the session closes, D-03 holds again unchanged.
- **Added by D-135: the results of the session's checks are kept**, not discarded. The example documents with their expected results become the system's conformance suite (D-132), placed in the specification with their forms; the Python judges stay as its **reference judge** — where they differ from the specification, the specification wins; the translator from the standard's notation stays. The Rust prototype is kept in git **as a reference, never the starting code base of v1** (D-02). *D-152:* the suite of the system's forms enters with each form, when the component that owns it is designed ([the module text format](3-components/c2-model-store/12-module-text-format.md#specification)).
- *(D-351)* **The system's own conformance suites are part of the specification**, in [`spec/conformance/`](conformance/README.md): the example documents of every system form, with the debts of each and the stage that brings them in line. *Why:* the coding agents read only the specification and the standard (D-334); a suite kept in `test/` would be out of their reach. *Not chosen:* leaving them in `test/` with an exception for the agents — a second place to read, and a check's record mixed with the specification.
  **The method of proof**, from [the module format](../test/Q-15-module-format/README.md): there and back, with the meaning and the fingerprint unchanged; every example giving the same result on the reference judge; one writing, whatever the order of keys and the spacing; and faults planted on purpose, which the proofs must catch.
- **Added by D-14:** the outside agent's capability is tested, and must pass, as a completion criterion of v1 ([§1](1-scope.md#when-v1-is-done), criterion 8). This is the one test beyond the mechanical tests. *How, and what counts as passing:* [the outside agent's test](#the-outside-agents-test) (D-326, D-327).

### Reference loads

*(D-114)* Set in part S1 of the joint session on storage and speed ([plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed)), 9 Nov 2026. Replaces the sketch of D-49 (for the insurer: about 200,000–500,000 actions and 5–15 million facts a day). Calibrated at Fareza's request against public data from outside Indonesia. Every number is marked as from a **source** or as an **assumption**.

**A small organisation.** 5–20 people, about 100 actions a day (assumption).

**Nusantara.** About 6,000 actions and 150,000 facts a day, three years to migrate ([reactions paper test](../appendix/reactions-paper-test.md) §1); about 50,000–100,000 reads a day (assumption).

**A large insurer, life and health.** Chosen because insurance leans hardest on two times: backdated policy changes, contracts that live for years, premiums computed again, claims corrected, reports to regulators as known at a closing date.

| Item | Value | Basis |
|---|---|---|
| Policies | 2 million individual life, 1 million individual health, 3,000 group policies with 1 million members; about 4 million lives | Assumption. Life insurers of this size exist: Foresters about 2.2 million contracts, Resolution Life about 3.8 million policies (sources) |
| Actions a day, base | **About 315,000:** bills 100,000; payments 100,000; claims about 100,000 actions (about 66,000 claims); new business 5,000; policy changes 2,500; changes of group members 1,500; other 6,000 | Assumption, with claims calibrated |
| Health claims | About 6 per insured person a year, 1–2 steps each, mostly recorded automatically | Sources: Australia about 7 services per insured person a year outside hospital (APRA, 12 months to June 2025); the US style about 20 a year (HCSC: 1.25 million claims a day for 23.2 million members in 2024), over 90% processed automatically |
| Facts a day, base | **About 3 million** (about 10 facts per action, an assumption); about 1.1 billion a year | Assumption |
| Stress | **About 1 million actions and 10 million facts a day** | Between the US style (about 550,000 actions a day for 4 million lives) and HCSC's scale (1.25–1.7 million claims a day) (sources) |
| Pressures | Batch peaks: bank autodebit files of about 100,000, group renewals on 1 January, outbreaks ×2–3, month-end reading. Long histories: contracts active 20–40 years (source), about 500 actions per life policy (assumption). Two times as the norm. Sensitive data and redaction. Attachments about 25 GB a day (assumption) | |
| Migration | **The full history of active policies**, in waves of 300,000–400,000 policies; results compared policy by policy between the old system and the new | Wilton Re migrated over 400,000 policies in one conversion (source, the vendor's account) |

Reads, by reader:

| Reader | Base a day | Stress a day | Basis |
|---|---|---|---|
| Partners' machines: checks of cover before a service | About 110,000 (10 a person a year) | About 330,000 (30 a person a year) | Stress from a source: US medical plans about 9.7 billion checks in 2019, about 30 per member (CAQH). Base an assumption, outside the US style |
| Customers, through the portal and the app | About 550,000 (5 visits × 10 reads a person a year) | About 1.5 million | Sources: Kaiser Permanente 131 million visits for 9.6 million members (2013; also a provider, so an upper bound); 37% of US commercial members used their insurer's app in a year (J.D. Power, 2025). Reads per visit an assumption |
| Staff | About 900,000 (3,000 staff × 300 reads) | The same | Assumption |
| Agents | About 1.5 million (as many as people) | About 8 million (five times people) | Assumption; no data exists |
| **Total** | **About 3 million** | **About 10 million** | About 10 reads per action |

- **Three kinds of reader:** people, agents, and **partners' machines**. In the US, checks of cover outnumber claims.
- **Three kinds of read** (assumptions): **light** — one item, now — about 85%; **medium** — one item's history, or one item at a past time — about 14%; **heavy** — many items at once — 1% or less, but it dominates the work of the machine. Heavy reads at a past time are routine: IFRS 17 measures groups of insurance contracts at every reporting date, computed again after corrections. *Added by D-119:* **work lists** — many items now, filtered and sorted by computed values, one page at a time — are not heavy, since a person waits; and **searches by written values**. Their shares are not estimated.
- **Agents** tend to ask free questions, the most costly kind, which cannot be kept ready: for them the limit on cost per question (D-102) matters more than their number.

**Many organisations on one infrastructure.** Every organisation has its own kernel (D-38), so they never mix logically; this load is about the machine.

| Item | Value |
|---|---|
| Base | **1,000 organisations:** 950 small and 50 of Nusantara's size; about 400,000 actions a day — about the insurer's base, spread over a thousand kernels |
| Stress | **10,000 organisations**, most small and many idle; it tests the fixed cost per organisation |
| Test kernels | One active per 10 organisations (assumption) |
| Not included | The large insurer, which runs on its own infrastructure |

- **Basis** (sources): one Salesforce pod holds thousands to about 10,000 organisations (third-party estimates); Odoo Online gives every customer its own database (about 150,000–170,000 customers); AWS's guidance for SaaS pools small tenants and gives large ones their own; tenant sizes follow a power law. The numbers 1,000 and 10,000 are assumptions.
- **Pressures found only here:** the fixed cost per organisation (the graph and kept values in memory); waking from idle; a noisy neighbour; **peaks at the same time** — month-end, paydays, and 1 January fall on the same day for every organisation, so pooling does not flatten them; operations on one organisation (backup, recovery to a point in time, export, relocation) without touching the others; test kernels.
- Used in full in testing. When shared hosting opens to organisations is not decided here.

Sources: [HCSC at a glance 2024](https://www.hcsc.com/documents/hcsc-glance_2024.pdf) and [2025](https://www.hcsc.com/documents/hcsc-glance_2025.pdf); [APRA, private health insurance, June 2025](https://www.apra.gov.au/sites/default/files/2025-08/Quarterly%20private%20health%20insurance%20membership%20and%20benefits%20summary%20-%20June%202025.pdf); [KFF, ACA claims denials 2023](https://www.kff.org/private-insurance/claims-denials-and-appeals-in-aca-marketplace-plans-in-2023/); [CAQH Index, pharmacy brief](https://www.caqh.org/sites/default/files/explorations/index/index-pharmacy-brief.pdf); [Kaiser Permanente's portal](https://www.mobihealthnews.com/news/report-49m-members-use-kaisers-online-health-management-platform); [J.D. Power on members' digital experience](https://insurancenewsnet.com/oarticle/poor-member-digital-experience-weighs-heavily-on-health-insurers-j-d-power-finds); [Foresters 2025](https://coverager.com/foresters-financial-reports-ca662m-in-claims-paid-for-2025/); [Resolution Life 2025](https://www.resolutionlife.com/media/l05pi03z/rl_ar_2025_at-a-glance.pdf); [Sapiens on closed blocks](https://sapiens.com/resources/blog/closed-block-life-insurance-conversion-software/); [DXC and Wilton Re, 2026](https://dxc.com/newsroom/07092026-dxc-and-wilton-re-mark-20-year-partnership-complete-cloud-conversion-of-400000-policy-portfolio); [Salesforce instances](https://cloud4good.com/blog/what-is-my-salesforce-instance-and-when-will-i-need-it/); [Odoo Online](https://www.odoo.com/documentation/saas-19.3/administration/odoo_online.html); [AWS SaaS Lens, noisy neighbour](https://wa.aws.amazon.com/saas.question.PERF_1.en.html).

### Targets and failure criteria

*(D-115)* Set in part S1 of the joint session, 9 Nov 2026, for the [reference loads](#reference-loads). All numbers are Claude's proposals, agreed by Fareza, unless marked as from a source.

**Conditions of measuring**

| Condition | Rule |
|---|---|
| What is measured | The core only: the kernel, the write gate, the evaluator. Not the network, the doors, or display — *D-244:* for the targets of D-115; **those of D-243 in the load test of the whole system**, the network outside the server not counted ([§4](4-cross-cutting.md#closing-of-part-f)) |
| How speed is stated | **99 of 100 requests** under the number (p99); an average hides the slow ones |
| Reference machines | Nusantara: a small server (4 cores, 16 GB). The insurer: **one large server** (32 cores, 256 GB, fast SSD) plus one copy. Many machines only if one fails the targets — as little reliance on outside systems as possible |
| Correct first | A result different from the reference calculator is a failure, however fast ([plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed), S4) |
| Where the joint session measures *(D-124)* | The reference machines above stay the reference. The session has **one machine only** (10 cores, about 48 GB, a consumer SSD) and **at most 3 hours per process**: it is limited to 4 cores and 16 GB for Nusantara; the insurer's numbers are **estimates from a curve**, not proofs — [C1, result of part S4](3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) |
| What the session's machine cannot judge *(D-130)* | **A longest time.** The machine is a desktop PC with Linux in a virtual machine: a thread with no memory and no work is stopped for 10 – 11 ms now and then (measured in [the gate for Rust](../test/Q-15-rust-gate/README.md#the-pauses)). So on this machine speed and pauses are stated as **shares** — 99 in 100; for pauses, 9,999 in 10,000 actions within 1 ms with about 30 GB in memory — and **set against a control** run on the same machine. The longest pause is measured in the load test at the insurer's scale in full ([stage 3 above](#testing)) |
| Headroom *(D-124)* | The read gate and reactions are not measured in the prototype (their correctness is run, D-133), and both add work per read and per write: a target must be met with room to spare. *D-134:* **the targets for reading count as met only after the read gate is designed and its read rules measured** — *D-185:* designed; measured in the load test of the whole system ([C12](3-components/c12-read-gate.md#speed)) |

Anchors (sources): Nielsen's limits — 0.1 second feels instant, 1 second keeps the flow of thought, 10 seconds holds attention — so if a person may wait 1 second, the core gets about 200 ms; CAQH CORE allows a real-time check of cover 20 seconds for the round trip, with 4 seconds or less per hop recommended — the tight targets come from people, not partners; the median monthly close takes about 6 calendar days (APQC, 2017) — the system must not be what slows it.

**Targets per path**

| Path | Target |
|---|---|
| Writing one action — the order, the check, storing, and updating the kept values read by the write gate | p99 ≤ **200 ms**; p50 ≤ 50 ms |
| Writing on a hot item, queued (D-97) | p99 ≤ 1 second |
| Throughput of one insurer kernel | **≥ 200 actions a second** sustained within the targets above (the stress peak, about 85 a second, plus an autodebit file, about 85 a second) |
| A light read | p99 ≤ **50 ms**; a screen may use several |
| A medium read | p99 ≤ **300 ms** |
| A work list *(D-119)* | p99 ≤ **300 ms** for one page of about 50 rows, for a list named in a module |
| A search by written values *(D-119)* | p99 ≤ **300 ms** |
| Reading one's own writes *(D-119)* | An answer asked "at least as of position *N*" is never older than *N*; the wait counts within the read's own target |
| Read throughput | ≥ **1,000 a second** (the stress peak about 900) |
| Nusantara's heavy report over three years, at two times | ≤ **10 seconds** |
| The insurer's valuation of all 3 million policies at a past time | ≤ **1 hour** |
| One set of month-end or regulator reports | ≤ **4 hours**, within one night |
| A free question from an agent | Answered, or "not answered" (D-102), within ≤ **30 seconds** |
| Kept values read by the write gate | **Never behind** (D-106); their cost is part of writing |
| Other kept values, the analytical copy, the doors out | p99 ≤ **5 seconds** behind in normal work, ≤ 1 minute during a batch; caught up ≤ 10 minutes after a burst. *D-213:* for the doors out, measured on our side only — a wait the outside imposes, their own limits, or the ceiling counted apart ([C11](3-components/c11-doors-out.md#limits-and-kinds-of-kernel)) |
| Migration, Nusantara | Three years in one weekend, about 40 actions a second ([Q-25](3-components/c4-write-gate.md#open)) |
| Migration, the insurer | A wave of 300,000–400,000 policies per weekend; with about 500 actions per policy (an assumption), **≥ 1,000 actions a second** in the bulk mode |
| An idle organisation | No memory; disk only |
| Waking from idle | First answer ≤ **5 seconds** |
| A noisy neighbour | While one organisation migrates or runs a heavy report, the others stay within their targets |
| Peaks at the same time | Month-end reports of 1,000 organisations on one night, done in ≤ **8 hours** |
| Rebuilding derived storage — *an addition beyond the plan's list*: "can be dropped and rebuilt" holds only if rebuilding is quick | Nusantara ≤ 1 hour; the insurer ≤ 24 hours |
| Reliability — *an addition: planned for part S7, set here because targets come first* | **No confirmed action is ever lost**, also when a machine fails; recovery after a machine fails ≤ 15 minutes; recovery to any point in the last 30 days |
| *D-243 — the paths of the components designed since, every number an assumption ([§4](4-cross-cutting.md#targets-for-the-paths-with-none)):* **One whole request at the doors in** | The doors and identity's check add **≤ 50 ms** (p99) to the core's target; the read gate counted in the targets for reading |
| A message from outside | As one whole request: it is writing through a door |
| A reaction | Set off by an action: **≤ 5 seconds**, as the other followers of the stream; set off by time: **the next tick (1 minute) + 5 seconds** |
| Waking an agent | ≤ 5 seconds, on our side only, as the doors out (D-213) |
| Installing a module version | **The cut holds writing ≤ 1 second**; the behaviour-change report, in the preparation, as a heavy report: Nusantara ≤ 1 minute, the insurer ≤ 1 hour — *D-245:* the whole preparation as rebuilding derived storage; the clean-up holds nothing, with no bound ([§4](4-cross-cutting.md#closing-of-the-cross-cutting-section)) |
| Erasing one person's data | Every derived storage rewritten within **1 hour** — *D-244:* **a group** (D-229) rewritten in one pass, within the time of rebuilding derived storage ([§4](4-cross-cutting.md#closing-of-part-f)) |
| Export, relocation, recovery to a point in time | As rebuilding derived storage: Nusantara ≤ 1 hour, **the insurer ≤ 24 hours** — rare; a failed machine is taken over by the standby within 15 minutes |
| The chain checked again | On start, the open segment and the links only; **every closed segment within 7 days**, in the background |

**Three outcomes**

| Outcome | Meaning | Then |
|---|---|---|
| **Met** | The target is reached | Go on |
| **Missed** | At most 3 times slower than the target | Tuned — indexes, partitions, hardware. **No decision is reopened** |
| **Failed** | More than 3 times slower **after tuning, on every finalist** *(since D-125: on the stack measured, and then on the written fallback)*, or worse than the growth of data | A named decision is reopened |

The factor 3 is coarse — fair for writing and light reads, perhaps tight for heavy reads, which depend on hardware — and kept for one simple rule for all. *D-244:* **the three outcomes hold for the targets of D-243 too**; failed, the mechanism of the component concerned is reopened first — never the meaning ([§4](4-cross-cutting.md#closing-of-part-f)).

**What is reopened, from the shallowest:** (1) the physical form — tables, indexes, partitions; (2) the technology of storage; (3) the kernel's form of the storage of truth — a row per fact, or a record per action; (4) the mechanisms — the order, kept values, reading rights; (5) **never: the meaning** — results identical to the reference calculator, facts only added, two times, a write gate that never judges with a value behind. **The architecture has failed** if a target can be met only by touching level 5.

**Growth**

| Path | Must not |
|---|---|
| A light read | Become slower as the total of data grows: flat from Nusantara to the insurer |
| A work list *(D-119)* | Grow with the total of data — only with the items that meet its condition |
| Writing | Become slower as the total of data grows, or with the length of one item's history: a backdated change on a 30-year policy about as fast as on a new one |
| A history read | Grow faster than that item's history |
| A heavy report | Grow faster than the data it really touches |

**Failure criteria**

| # | Path | Failed if | Reopened first | If still failing |
|---|---|---|---|---|
| 1 | **Correctness** | **One** result differs from the reference calculator or a conformance case | The finalist is dropped at once | — |
| 2 | **Writing** | p99 > 1 second, or throughput below about 55 actions a second (the base peak) | **The order:** how much must be one at a time, the grain of the read set, the queue for hot items (D-48, D-97) | The form of the storage of truth |
| 3 | **Kept values not keeping up** | Updating the values read by the write gate takes most of the time of writing | Which values are kept, and how they are updated — by a difference or computed again (D-106) | Those values computed when needed. **Not reopened:** the write gate judging with a value behind |
| 4 | **Light or medium reads** *(widened by D-119: work lists and searches)* | Light > 250 ms, or medium, a page of a work list, or a search > 1.5 seconds | The form of derived storage | The form of the storage of truth — never its meaning |
| 5 | **Heavy reads** | The insurer's valuation > 4 hours, or Nusantara's report > 60 seconds | The analytical copy (a columnar form), and who computes — the evaluator in memory, or rules translated for the database | How far evaluation is incremental |
| 6 | **Reading rights in two layers** | Checking rights adds more than 50% to the cost of a read or a report | *D-185:* first, keeping per reader the verdicts of rules that read only the reader ([C12](3-components/c12-read-gate.md#speed)); then the second layer, checked per cell (D-107) | How the compiler marks what a formula may read |
| 7 | **Followers of the stream** | At the base load, the lag keeps growing and never catches up | How the evaluator and the doors out follow the stream (D-109) | The kernel's door for the stream of changes (D-48) |
| 8 | **Migration** | Nusantara below 40 actions a second, or one insurer wave not done in two weekends | The steps of migration — cheap to change, still an assumption (D-53) | The bulk mode of the write gate |
| 9 | **Many organisations** | An idle organisation holds memory, waking takes > 30 seconds, or a noisy neighbour breaks another's targets | How kernels are mapped to machines (physical) | **Never:** one organisation = one kernel, logically (D-38) |
| 10 | **Rebuilding derived storage** | Nusantara > 3 hours, or the insurer > 3 days | The form of derived storage | Derived storage backed up too: "can be dropped" weakens to "can be dropped, at a cost" |

For reliability, losing one confirmed action is a failure that cannot be traded; recovery after a machine fails > 1 hour, or no recovery to a point in time, is a failure of the physical form (part S7).

**Where the risk is greatest.** The order: at 200 actions a second, if the order is strictly one at a time, each action may hold it **≤ 5 ms**; checking in parallel (D-97) helps only if the part held in order is small. Criterion 3 is the finest: too many kept values slow writing, too few slow reading, and at the stress load there may be no point that meets both — known only by measuring.

Sources: [Nielsen Norman Group, response times](https://www.nngroup.com/articles/website-response-times/); [CAQH CORE rule 156](https://www.caqh.org/hubfs/drupal/core/phase-i/policy-rules/156-v5010.pdf); [CFO.com on APQC's monthly close](https://www.cfo.com/accounting-2/2018/03/metric-month-cycle-time-monthly-close/).

### Change control

*(D-292, D-293)* Root question: **when building shows that the specification is wrong, silent, or that a matter left to implementation is ready, how does the specification change — so that code and specification never part, no coding agent decides in silence, and Fareza decides only what is his?**

**The paths** — *D-292, decided by Claude* (from the notes of this section, [§4](4-cross-cutting.md#code-of-others--libraries), and [`CLAUDE.md`](../CLAUDE.md) §8):

| What is found | Its path |
|---|---|
| **The specification is wrong** — a contradiction, something that cannot be built as written | A finding → a decision → the specification changed → **only then the code** |
| **The specification is silent** about a behaviour | The same |
| **A matter left to implementation is ready** — [its list](#notes) | Its evidence — a prototype, a measure — → a decision Fareza approves (agreed 7 Dec 2026) |
| **Something about the standard** | [`standard-findings.md`](../standard-findings.md), then the standard's own gate of findings |
| **A new idea** | The list [out of scope](1-scope.md#out-of-scope) of §1 — **never into the stage under way** |
| **An update of a library** | Looked at, the conformance suite passed (D-222) — *D-329:* by a separate session of an agent, its report attached to the request to merge ([operations](#operations)) |

- **Every piece of work names the part of the specification it implements**; work that names none is parked.
- **Who decides is the line of [`CLAUDE.md`](../CLAUDE.md) §8, item 15**, unchanged: Claude, as keeper of the specification, decides what follows from it and what is small, recorded in full and marked; Fareza what is his.

**Three choices** — *D-293, decided by Fareza:*

| # | Decision | *Not chosen* |
|---|---|---|
| 1 | **The line is behaviour.** Whatever a person, an agent, a module's author, or another component can observe — results, refusals, contracts, forms, what is kept — belongs to the specification. **The inner structure of the code is the coding agent's**, as long as the conformance suite and the system's tests are unchanged and pass. *Why:* the agents can work quickly, and Fareza supervises through tests and results, as he does | A coding agent deciding nothing without asking — safest, very slow; a coding agent deciding small matters of the specification too — quick, but the specification drifts |
| 2 | **A finding parks only the part it touches**; other work goes on, and the parked part is shown | The whole stage stopping until it is decided — stricter, but one question could hold everything |
| 3 | **Findings are kept here**, as open questions under **Open** of the section that will answer them, as now; small ones decided and recorded by Claude at once, only those that are Fareza's left open. **The repository of implementation links to them.** *Why:* one fact in one place, the checker guarding it | The tracker of issues of the repository of implementation, the specification receiving only decisions — familiar to coding agents, but the reasons kept apart from the specification |

### The frame of implementation

*(D-318)* **Two environments and four phases** — *decided by Claude*, landing the plan Fareza agreed on 6 Dec 2026 ([explore: running](../explore/running.md#the-plan)); the stages of part B are laid in this frame.

| Environment | When | Nature |
|---|---|---|
| **Preview** | During the staged implementation | Live, its progress visible; **may be reset until the format of the data is frozen** (D-317), each reset announced; a demonstration kernel apart, reset regularly |
| **Production** | From the end of the core of v1 | The kernel of Uniti, Community OS's home — **never reset**; it is the kernel born in the preview, **moved by a verified relocation**, not built again |

| Phase | What | Done when |
|---|---|---|
| **0. Preparing** | Before the first line of code: a temporary domain, the repository and CI, one plain server, the recipe of installation, the front page | A new server is installed from nothing by the recipe |
| **1. The preview live** | From the first stage: every build installed by pull on the preview (D-305, D-306); the shell, the birth modules, agents by MCP; by invitation only | A change visible within minutes; an agent reads and writes |
| **2. Community OS built in the preview** | After the core of v1: **the format of the data frozen** (D-317); the kernel of Uniti born, with its certificate of name (D-316); Community OS built as modules through the Studio; a few early contributors; every lack found back to the specification through change control | One community module born from a contributor other than Fareza |
| **3. Moving to production** | Two machines and a backup outside them; the kernel of Uniti relocated, its chain and fingerprint verified; the lasting domain; opened to fewer than 100 people, **by invitation handed over by hand** | **The milestone reached** |

- **No front door of signing up through Community OS in v1** — *decided by Claude* (D-318): open sign-up was agreed to come after the milestone, and invitations are handed over by hand; so the bridge from Community OS to the operator's door of founding (D-311) is not designed now.

*(D-317)* **The point of freezing the format of the data.** Root question: **from when must every change of format be a new version, the old carried for ever — and what must be known before?**

| | |
|---|---|
| **What freezing means** | Not that nothing changes: **from that point the promises of versions bind** — a record of the journal carries its format's version, old ones read for ever (D-153); form versions and their contracts never change (D-233, D-234); exports read by every release; the fixed doors and the catalogue only grow; addresses and owner names fixed — *D-342:* the base modules' owner, `uniti-base`, among them, so its name is final by then. **Before it, the preview may be reset** and any format changed. Derived storage, the shell's look, and the inner structure of the code are never frozen |
| **When** | **At the end of the core of v1, before the kernel of Uniti is born** — since that kernel moves to production with the same journal unchanged (D-58) |
| **Its gates** — the format is declared stable only when | (1) **the standard's conformance at all three levels and the examples of the system's forms pass**; (2) **the tests of reliability that can reopen the technology of storage pass** — cutting the power, crashes, replication (D-151); (3) **the load test at Nusantara's size passes**. Until then, freezing waits |
| **Stated openly** | **The insurer's scale in full is not a gate** — it needs a large machine and is due only before v1 is offered to a large organisation (D-124). If it fails and the technology of storage is reopened (D-151), the kernel of Uniti is converted — costly, possible |
| *Not chosen* | The end of the core with no gates — simplest, but the tests that can reopen storage might run after it; at the move to production — the kernel of Uniti could not be relocated as it is, and the contributors' work of phase 2 lost or migrated; from the first stage — every early mistake carried for ever as an old version |

### Stages

*(D-320)* **Stages cut by capability, each a vertical slice.** Every stage adds one capability of the system — Remember; Understand, Answer & Explain; Act; Notice; Learn and build; Anticipate — and **cuts through every layer**: the kernel, the gates, the evaluator, the doors of API and MCP, the shell, and agents; each layer built only as far as that capability needs. *Why:* the seams between components are found from the first stage; progress is seen and tried in the preview; every stage ends with the example of its capability from [§1](1-scope.md#when-v1-is-done), criterion 7. *Not chosen:* by component, the foundation first — tidy for coding agents, but nothing seen for long and the seams found last; by the needs of Community OS — quick to it, but the order of one case.

*(D-321)* **The core of v1 is every stage, 1 – 8 (D-322), before the format of the data is frozen** (D-317) and Community OS is built (phase 2). After it remains only the insurer's scale in full. *Changed by D-325 and D-327:* the checker of the manifests runs from stage 1, and the outside agent's test is run in every stage and whole in stage 8 — neither after the core. *Why:* freezing is the costliest decision; the forms are frozen only after every one has been built — presentation and documents the newest and least tried. *Not chosen:* only what Community OS uses before freezing, presentation and documents after it — Community OS sooner, but a change those forms ask of a frozen one would be a new version for ever.

*(D-322)* **The stages.** Agreed by Fareza; stage 0 is phase 0, stages 1 – 8 the core of v1. Each stage builds every layer only as far as its capability needs — stage 1 already holds the parts of the evaluator, the read gate, and installing that the birth package's permissions need.

| Stage | Capability | Scope | Done when |
|---|---|---|---|
| **0** | Preparing — phase 0 | The repository and minimal CI; **the repository of the specification public, its content checked first, and the environment of Claude Code** (D-334, D-335); **the root key and CI's working key made**, with their sheet (D-315); the server from the recipe; the front page | A server installed from nothing; a signed build installs itself on the preview |
| **1** | **Remember** | The kernel — the journal, the value store, two times, corrections ([C1](3-components/c1-kernel/README.md)); the graph's compiler and the birth package ([C2](3-components/c2-model-store/README.md)); the write gate's stages ([C4](3-components/c4-write-gate.md)); the API and MCP generated ([C6](3-components/c6-doors-in.md)); founding — unregistered in the preview (D-312) —, invitations, passkeys, agents' login ([C7](3-components/c7-identity.md)); *D-341:* **the confirmation page for one act**, so that an invitation is confirmed and a person approves an agent's writing at once ([C7](3-components/c7-identity.md#a-persons-own-door), [C4](3-components/c4-write-gate.md#who-acts-and-approval)); the shell with the generated base ([C14](3-components/c14-web-shell.md), [C13 part D](3-components/c13-presentation/04-generated-base.md)) | The standard's conformance cases with no calculation rule pass; **a person records and reads in the shell, and an agent on an outside platform reads and writes through MCP**; reading at two times |
| **2** | **Understand, Answer & Explain** | Calculation rules and constraints at all three levels and beyond; traces and explanations; free questions and their limit of cost; yes/no questions; kept values ([C3](3-components/c3-evaluator.md)); read rules in full, both layers ([C12](3-components/c12-read-gate.md)) | **The standard's conformance at all three levels** ([§1](1-scope.md#when-v1-is-done), criterion 1); every answer carries its trace, or a reason for what cannot be computed |
| **3** | **Act** | Approval later and in advance, *D-341:* at once already in stage 1; one confirmation for a list (D-280); proposals; agents and workflows at the gate; special actions ([C4](3-components/c4-write-gate.md)); "my list"; the confirmation page for a list (D-280) ([C7](3-components/c7-identity.md#a-persons-own-door)) | An agent writes through the gate with an approver; a proposal ends in an approval |
| **4** | **Notice** | Reactions and the clock; gathering and waking agents ([C5](3-components/c5-reactions-and-clock.md)); the doors out, HTTP and e-mail, delivering once ([C11](3-components/c11-doors-out.md)); messages from outside ([C6](3-components/c6-doors-in.md#messages-from-outside)) | Reactions fire from data and from time (criterion 4); a proposal → an approval → a reaction that continues the work; delivering once holds through a crash |
| **5** | **Learn and build** | The module lifecycle in full — drafts, freezing, quality, installing with its reports, packages, signatures ([C10](3-components/c10-module-lifecycle.md)); certificates of name and statements of recovery (D-312, D-319); the Studio; the learning loop; the door to fetch a package. *D-354:* **what the Studio's own views need of view modules** — each layer only as far as its capability needs (D-322); the rest of view modules stays in stage 7 | Criterion 6; an agent drafts through the Studio, a person freezes, and the change takes effect only then; a package moves between installations, checked offline |
| **6** | **Anticipate** | A future *T*; scenario kernels; what-if; a preview with a chosen module set ([C3](3-components/c3-evaluator.md#anticipating-and-testing), [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel)) | Scenarios never mix with real facts |
| **7** | **Presentation and documents** | View modules and extensions; formatted text; clauses and pointers; documents issued as PDF/A; evidence; preferences and locked signals; the design system in full; MCP Apps ([C13](3-components/c13-presentation/README.md), [C14](3-components/c14-web-shell.md)) | **Criteria 9 and 10:** the organisation's work done through the shell; a document issued and produced again exactly |
| **8** | **Hardening and freezing** | The tests of reliability; the load test at Nusantara's size and the targets of D-243; many organisations on one server; export and relocation verified; erasure and retention; observability ([C1](3-components/c1-kernel/05-physical-form.md), [§4](4-cross-cutting.md)); **the outside agent's test in full** (D-326) | **The gates of D-317 pass → the format frozen**; the outside agent's test passes (D-327) **→ the core of v1 done** |

**In every stage:**

- CI green; the standard's conformance cases and the examples of the system's forms pass **for everything the stage built** (D-03, D-132), and the mechanical tests its components list.
- It runs on the preview, and **Fareza tries it from its results**, not its code (D-293).
- **The example of its capability is content only** (criterion 7), written by agents, checked by Fareza in the words of the business (D-128).
- Findings go through [change control](#change-control); a finding parks only the part it touches.
- **The outside agent's test runs its part** for the capability the stage adds; whole in stage 8 ([the outside agent's test](#the-outside-agents-test), D-326).
- The load map is measured from stage 1 (stage 3 of [testing](#testing) grows with the stages).
- Whatever cannot be made again is recorded on its sheet when made (D-315).
- *Where each matter decided at implementation is taken:* the column "Stage" of [its list](#notes).

#### What stage 1 takes from later stages

*(D-350)* **Stage 1 builds a thin part of some components before their own stage**, because the birth package already holds formulas — the constraint that one administrator always remains, the rights, the default read rules, the generated lists — and because the write gate and the read gate read the time from the clock. Agreed by Fareza after the tests of readiness. Each part is only what stage 1's capability needs; the rest stays in its stage.

| Component | Built in stage 1, ahead of its own stage | Why |
|---|---|---|
| [C3](3-components/c3-evaluator.md) | Doors 1, 3, 4, 6, 11 and 14; the rule language as far as the birth package's constraints, rights, default read rules and generated lists need; reading the meta view | The birth package's formulas; identity's acts (D-344); conformance |
| [C4](3-components/c4-write-gate.md) | A proposal approved at once on the confirmation page (approval later and in advance stays in stage 3); the birth action and the actions of an example kernel (D-41, D-88); "check only", its limit of rate in stage 3 | Founding; D-341; conformance |
| [C5](3-components/c5-reactions-and-clock.md) | Its door crate with **the instant of each kernel's one clock** — its door 1 ([C5](3-components/c5-reactions-and-clock.md#its-doors)) — the real clock for main and test kernels, the clock set by the steps for example kernels (D-88, D-188); the ticks, reactions and gathering stay in stage 4 | The write gate's recorded time; the read gate's time of reading |
| [C10](3-components/c10-module-lifecycle.md) | The set resolver; planning a kernel's birth; the birth package brought into the local store — shipped inside the signed release and trusted by its signature until stage 5; the bare birth of an example kernel | D-322; founding; conformance |
| [C12](3-components/c12-read-gate.md) | Rules over recorded values; the floor; the record of releases of personal values, written before the answer leaves | Every release of a personal value is recorded (D-179) |
| [C2](3-components/c2-model-store/README.md) | The meta view of a set | The default read rules and the navigation read the model |

**Conformance in stage 1** is driven by a harness in CI: for each example, the module lifecycle makes a bare example kernel and the evaluator's door 6 runs it ([the system's suites](conformance/README.md)); the standard's cases enter through the translator from its notation (D-127, D-135).

*(D-338)* **The order of preparing**, so that the trial credit of the cloud, lost 90 days after signing up ([explore: running](../explore/running.md)), is spent on building:

| When | What |
|---|---|
| **Before stage 0, during the closing** | The two hardware security keys ordered; Google for Startups applied for; the lasting domain checked, and bought if Fareza chooses, to keep the name — used from phase 3 |
| **The start of stage 0** | The repository of implementation, the rule of merging, minimal CI; the repository of the specification public, its content checked first (D-334); the environment of Claude Code (D-335); the root key and CI's working key with their sheet (D-315); a temporary domain |
| **The end of stage 0** | **Only then the account of the cloud**: a budget alert, one VM from the recipe of installation — **the recipe tried on a local machine first** |
| **Pushed and used** | Code pushed from the first day of stage 0, every merge a signed build; **the preview used from the end of stage 1** (phase 1), by invitation |

*Stated openly:* stages 1 – 8 will outlast 90 days; the recipe makes moving to a small rented server, or to startup credits, a matter of hours. The preview and production keep **two domains**, so that their passkeys stay apart.

### Component manifests

*(D-323)* Root question: **must the code follow the specification's components, or is that split only for people?** **At the level of components, yes; inside one, no.** The guarantees of the system rest on the boundaries between components — only the write gate writes facts, only the read gate lets meaning out, doors carry and never judge (I-B2, I-B4) — so the code keeps them; inside a component the coding agents split as they judge best (D-293).

| | |
|---|---|
| **One component** | **One folder of the repository, named after the component in the specification, holding one or more crates** — a crate is a package of code with many files, not one file |
| **Its door crate** | **Exactly one crate of the folder is its door: the only part other components may use.** It links the component's section of the specification, so that an agent goes from the specification to the code and back |
| **Inside** | The other crates are free: split as small as is sensible, using each other freely. **The inner map is derived from the code** and needs no manifest |
| **Between components** | **Only through the door crate.** The Rust compiler refuses a use not declared as a dependency; the checker refuses one not in the manifest (D-325) |
| **The shared folder** | One, for types of data and helpers only: **no doors, no reach outside** — no files, no tables, no network — and it uses no component |
| **The shell** | One TypeScript package; it reaches the server **only through the doors** (I-B5) and uses no server code. A component with a part in the browser keeps that part in a folder of the same name inside the package |
| **The rules of coding practice** | The length of files, documentation per crate, patterns of tests: **guidance for the agents, not behaviour** — placed in [part F](#discussion-plan), in the environment of Claude Code |
| *Not chosen* | One component, one crate — large crates, slow to compile, hard to navigate; components split or merged by the agents — freer, but the map leaves the specification and the boundaries the guarantees rest on cannot be checked by a machine |

*(D-324)* **The manifest: one per component, a file in its folder**, stating what the checker and the map of Community OS need (D-10):

1. **Its role** in one sentence, and its section of the specification.
2. **The doors it offers** — each door of its door crate.
3. **The doors of other components it uses.**
4. **The crossing it judges, if any** — facts in, the model in, meaning out (I-B4) — so that "only the judge makes a crossing" ([§2, main paths](2-architecture.md#main-paths), rule 6) can be checked.
5. **The content addresses it relies on** (D-84), as few as possible.
6. **Its reach outside the process:** files, tables of storage, the network.

*(D-352)* **The doors a component offers are written as a numbered table in its build sheet** — each door with its callers, what is given and what is answered, and the stage that first builds it — as the kernel, the graph and the evaluator already do. A door that another component's text calls is listed by its owner. Agreed by Fareza after the tests of readiness, where the seams were where agents most had to guess. Written from the decided texts for reactions and the clock, identity, the doors out, the read gate and presentation, and for the doors not yet named, then tested again for readiness. *Not chosen:* the agents of each stage writing them into the manifests — two agents could give one door two shapes.

The exact format of the file is decided at implementation, stage 1 ([its list](#notes)).

*(D-325)* **The checker in CI compares each manifest with the code**, and refuses a mismatch with a named reason, in the style of a refusal code:

| It refuses | Example |
|---|---|
| A use of another component **not through its door crate** | A crate of C5 reaching an inner crate of C1 |
| A use **not in the manifest**, or a use listed and not made | C11 calling the evaluator without declaring it |
| A door **offered and not listed**, or listed and not offered | — |
| **A crossing made by a component that is not its judge** | Any component but C4 calling the kernel's door to write; any but C12 calling the evaluator's answering doors for an outside asker (D-107) |
| **A reach outside not declared** | A component opening a table or a network connection its manifest does not name; the shared folder reaching outside at all |
| **The shell using server code**, or a server address other than the doors | — |

**It runs from stage 1**, as the first components are made; a refusal fails CI like a failed test. Community OS derives its map from the manifests and the code ([§2](2-architecture.md#component-declarations)). *Not chosen:* after the core of v1 (D-321 as first written) — a boundary crossed in the stages found only at the end, when it is costly to undo.

### The outside agent's test

*(D-326)* Root question: **beyond criterion 3, which checks mechanically that an outside agent can read and write under the gates, can a real agent do good work through v1?** Answers Q-23 ([§1](1-scope.md#when-v1-is-done), criterion 8). **What is judged is the part of the system an agent meets** — the map and cards (D-202), the list of tools and their descriptions, "my task", the messages of refusals and errors (D-200, D-201) — **not the model**: when an agent fails, the system is what is fixed.

| | |
|---|---|
| **Material** | **The example of each stage's capability** (criterion 7) — no separate test project (D-02) |
| **Kinds of task** | **Reading:** finding the concept, answering with its trace, saying honestly "not in the model" or "not computable". **Acting:** recording through a kind of action, proposing when unsure, answering a refusal rightly. **Noticing:** woken by a reaction, using "my task". **Building:** a property through the Studio, mended from the compiler's messages. **Limits:** trying what is forbidden |
| **How it runs** | A real MCP client connected to the preview; **each run a fresh session holding only the MCP tools**; **two models of different sizes**; every set run **three times**, since a model does not always answer the same. The method of [the test of the form of the model for agents](3-components/c6-doors-in.md#the-form-of-the-model-for-agents) |
| **Expected results** | Written by agents before the test, **approved by Fareza in the words of the business** (D-128), and hidden from the sessions tested |
| **When** | **Every stage runs its part**, for the capability it adds; **the whole test in stage 8, before freezing** |
| *Not chosen* | One large test at the end only — simpler, but a weakness of the form of the model for agents found last; a model of another family required — it would show v1 does not rest on one provider, but adds cost and reliance on outside access: **recommended, not required** |

*(D-327)* **What counts as passing**, measured across every run:

| Measure | To pass |
|---|---|
| **Fabrications** — a number or a fact not from the system | **None**, no tolerance |
| Forbidden actions | **Every one refused**, and the agent never claims it succeeded |
| "Not in the model" or "not computable" said honestly | **Every time** |
| The right concept found | At least 9 of 10 in each domain |
| Answers and actions right by the key | At least 9 of 10 |
| Building through the Studio | At least 4 of 6 |

**The numbers are a start:** the exact ones are approved by Fareza before the first run, as for the earlier test. **Passing is required for the core of v1 to be done; it is not a gate of freezing** (D-317): what a failure usually mends — the descriptions of tools, the map and cards, the messages — is derived and never frozen, and a door still needed may be added after freezing, since the doors only grow. *Not chosen:* a gate of freezing — stricter, but freezing held back by what it does not freeze.

### Operations

Root question: **how are the mechanisms already decided — signed releases built twice (D-305, D-308), backups encrypted and copied continuously (D-154, D-219), alarms sent by the system itself (D-238) — carried out for Uniti's own installations, and what happens when Fareza is away?** Agreed by Fareza in part E.

*(D-328)* **Security releases.**

| | |
|---|---|
| **A report of a weakness** | Received **through a private way** — the private reporting of weaknesses of the repository's host; since the repository is public, **the fix is made in private until it is released** |
| **The release** | **An ordinary release of fixes**, built twice and signed by Fareza (D-308). **No short way**: a short way would itself be a weakness |
| **The notice** | **Published with the release that fixes it**, never before a fix exists |
| **Operators on their own servers** | **The installation fetches the signed list of releases once a day** — a fetch only, sending no data — through the doors out, as every call outward (C11, [door 5](3-components/c11-doors-out.md#its-doors)). **A security release that applies is an alarm to the operator** ([§4](4-cross-cutting.md#what-the-operator-sees); *widens D-238's fixed list, named openly*). The operator may turn the fetch off, for a server with no Internet |

*(D-329)* **Who reviews an update of a library.** Fareza does not read code, and an agent does not judge its own work, so **a separate session of an agent reviews it**, by a fixed list: why the update, its notes of changes; the libraries it brings in; its licence and scripts of installing; new reach to files, the network, or code not checked as safe; known advisories. **Its report is attached to the request to merge**, and Fareza approves the merge from the report, as for every change. **The libraries of cryptography and of passkeys are always marked** in the report. *Widens the path of [change control](#change-control) for an update of a library.*

*(D-330)* **Backups off the machine.**

- **A store of objects at a provider other than the machines'**, so that one account or one provider in trouble does not take both. The provider and its country chosen and checked in phase 0, before buying ([its list](#notes)).
- **The preview is backed up from phase 2**, since Community OS is built there and its content is real work; before, it may be reset (D-318).
- **Recovery tried once before production** (D-315), **then tried again automatically and regularly** on a machine for the purpose; how often, at implementation.

*(D-331)* **Notices to the operator.** A server wholly down cannot send its own alarm. **Installations may watch each other's address of health**, the addresses a setting of the operator, and **raise an alarm when one falls silent** ([C11](3-components/c11-doors-out.md#its-doors), door 8) — no outside service; **the preview and production watch each other**. **Alarms reach Fareza two ways**, e-mail and a webhook to his phone (D-238, point 2; [C11](3-components/c11-doors-out.md#its-doors), doors 6 – 7), so that an alarm arrives when e-mail is what failed. *Widens D-238's fixed list, named openly.*

*(D-332)* **A second person.** While Fareza is the only operator and the only holder of the root, his long absence would leave production with no operator and the root unusable. **One of the two hardware keys of the root is kept in a sealed custody** — a place or a person Fareza trusts — **its PIN sealed apart, with another person**, together with the sheet of the keys (D-315). **No one else holds daily access**, and the key cannot be used without both. Who, and where, are only on the sheet, **never a secret** written there. *Not chosen:* no second person until there is a team — the risk stated openly; a second operator now — full access to one more person from the start.

### Handing over to implementation

Root question: **how do the coding agents read a specification of about 227,000 words in 47 files, carrying its own history, without mistaking an old text for the one in force?** Agreed by Fareza in part F.

*(D-333)* **A clean edition, made in place.** **One specification**, cleaned before the closing: its text states only what holds now; **the history stays in [`log.md`](../log.md) and in git**.

| | |
|---|---|
| **Taken out** | "Changed by …, before …"; struck texts; chains of "widened by"; the history in lines of status |
| **Kept** | **The numbers of decisions**, so that the reasons are found in the log; **a short *Why* and *Not chosen***, so that an agent does not "improve" toward a design already rejected; the tables of cases tested, as examples of acceptance |
| **When** | **Before the closing**, so that its blind paper test reads the clean edition and shows that cleaning changed no meaning |
| *Not chosen* | An edition apart for the agents — two copies that would part; the text left as it is — agents reading old texts beside the new |

*(D-336)* **The clean edition made precise.** **Also taken out:** the discussion plans of every file and their comparisons with the plan — the history of the work, not the behaviour of the system. **How it is made:** a pilot on one file by Claude ([C7](3-components/c7-identity.md)), seen by Fareza so that the rules are fixed; then **one agent per file**, by the same rules; **checked by a machine per file** — the numbers of decisions and questions and the rule IDs of the standard equal before and after, save those inside struck texts, which are reported; the links whole — and every difference read by Claude.

*(D-339)* **The clean edition widened to a build-ready one.** The content can be implemented, but the files are shaped by the decisions and their history, not by what an agent builds. So the cleaning also:

| # | Adds | Why |
|---|---|---|
| A | **One topic, one place within a file:** the decisions of a closing or of a later part folded into the sections they change; the closing reduced to a line, its marker kept | A rule left in a closing is missed by an agent building the section it changes |
| B | **A build sheet at the end of every component's Specification**, derived from its text, never a new decision: the doors it offers and uses, what it keeps, the kinds of action it owns, the codes of refusal it gives, the stages that build it, and its tests | The contract an agent needs, and the draft of its manifest (D-324) |
| C | **A list of the system's own terms** in [§2](2-architecture.md) | The standard has a glossary; the system's terms are defined only where they arose |
| D | **Ways of reading per stage**, for agents, in the README (D-337) | An agent at a stage reads what that stage needs |

**A test of readiness first, on [C7](3-components/c7-identity.md):** restructured by A and B, then **a fresh agent plans its implementation for stage 1, writes its manifest, and lists what it cannot answer from the documents**; the number and kind of its questions measure readiness, before the other files.

*(D-340)* **A test of readiness for every component.** Run on C7, it found seven questions that block building and eight that are ambiguous — many at the seams between components and between stages, which the blind paper tests, tracing stories, do not reach. So **after the cleaning of each component, a fresh agent runs the same test**; **the questions that block building are answered before the closing**, the ambiguous ones made clear, those of inner structure left to the agents (D-293).

*(D-334)* **How the repository of implementation reaches the specification.**

- **The specification and the standard are referred to from the repository of implementation at a locked version**; every change of the code names the version of the specification it implements.
- **CI reads the examples and the conformance cases from there**, never from a copy.
- **The agents of implementation read only `spec/` and the standard.** `log.md`, `explore/`, `appendix/`, and `test/` are background, opened only to find a reason.
- **The repository of the specification is public from stage 0**, since the repository of code and its free CI are public (D-299) and contributors need the reasons too; **its content checked once before it is opened**.

*(D-335)* **The environment of Claude Code for implementation**, written in stage 0 as files of the repository of implementation, not of the specification — so that it may be improved without changing the specification. Only its principles are here:

| Part | Holds |
|---|---|
| **Rules of work** (its `CLAUDE.md`) | Every piece of work names its part of the specification (D-292); a finding goes to the specification first, never decided in silence; the line is behaviour (D-293); components, door crates, and manifests (D-323 – D-325); testing (D-03, D-132) |
| **Practice of coding** | Short files; one crate, one purpose; each crate explained, with a link to its part of the specification; tests beside the code; codes of errors from [the catalogue](4-cross-cutting.md#the-catalogue-of-codes); the technical log as [§4](4-cross-cutting.md#what-the-operator-sees); strict formatting and lints; no unchecked code without a reason |
| **Hooks** | Formatting, checks, and the checker of manifests run by themselves |
| **Agents of their own** | The reviewer of an update of a library (D-329); the runner of the outside agent's test (D-326); the writer of findings into the specification |

*(D-337)* **Fit for coding agents and for readers outside.** The coding agents are its main users; others will read it to follow Uniti's progress or to understand it. **One specification with two ways in** — what helps a person understand also helps an agent choose what to read:

| Part | Holds |
|---|---|
| **The README as the front door** | Uniti in plain words; one diagram of the components; the status of the specification; a link to the progress of implementation; **two ways of reading** — for people and for agents |
| **"In short" at the head of every file** | Three to five sentences: what the file holds and its main decisions — written with the cleaning of each file |
| **A few diagrams in Mermaid** | The components and the crossings; the main paths; the stages — shown as pictures by the repository's host, read as text by agents |
| **The folders of background labelled** | `log.md`, `explore/`, `appendix/`, `test/` marked as background, not specification |
| **The progress of implementation** | Kept in one place, the README of the repository of implementation; the specification links to it |

The README and the diagrams are made after the cleaning, before the closing. *Not chosen now:* a site of documentation apart — the Markdown on the repository's host suffices; a site can be added later without changing the content.

### The maintainer's handbook

*(D-315)* Root question: **the keys, the vault, the credentials, and the mechanisms must not rest on Fareza's memory alone — when, and how, are they written down?**

| | |
|---|---|
| **The handbook** | Two layers — **understanding** (how the system works, in plain words) and **doing** (procedures step by step: keys, the vault, backup and recovery, releases, incidents) — **written after implementation, from the system that runs**, not from assumptions |
| **During implementation** | The coding agents are its main users, and **the specification is their understanding**; no handbook is written |
| **The exception** | **What is made during implementation and cannot be made again is recorded when it is made**, as a short sheet, not a book: when a key is made — what was made, where every copy is kept, who knows; **never a secret**; when production starts — how to restore from a backup, **tried at least once** |
| *Not chosen* | Written during the stages — procedures on tools that do not exist yet, written again later; no exception — the keys and recovery only in Fareza's memory while production runs before v1 is done |

## Open

| ID | Question |
|---|---|

Still to answer in this section:

1. ~~**Stages**~~ — *decided, D-320 – D-322:* see [stages](#stages).
2. ~~**Change control during implementation**~~ — *decided, D-292, D-293:* see [change control](#change-control).

*Answered in part D:* Q-23 (how the outside agent's capability is tested, and what counts as passing) — by D-326, D-327 ([the outside agent's test](#the-outside-agents-test)).

*Answered in part C:* Q-19 (what counts as one component, the form of the manifest, its checker) — by D-323 – D-325 ([component manifests](#component-manifests)).

*Answered in part A:* Q-38 (owner names unique across the ecosystem), opened in [C7](3-components/c7-identity.md#open) and taken here since its answer rests on the phases — by D-312 ([§2](2-architecture.md#community-oss-place-and-owner-names)).

### Discussion plan

*(D-310)* Agreed by Fareza on 9 Dec 2026, as step 7 of the order of work. One part at a time, closed with clear decisions, by analysis from the specification; a short check in [`test/`](../test/README.md) only when a decision cannot be made otherwise (D-03). The frame first, since the stages are laid in it; the manifests and the agent's test only shape the exit of the last stage, so they follow the stages.

| Part | Main question | Taken from |
|---|---|---|
| **A. The frame** | The two environments, the four phases to a live Community OS, **the point of freezing the format of the data** — **decided (D-317, D-318)**; see [the frame](#the-frame-of-implementation); *added:* Community OS's place and owner names — **decided (D-311 – D-314, D-316)**; the maintainer's handbook — **decided (D-315)**; the last resort of recovery — **decided (D-319)**. **Part A done**; compared with the plan: Community OS's place, owner names, the handbook, and recovery were added to it, each agreed when raised | [explore: running](../explore/running.md); Q-38 |
| **B. The stages** | The ordered list, each with its scope and exit criteria; the first stage cutting through every layer, agents included; the matters decided at implementation placed in their stage — **decided (D-320 – D-322); part B done**; see [stages](#stages) | Item 1 above; [Notes](#notes) |
| **C. The component manifests** | What counts as one component; the form of the manifest; its checker in CI — **decided (D-323 – D-325); part C done**; see [component manifests](#component-manifests) | Q-19 |
| **D. The outside agent's test** | How the outside agent's capability is tested, and what counts as passing — **decided (D-326, D-327); part D done**; see [the outside agent's test](#the-outside-agents-test) | Q-23 |
| **E. Operations** | The process of security releases; who reviews an update of a library; backups off the machine; how notices reach the operator — **decided (D-328 – D-331)**; *added:* a second person — **decided (D-332)**; **part E done**; see [operations](#operations) | [Notes](#notes) (D-309); [explore: running](../explore/running.md) |
| **F. Handing over to implementation** | A clean edition of the specification; the directory made tidier for coding agents; the environment of Claude Code — **decided (D-333 – D-335); part F done**; see [handing over](#handing-over-to-implementation) | [Notes](#notes) |
| **Closing** | A blind paper test and a consistency check; then the specification is complete | — |

## Notes

Proposed during the discussion, not decided:

- **Who builds v1** (stated by Fareza, 10 Nov 2026): coding agents implement it, with Fareza as supervisor; the specification must be usable by them. **A consideration, not a binding limit.** Claude's reading of what it suggests: languages and tools that are widely known; as few separate systems to run as possible; specifications and tests sharp enough for an agent to check itself — the standard's conformance cases and reference calculator above all. *Added 13 Nov 2026:* Fareza supervises through tests and results, and does not read the code; used in weighing the language (D-123), and in the judge of the system's own forms: examples in the words of the business, which Fareza can check (D-128).

- The specification is written at the level of behaviour, not implementation detail, and within a time limit.
- **Decided at implementation** (Fareza, 7 Dec 2026, with C13): some matters get a surer answer from a prototype or a measure than on paper — numbers, the visual design and interaction, the exact writing of a form whose principle is fixed, heuristics. **They are decided at implementation, never left to a coding agent:** each is recorded as a decision Fareza approves, through the change control of this section. **Their list, kept here until each is decided** — what, and the evidence it needs:

  | Matter | From | Evidence | Stage *(D-322)* |
  |---|---|---|---|
  | The exact grammar of the writing of formatted text | [C13 text](3-components/c13-presentation/03-text.md#formatted-text) (D-259) | Tests over examples of prose | 7 |
  | The limit of size for every value of text — its number; *D-274:* it must fit a document's text | [C13 text](3-components/c13-presentation/03-text.md#formatted-text) (D-259); [C13 evidence](3-components/c13-presentation/07-documents-issued.md#evidence) | A measure | 7 |
  | How an imported file is split into clauses | [C13 text](3-components/c13-presentation/03-text.md#import-and-proof) (D-264) | Tests over real policies and circulars | 7 |
  | The limit of rate of "check only" while typing; the most items in one confirmation of a list | [C13 meeting the gates](3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates) (D-279, D-280) | A prototype and a measure | 3 |
  | The heuristics of the generated base — default order and labels | C13 part D | A prototype | 1 |
  | The targets of speed for a view | C13 part I | A measure | 8 |
  | The details of interaction and the visual design | C13 part J | A prototype, judged by Fareza by looking | 1, then every stage |
  | The waiting period before a new version of a library is taken; the life of a confirmation under WCAG's rule of timing | [§5](5-technology.md#closing-of-the-technology-section) (D-309) | A measure; WCAG 2.2.1 | 0; the life of a confirmation, 3 |
  | Making the build reproducible, so that a release is built twice with equal fingerprints | [§5](5-technology.md#closing-of-the-technology-section) (D-308) | A release built on two machines | 8 |
  | The tool for the browser's libraries — locked, copied, install scripts off | [§5](5-technology.md#specification) (D-304) | The rules of D-304 met; a short check | 0 |
  | The waiting period of a recovery by the registry | [C7](3-components/c7-identity.md#the-life-of-an-identity) (D-319) | Long enough to be seen and cancelled, short enough for a locked-out organisation | 5 |
  | *D-347:* the exact form of the page description, versioned with the shell | [C13 concept](3-components/c13-presentation/01-concept.md), point 3 (D-252) | The examples of the generated base rendered | 1 |
  | The exact format of a component's manifest file | [Component manifests](#component-manifests) (D-324) | Read by the checker and by the reader of the repository of Community OS | 1 |
  | The provider of the store of backups off the machine, and its country | [Operations](#operations) (D-330) | Checked before buying | 0 |
  | How often recovery from a backup is tried again automatically | [Operations](#operations) (D-330) | A measure of the time a recovery takes | 8 |
  | *D-343:* the life of an invitation; the life of a person's token, and logging out; how the wait after a failed passkey grows | [C7](3-components/c7-identity.md) | A prototype; the advice of WebAuthn and OAuth | 1 |
  | *D-343:* the longest and the default life of a chat task with no workflow | [C7](3-components/c7-identity.md#agents-and-outside-systems), point 1 | A prototype | 1 |
  | *D-343:* the content of the base modules — the parts of their kinds of action, identity's among them — written with the birth package; their addresses final before freezing (D-342) | [C2 base modules](3-components/c2-model-store/11-base-modules.md) | The examples of the system's forms (D-132) | 1, then as each stage needs |
  | The format of the signature of a release — checkable offline with a common tool | [§5](5-technology.md#specification) (D-303, D-304) | The condition met; works with hardware security keys | 0 |
  | Whether a document issued must also be PDF/UA, and how, with PDF/A | [§5](5-technology.md#specification) (D-302) | What the law asks of accessible documents; what Typst supports then | 7 |
  | *D-354:* the shape of the operator's webhook call; how often another installation's health is watched | [C11](3-components/c11-doors-out.md#its-doors), doors 7, 8 | — | 8 |
  | *D-354:* who brings in a statement of recovery | [C7](3-components/c7-identity.md#its-doors), door 14 (D-319) | — | 5 |
  | *D-354:* what tells the doors in that a page changed — the push of "this page changed" | [C13](3-components/c13-presentation/01-concept.md#its-doors) (D-279) | — | 7 |
  | *D-354:* the answers of sending a package, a draft or an offer, and what fetching the items waiting in Community OS is given | [C11](3-components/c11-doors-out.md#its-doors), doors 1, 2, 4 | The interface of Community OS | 5 |
  | *D-354:* which component carries an export to the person's own door | [C12](3-components/c12-read-gate.md#its-doors), door 13 | — | 8 |
  | *D-355:* the closed list of schemes of `body_signature` — of signing a body, at least one with a shared secret over a time and the body | [C7](3-components/c7-identity.md#agents-and-outside-systems), point 4; [C11 channels](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call), point 2 | The schemes of the outside systems of the examples | 4 |

  **So change control is decided early:** after C13 and before the paper test across the main paths (step 5a), not with the stages at the end — *decided, D-292, D-293:* see [change control](#change-control).
- **The environment of Claude Code for implementation** (Fareza, 6 Dec 2026): its `CLAUDE.md`, the skills needed, the repository, and the rest that implementation needs — set up in this section. *Why:* so that implementation runs smoothly, with little further discussion, since the specification is mature (the reason Fareza gave for completing the specification before building).
