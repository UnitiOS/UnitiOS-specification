# §6 — Targets and conformance

**Status: Done.**

*In short:* this section states what "correct" and "fast enough" mean for v1, so that anyone outside can check them. **Correct** means the standard's conformance cases at all three levels, the system's own conformance suites — in [`spec/conformance/`](conformance/README.md), to the same bar as the standard's forms — and the mechanical tests each component lists (D-03, D-132, D-351). **Fast enough** is set against [four reference loads](#reference-loads) — a small organisation, Nusantara, a large insurer, and many organisations on one infrastructure — with [targets and failure criteria](#targets-and-failure-criteria) for every path (D-114, D-115, D-243). The matters this specification deliberately leaves open are [listed](#not-fixed-by-this-specification), each with where it arises.

## Specification

### Conformance

*(D-03)* **"Correct" for v1** means *(D-132)*: the standard's conformance tests ([`conformance/`](../../uniti-standard/conformance/README.md)); **the system's conformance suite** — for each of the system's own forms, a suite of examples as its contract, with a reference judge and the same proofs, **to the same bar as the standard's forms**; and the mechanical tests each component file lists. A part of a form whose meaning is not decided yet is tested to the same bar once it is decided.

- *(D-351)* **The system's own conformance suites are part of the specification**, in [`spec/conformance/`](conformance/README.md): the example documents of every system form, with the debts of each. *Why:* a sample is part of what an implementation must meet, so it belongs with the specification (D-334); a suite kept in `test/` would be out of its readers' reach. *Not chosen:* leaving them in `test/` with an exception for the agents — a second place to read, and a check's record mixed with the specification.
- **The method of proof**, from [the module format](../test/Q-15-module-format/README.md): there and back, with the meaning and the fingerprint unchanged; every example giving the same result on the reference judge; one writing, whatever the order of keys and the spacing; and faults planted on purpose, which the proofs must catch.
- **The reference judge** is kept from the joint session on storage and speed (D-135): where it differs from the specification, the specification wins.
- **Beyond conformance, a real outside agent must do good work through v1** — [§1](1-scope.md#when-v1-is-done), criterion 8 (D-14).
- **Speed and load are part of the mechanical tests** (D-49), against the reference loads and targets below.

### Reference loads

*(D-114)* **Four reference loads**, the same for every component: a small organisation; Nusantara; a large insurer; and many organisations on one infrastructure, with their [targets and failure criteria](#targets-and-failure-criteria) (D-115). Set in the joint session on storage and speed ([C1 closing](3-components/c1-kernel/06-closing.md#closing)), calibrated against public data from outside Indonesia. Every number is marked as from a **source** or as an **assumption**.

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
- **Three kinds of read** (assumptions): **light** — one item, now — about 85%; **medium** — one item's history, or one item at a past time — about 14%; **heavy** — many items at once — 1% or less, but it dominates the work of the machine. Heavy reads at a past time are routine: IFRS 17 measures groups of insurance contracts at every reporting date, computed again after corrections. **Work lists** — many items now, filtered and sorted by computed values, one page at a time — are not heavy, since a person waits; and **searches by written values** (D-119). Their shares are not estimated.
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

*(D-115)* For the [reference loads](#reference-loads). Every number is a target set here, unless marked as from a source.

**Conditions of measuring**

| Condition | Rule |
|---|---|
| What is measured | The core only: the kernel, the write gate, the evaluator — not the network, the doors, or display — for the targets of D-115; **those of D-243 in the load test of the whole system**, the network outside the server not counted (D-244; [§4](4-cross-cutting.md#closing-of-part-f)) |
| How speed is stated | **99 of 100 requests** under the number (p99); an average hides the slow ones |
| Reference machines | Nusantara: a small server (4 cores, 16 GB). The insurer: **one large server** (32 cores, 256 GB, fast SSD) plus one copy. Many machines only if one fails the targets — as little reliance on outside systems as possible |
| Correct first | A result different from the reference calculator is a failure, however fast ([plan](3-components/c1-kernel/06-closing.md#closing), S4) |
| Headroom *(D-124)* | The read gate and reactions are not measured in the prototype (their correctness is run, D-133), and both add work per read and per write: a target must be met with room to spare. **The targets for reading count as met only after the read gate's read rules are measured** (D-134), in the load test of the whole system (D-185; [C12](3-components/c12-read-gate.md#speed)) |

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
| Other kept values, the analytical copy, the doors out | p99 ≤ **5 seconds** behind in normal work, ≤ 1 minute during a batch; caught up ≤ 10 minutes after a burst. For the doors out, measured on our side only — a wait the outside imposes, their own limits, or the ceiling counted apart (D-213; [C11](3-components/c11-doors-out.md#limits-and-kinds-of-kernel)) |
| Migration, Nusantara | Three years in one weekend, about 40 actions a second ([Q-25](3-components/c4-write-gate.md#open)) |
| Migration, the insurer | A wave of 300,000–400,000 policies per weekend; with about 500 actions per policy (an assumption), **≥ 1,000 actions a second** in the bulk mode |
| An idle organisation | No memory; disk only |
| Waking from idle | First answer ≤ **5 seconds** |
| A noisy neighbour | While one organisation migrates or runs a heavy report, the others stay within their targets |
| Peaks at the same time | Month-end reports of 1,000 organisations on one night, done in ≤ **8 hours** |
| Rebuilding derived storage — "can be dropped and rebuilt" holds only if rebuilding is quick | Nusantara ≤ 1 hour; the insurer ≤ 24 hours |
| Reliability | **No confirmed action is ever lost**, also when a machine fails; recovery after a machine fails ≤ 15 minutes; recovery to any point in the last 30 days |
| *The paths of the other components (D-243), every number an assumption ([§4](4-cross-cutting.md#targets-for-the-paths-with-none)):* **One whole request at the doors in** | The doors and identity's check add **≤ 50 ms** (p99) to the core's target; the read gate counted in the targets for reading |
| A message from outside | As one whole request: it is writing through a door |
| A reaction | Set off by an action: **≤ 5 seconds**, as the other followers of the stream; set off by time: **the next tick (1 minute) + 5 seconds** |
| Waking an agent | ≤ 5 seconds, on our side only, as the doors out (D-213) |
| Installing a module version | **The cut holds writing ≤ 1 second**; the behaviour-change report, in the preparation, as a heavy report: Nusantara ≤ 1 minute, the insurer ≤ 1 hour; the whole preparation as rebuilding derived storage; the clean-up holds nothing, with no bound (D-245; [§4](4-cross-cutting.md#closing-of-the-cross-cutting-section)) |
| Erasing one person's data | Every derived storage rewritten within **1 hour**; **a group** (D-229) rewritten in one pass, within the time of rebuilding derived storage (D-244; [§4](4-cross-cutting.md#closing-of-part-f)) |
| Export, relocation, recovery to a point in time | As rebuilding derived storage: Nusantara ≤ 1 hour, **the insurer ≤ 24 hours** — rare; a failed machine is taken over by the standby within 15 minutes |
| The chain checked again | On start, the open segment and the links only; **every closed segment within 7 days**, in the background |

**Three outcomes**

| Outcome | Meaning |
|---|---|
| **Met** | The target is reached |
| **Missed** | At most 3 times slower than the target |
| **Failed** | More than 3 times slower **after tuning**, or worse than the growth of data |

The factor 3 is coarse — fair for writing and light reads, perhaps tight for heavy reads, which depend on hardware — and kept for one simple rule for all. **The three outcomes hold for the targets of D-243 too** (D-244; [§4](4-cross-cutting.md#closing-of-part-f)).

**A target is never met by changing the meaning** — results identical to the reference calculator, facts only added, two times, a write gate that never judges with a value behind (D-115).

**Growth**

| Path | Must not |
|---|---|
| A light read | Become slower as the total of data grows: flat from Nusantara to the insurer |
| A work list *(D-119)* | Grow with the total of data — only with the items that meet its condition |
| Writing | Become slower as the total of data grows, or with the length of one item's history: a backdated change on a 30-year policy about as fast as on a new one |
| A history read | Grow faster than that item's history |
| A heavy report | Grow faster than the data it really touches |

**Failure criteria**

| # | Path | Failed if |
|---|---|---|
| 1 | **Correctness** | **One** result differs from the reference calculator or a conformance case |
| 2 | **Writing** | p99 > 1 second, or throughput below about 55 actions a second (the base peak) |
| 3 | **Kept values not keeping up** | Updating the values read by the write gate takes most of the time of writing |
| 4 | **Light or medium reads**, work lists and searches *(D-119)* | Light > 250 ms, or medium, a page of a work list, or a search > 1.5 seconds |
| 5 | **Heavy reads** | The insurer's valuation > 4 hours, or Nusantara's report > 60 seconds |
| 6 | **Reading rights in two layers** | Checking rights adds more than 50% to the cost of a read or a report |
| 7 | **Followers of the stream** | At the base load, the lag keeps growing and never catches up |
| 8 | **Migration** | Nusantara below 40 actions a second, or one insurer wave not done in two weekends |
| 9 | **Many organisations** | An idle organisation holds memory, waking takes > 30 seconds, or a noisy neighbour breaks another's targets |
| 10 | **Rebuilding derived storage** | Nusantara > 3 hours, or the insurer > 3 days |

For reliability, losing one confirmed action is a failure that cannot be traded; recovery after a machine fails > 1 hour, or no recovery to a point in time, is a failure (part S7).


Sources: [Nielsen Norman Group, response times](https://www.nngroup.com/articles/website-response-times/); [CAQH CORE rule 156](https://www.caqh.org/hubfs/drupal/core/phase-i/policy-rules/156-v5010.pdf); [CFO.com on APQC's monthly close](https://www.cfo.com/accounting-2/2018/03/metric-month-cycle-time-monthly-close/).

### Not fixed by this specification

**Some matters get a surer answer from a prototype or a measure than on paper** — numbers, the visual design and interaction, the exact writing of a form whose principle is fixed, heuristics. **This specification deliberately does not fix them**; each is fixed by a decision before the system relies on it:

| Matter | From |
|---|---|
| The exact grammar of the writing of formatted text | [C13 text](3-components/c13-presentation/03-text.md#formatted-text) (D-259) |
| The limit of size for every value of text — its number, which must fit a document's text (D-274) | [C13 text](3-components/c13-presentation/03-text.md#formatted-text) (D-259); [C13 evidence](3-components/c13-presentation/07-documents-issued.md#evidence) |
| How an imported file is split into clauses | [C13 text](3-components/c13-presentation/03-text.md#import-and-proof) (D-264) |
| The limit of rate of "check only" while typing; the most items in one confirmation of a list | [C13 meeting the gates](3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates) (D-279, D-280) |
| The heuristics of the generated base — default order and labels | C13 part D |
| The targets of speed for a view | C13 part I |
| The details of interaction and the visual design | C13 part J |
| The life of a confirmation under WCAG's rule of timing | [§5 the web shell](5-technology.md#the-web-shell) (D-309) |
| The waiting period of a recovery by the registry | [C7](3-components/c7-identity.md#the-life-of-an-identity) (D-319) |
| The exact form of the page description, versioned with the shell (D-347) | [C13 concept](3-components/c13-presentation/01-concept.md), point 3 (D-252) |
| The life of an invitation; the life of a person's token, and logging out; how the wait after a failed passkey grows (D-343) | [C7](3-components/c7-identity.md) |
| The longest and the default life of a chat task with no workflow (D-343) | [C7](3-components/c7-identity.md#agents-and-outside-systems), point 1 |
| The content of the base modules — the parts of their kinds of action, identity's among them — written with the birth package; their addresses final before freezing (D-342, D-343) | [C2 base modules](3-components/c2-model-store/11-base-modules.md) |
| The format of the signature of a release — checkable offline with a common tool | [§5 releases](5-technology.md#releases) (D-303, D-304) |
| Whether a document issued must also be PDF/UA, and how, with PDF/A | [§5 documents issued](5-technology.md#documents-issued) (D-302) |
| The shape of the operator's webhook call; how often another installation's health is watched (D-354) | [C11](3-components/c11-doors-out.md#its-doors), doors 7, 8 |
| Who brings in a statement of recovery (D-354) | [C7](3-components/c7-identity.md#its-doors), door 14 (D-319) |
| What tells the doors in that a page changed — the push of "this page changed" (D-354) | [C13](3-components/c13-presentation/01-concept.md#its-doors) (D-279) |
| The answers of sending a package, a draft or an offer, and what fetching the items waiting in Community OS is given (D-354) | [C11](3-components/c11-doors-out.md#its-doors), doors 1, 2, 4 |
| Which component carries an export to the person's own door (D-354) | [C12](3-components/c12-read-gate.md#its-doors), door 13 |
| The closed list of schemes of `body_signature` — of signing a body, at least one with a shared secret over a time and the body (D-355) | [C7](3-components/c7-identity.md#agents-and-outside-systems), point 4; [C11 channels](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call), point 2 |

## Open

No open question.

## Notes

- The specification is written at the level of behaviour, not implementation detail, and within a time limit.
- **Not here:** how the targets are measured and what follows for the build when one fails, the test of an outside agent, and the evidence and stage of each matter above — in [the implementation guide](../implementation/3-testing.md).
