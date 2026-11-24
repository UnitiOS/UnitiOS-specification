# C1 — Kernel

*Component file, started 28 Oct 2026. The kernel's place in the system: [§2 Components](../../2-architecture.md#components) (D-20). Its paths: [§2 Main paths](../../2-architecture.md#main-paths) (D-30).*

## Contents

The specification of the component, one file per part, in reading order. *Split from one file on 3 Nov 2026; the text was moved unchanged.*

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Definition and purpose](01-concept.md#definition-and-purpose); [What may enter](01-concept.md#what-may-enter); [Files](01-concept.md#files); [Conversations with agents](01-concept.md#conversations-with-agents); [Machine data](01-concept.md#machine-data); [A small kernel](01-concept.md#a-small-kernel) |
| [`02-boundaries-and-life-cycle.md`](02-boundaries-and-life-cycle.md) | [What one organisation is](02-boundaries-and-life-cycle.md#what-one-organisation-is); [Kinds of kernel](02-boundaries-and-life-cycle.md#kinds-of-kernel); [Life cycle](02-boundaries-and-life-cycle.md#life-cycle); [Personal data and redaction](02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| [`03-content.md`](03-content.md) | [Action and fact](03-content.md#action-and-fact); [Fact kinds, values, and entities](03-content.md#fact-kinds-values-and-entities); [Reading at two times](03-content.md#reading-at-two-times); [Relation to the model](03-content.md#relation-to-the-model); [Example: one day in Nusantara](03-content.md#example-one-day-in-nusantara) |
| [`04-doors.md`](04-doors.md) | [Doors](04-doors.md#doors) |
| [`05-physical-form.md`](05-physical-form.md) | [Physical form](05-physical-form.md#physical-form); [Replication and the standby machine](05-physical-form.md#replication-and-the-standby-machine) *(D-153, D-154)* |

## Open

### Q-05 — How the kernel stays fast as facts grow

Moved from [§2](../../2-architecture.md#open) when the joint session on storage and speed was planned (8 Nov 2026). How does the kernel stay fast as facts grow (storage, incremental evaluation, projections)? The PoC was never tested with large data. Measured, not only analysed (D-49): a load map per component, then a thin slice at Nusantara's size and a large insurer's. Shared with C3. Answered in the joint session, by its [plan](#plan-of-the-joint-session-on-storage-and-speed) (D-111), and closed in its part S9.

### Discussion plan

Agreed by Fareza on 28 Oct 2026 as the order of the kernel discussion. It may change as the discussion goes; topics may be answered early or added.

The order runs from the abstract to the concrete — concept → boundaries → content → doors → physical form → closing — so that every later decision is checked against the earlier ones, other components depend only on the kernel's doors and not on its storage, and technology serves the requirements instead of shaping them.

**A. Concept** — decided on 28 Oct 2026 (D-32 – D-37); see Specification.

**B. Boundaries and life cycle** — decided on 28–29 Oct 2026 (D-38, D-40 – D-42; D-39 in §2); see Specification.

**C. Content** — decided on 29 Oct 2026 (D-43 – D-46); see Specification.

**D. Doors** — decided on 29 Oct 2026 (D-48); see Specification.

**E. Physical form and scale** and **F. Closing** — postponed by D-47: discussed after the graph and the evaluator. *Since D-111:* **one joint session on storage and speed**, with the evaluator (C3), the numbers of the write gate (C4), and the graph's part F (load and technology, D-91), by the [plan below](#plan-of-the-joint-session-on-storage-and-speed), which replaces the topics E1 – E4 and F1 – F3 listed here before. Its result for the kernel is written in two new part files of this folder: physical form, and closing. Before the physical design is locked, a **thin slice** (the kernel, the write gate, and a little of the evaluator) is measured with data of Nusantara's size and then of a large insurer (D-49). *Since D-124:* the insurer's size is reached only as a curve above Nusantara's volume; its full test is due before v1 is offered to a large organisation.

### Plan of the joint session on storage and speed

*(D-111)* Agreed by Fareza on 8 Nov 2026. This session differs from the earlier ones: it measures, builds small prototypes of the core, and decides part of the technology — under looser rules of testing for this session only (D-112), with most of §5 moved here (D-113).

**Principles of the session**

| # | Principle |
|---|---|
| 1 | **Targets first, then analysis, then measuring, then deciding.** Nothing is measured before its target and its failure criterion are written down |
| 2 | **Three layers, with no compromise between them** (proposed by Fareza): the **logical layer** — facts with two times, actions, the kernel's doors — follows the needs of the system, people, and agents; it is decided and is not changed here. **The storage of truth** (the log) follows the machine, within the limits of safety and lasting. **Derived storage** follows the machine alone, and can be dropped and rebuilt |
| 3 | **Three needs of access**, served apart where measuring demands it: **appending** to the log; **transactional reading**, never behind for the write gate; **analytical reading**, which may be behind if the answer is marked (D-102) |
| 4 | **Tests under D-112**, only for the core already designed: the kernel, the write gate, the evaluator, the graph's compiler |
| 5 | **Two steps:** Nusantara's size first, then the insurer's (D-49). *Since D-124:* the second step is a curve above Nusantara's volume on the one machine available; the insurer's scale is an estimate |
| 6 | **What is proved:** that the core of the architecture holds in speed and scale — not the whole architecture. Reactions, agents, and doors are not tested here; the paper test across the main paths follows the session (D-91). *Since D-125:* stated as three questions, in the [result of part S4](#result-of-part-s4--the-test-bench) |
| 7 | **A test of feasibility** *(D-116)*: the decisions of the components are inputs, not held sacred. The session may challenge a mechanism through the levels of what is reopened ([§6](../../6-implementation.md#targets-and-failure-criteria), levels 1–4), never the meaning (level 5) |

**The limits of the storage of truth** (principle 2), named by Claude and agreed: facts only added, and that enforced, not only hoped for (D-37); redaction of a value in v1 (D-55), which formats that cannot be changed make hard; export and relocation that can be verified (D-58); lasting for decades and easy to move, with as little reliance on outside systems as possible; and the warning of the first design that the kernel cannot be fixed later ([relation to the first design](#relation-to-the-first-kernel-design)).

**Parts**

| Part | Main question | Content | Result |
|---|---|---|---|
| **S1. Reference loads and targets** | How fast and how large, and when has the architecture failed? | The insurer's profile, written in [§6](../../6-implementation.md#testing) with the other reference loads; how many questions a day people and agents ask (D-107); many organisations on one infrastructure; targets per path — above all the writer waiting for the write gate and a person waiting for an answer — migration of about 40 actions a second (Q-25 in [C4](../c4-write-gate.md#open)), and how far a follower of the stream may fall behind. **Failure criteria, and which decision is reopened if each fails** — for example: storing one at a time with the order guard too slow → the order (D-48, D-97); kept values not keeping up with writing → D-106; storage by fact too slow even with projections → the kernel's form of storage, never its meaning | Targets and failure criteria. **Done 9 Nov 2026:** reference loads (D-114) and targets and failure criteria (D-115), in [§6](../../6-implementation.md#reference-loads) |
| **S2. The shape of the work and its techniques** | For every path with a target, which layer serves it, who does the work, and with which technique? | *Restructured by D-116:* **by the paths of the targets** (D-115), so that the list is complete — (1) writing one action, (2) light and medium reads, (3) heavy reports, now and past, (4) following the stream of changes, (5) migration in bulk, (6) many organisations, (7) rebuilding derived storage, and **last (8) the unit of the storage of truth**, derived from the needs of the others plus safety, redaction, and export. Each path gives candidate techniques, rough numbers, precedents (products named only as proof that a technique works, not as a choice), and hypotheses. The six questions first listed here — the unit of the storage of truth; who joins two properties at once ([door 3](04-doors.md#doors)); the evaluator in memory or rules translated, and which filters the kernel may run ([C3](../c3-evaluator.md#concept-and-boundaries), discipline 2); who owns an analytical copy; where kept values and timelines are stored (D-106); the grain of the read set and when hot items are queued (D-97) — all fall within the paths, with what had been left out: what counts as cheap ([C3](../c3-evaluator.md#honest-answers)), idle organisations, heavy reports at a past time, and whether kept values are updated inside the transaction of writing | Hypotheses to measure. **Done 10 Nov 2026** (D-117): [result below](#result-of-part-s2--hypotheses-to-measure) |
| **S3. From techniques to products** | Which products run the techniques of S2 well, and pass the principles of the system? | *Narrowed by D-116.* Per layer and need of access: the storage of truth, transactional reading, analytical reading (one engine for all, or separate engines), the graph (structures in memory or a graph database), the language. Filter: deterministic, only added, two times, enterprise reliability, as little reliance on outside systems as possible, an ecosystem and people who know it. First candidates already named: PostgreSQL behind the kernel's own interface, and XTDB, with the first design's reason weighed again ("versioned per statement, not per document"); open to others where the filter gives a reason. **One loop back to S2 is allowed**, for one path only, if no product runs its technique well | Two or three finalists per choice. **Done 13 Nov 2026** (D-120 – D-123): two whole stacks instead, and two languages — [result below](#result-of-part-s3--two-stacks-to-measure). *Narrowed in S4:* one stack measured and one language tried (D-125, D-126) |
| **S4. The test bench** | With what is it measured, and how is it known to be right? | A generator of synthetic data, written as modules, for Nusantara and the insurer (a test kernel never copies real data); **the judge of correctness:** the standard's conformance cases and its reference calculator — fast but different is a failure; measuring tools; how much of the graph's compiler the thin slice needs — a small prototype compiler, or a minimal model written by hand; *added by D-123:* **the small check of the language** — its question, time limit, and failure criterion written before it starts | Shared tools (D-112). **Done 13 Nov 2026** (D-124 – D-128): the bench, its limits, and the session narrowed to one prototype — [result below](#result-of-part-s4--the-test-bench) |
| **S5. The thin slice at Nusantara's size** | Do the core paths meet the targets? | Writing: the order guard, checking in parallel, "still valid?"; transactional reading; kept values updated per action; following the stream of changes; a heavy report at two times; *added by D-119:* a work list, a search, and reading one's own writes ([reading needs added after S2](#reading-needs-added-after-s2)) — for every finalist *(since D-125 and D-126: for stack B only, in Rust, with the small compiler in front; the three needs added by D-119 are decided by analysis and not measured here)* | Numbers for the stack measured |
| **S6. The insurer's scale** | Does the core hold where two times press hardest? | Long histories and backdated changes; hot items (a policy's cap read by every claim); data that does not fit in memory; the bulk mode of migration; many organisations; the cost of the second layer of reading rights for a large report (D-107) *and, added by D-119, for a long work list*. *Narrowed by D-124 and D-125:* on the one machine available — two sizes above Nusantara's volume, for a curve; the insurer's scale becomes an estimate, and its full test a duty before v1 is offered to a large organisation | An estimate from the curve |
| **S7. Physical form and reliability, per layer** | How is the data stored and kept at the level of an enterprise? | Tables, indexes, partitions (per organisation, per area, per time), archive of old history; an index on outside identifiers (D-81); *added by D-119:* the search index and the indexes by action, rewritten on a redaction where they hold values; **redaction in the storage of truth**; backup, recovery to a point in time, replication, upgrades without stopping, encryption; export and relocation that can be verified (D-58); *added by D-116:* **the storage of attachments** (about 25 GB a day for the insurer), which had no place in the plan before. *Since D-125:* designed on paper; its tests — cutting the power, crashes, replication — are run during implementation | The kernel's physical design. **Done 24 Nov 2026** (D-153, D-154), at the level of principles and shape: [physical form](05-physical-form.md) |
| **S8. The stack** | Which stack does v1 use? | The language, the storage per layer, the graph's technology, tooling (D-113) — *since D-125 – D-127:* the language confirms Rust if its gate passed (it did, D-129); the storage is chosen between the two stacks **mainly by analysis**, with the numbers of stack B and stack A as the written fallback; the graph is structures in memory; the module format that proved itself enters the specification; how the API and MCP are produced only checked for feasibility, its detail with C6; access to language models closed briefly, since agents run outside v1 (D-08) | Q-15 answered |
| **S9. Closing** | What is left to close? | What the PoC leaves — which frame is reused, which parts are rewritten (Q-16); minimal mechanical tests: conformance examples, guard tests, a replay that gives identical results; consistency: everything deferred to this session in the kernel, the graph, the evaluator, and the write gate answered, Q-05 closed. **Not here:** closing the graph as a whole, which waits for its part E with C10 (D-91) | Q-16 answered; this file complete |

**Not kernel topics** — parked when they come up, and noted for their owner: the current state, projections, and the speed of computing reports (C3 evaluator); what a change affects (C3 evaluator, D-109; C9 withdrawn); judging business rules and proof of approval (C4 write gate); who may read what (C12 read gate); login and secrets (C7 identity).

**Rules of the discussion:** one part at a time, each closed with a clear list of decisions; every proposal checked against the standard and against the reasons of the first kernel design, with facts and assumptions marked; recorded at the end of each part when Fareza asks. *Loosened by D-116:* one loop back from S3 to S2 (see S3).

### Result of part S2 — hypotheses to measure

*(D-117)* Discussed on 9–10 Nov 2026. **Hypotheses proposed by Claude and accepted by Fareza to be tested** — not agreed as final. They are judged in S5 and S6, by numbers against the [targets](../../6-implementation.md#targets-and-failure-criteria) (D-115). **Every rough number here is Claude's assumption**, not from a source, unless marked. Products are named only as precedents that a technique works; products are chosen in S3.

**Paths 1–7**

| Path | Hypothesis | Rough numbers (assumptions) | What can go wrong | Measured |
|---|---|---|---|---|
| **1. Writing one action** | Only three steps are held in order: "still valid?", numbering, durable storing; checking runs in parallel (D-97). **Two techniques measured side by side:** A — one transaction per action with a lock, as the PoC; B — **a single writer per kernel** that orders checked actions in memory and stores them **in groups**, one wait for disk and copy per group (precedents: Datomic's transactor, TigerBeetle, LMAX). Consensus over many machines dropped: it needs many machines, against one large server and little reliance on outside systems. **Kept values read by the write gate live in the evaluator's memory, outside the disk transaction**, updated in order right after each group is stored; the gate waits for the evaluator's position, so it never judges with a value behind (D-106); copied to disk periodically. The grain of the read set stays as decided (D-97); when hot items are queued is a number set after measuring | One wait for disk and copy about 1–3 ms. A: about 300–1,000 actions a second at most — 200 may pass thinly, migration at 1,000 likely fails. B: thousands. An action touches about 5–50 kept values, well under 1 ms in memory | A backdated correction on a 30-year policy: a wide read set that collides often — the hardest test of B. A single writer is a single point: a standby writer is needed (recovery ≤ 15 minutes) | A and B against the writing targets and migration; the wait for the evaluator's position against failure criterion 3 |
| **2. Light and medium reads** | Served from kept values in memory, or from the facts of one entity through **one per-entity index** — entity, property, valid time, position — like Datomic's per-entity index plus the second time. A past *T* as known now: from timelines; as known then: from that entity's facts. **What counts as cheap, for one item: always answered with the latest value** — if kept values lag, the evaluator waits briefly or computes from the facts; the mark "as of position *X*" appears only on large reports | A 30-year policy: about 500 actions × 10 facts = 5,000 facts; with the index a few to tens of ms | — | Flat from Nusantara's size to the insurer's; ≥ 1,000 reads a second while writing |
| **3. Heavy reports, now and past** | **The analytical copy: two-range cards** — every fact with valid from / until and known from / until, possibly several rows per fact after a backdated change (precedent: XTDB); reading at two times becomes a range filter, fast in a **column engine**. The cards are derived: rewritten on a backdated correction, always rebuildable; the log stays only appended. **The split:** the kernel filters the facts in force at (*T*, *R*) and values as written (no rules, no conversion of units), and hands several properties at once **sorted per entity** — a variant of door 3; the evaluator computes in memory, **in batches of entities**. **Rules are not translated into SQL** — two readers of the rule language was the lesson of both prototypes — unless failure criterion 5 forces it. *D-148:* criterion 5 failed by computing, and the rules are still not translated — [who computes](../c3-evaluator.md#concept-and-boundaries). Reports run **on the copy machine** (behind ≤ 5 seconds, marked), so they do not slow writing. **Ownership:** cards are the kernel's; summaries the evaluator's. **What counts as cheap, for reports:** fresh by default; a kept summary used when current, marked "as of position *X*, *n* relevant new facts"; the limit "too costly" counted in work, not seconds (D-102), its number set after measuring. *Added later in the discussion:* the column engine preferably **embedded in the application**, not a server of its own, for fewer systems to run — decided in S3 | Nusantara, three years, about 165 million facts: seconds. The insurer's valuation: filtering in minutes; about 1 ms per policy × 3 million ÷ 32 cores ≈ 2 minutes, **if** the formula is that fast | (1) Turning the six fact kinds — corrections of corrections, retracted corrections, redaction — into ranges with results **exactly** as the reference calculator; a kind that cannot become ranges is a finding. (2) Backdated corrections in a column engine, which dislikes changing old data (append, then tidy in the background). (3) The real valuation formula may be far heavier — a realistic sample formula in S4 | The report targets; on 30-year policies with backdated corrections; conformance cases on the cards |
| **4. Following the stream of changes** | Every follower keeps **a bookmark** (the position read) and resumes from it after a crash: nothing lost, nothing counted twice. The evaluator follows on the main machine, in memory, **never behind for what the gate reads**; the analytical copy follows on the copy machine, ≤ 5 seconds behind | 200 actions a second × 10 facts = 2,000 facts a second: small for both | **A giant action** — a backdated change of tariff on hundreds of thousands of policies — holds other writers waiting. A fix to test: the work split per entity across cores, the order kept per entity, totals merged at the end | The evaluator keeps up at peaks and in migration; the copy ≤ 5 seconds behind and caught up ≤ 10 minutes after a burst (an autodebit file of 100,000); how long a giant action holds writers |
| **5. Migration in bulk** | Technique B, stored in groups; values read by rules updated per action; other kept values and the cards **built at the end**, in bulk. **Imports and real writing run together** — replacing, as a hypothesis, the assumption that real writing pauses for each batch ([§2 Migration](../../2-architecture.md#migration)): for the insurer, claims would stop 48 hours every wave, and health claims come in at weekends too; most imports and real writes touch different policies, and collisions (product settings, group policies) are handled by "still valid?" and checking again | One wave: 350,000 policies × 500 actions = 175 million actions; a weekend ≈ 173,000 seconds → about 1,000 a second. All active policies: about 1.5 billion actions, **10–15 billion facts, about 1.5–3 TB before indexes** at 100–200 bytes a fact — about ten years of normal growth: **migration, not daily work, sets the insurer's size from the first day** | Checking per action too heavy at 1,000 a second (about 30 ms of CPU per check on 32 cores); imports and real writing colliding too often on what they share | ≥ 1,000 actions a second with full checking; the cards built at the end in reasonable time; real writing within its targets during an import |
| **6. Many organisations** | **One file or database per organisation** — operations on one organisation without touching the others nearly force it (precedent: Odoo Online); one shared database measured as the comparison. **Sleep:** a snapshot of kept values to disk, then released from memory. **Wake:** load the compiled model and the snapshot, replay the actions since. Organisations on **the same module versions share one compiled model** in memory (modules across organisations, a kernel for one) | At about 50 MB per active organisation: 10% of 10,000 active = 50 GB, fits in 256 GB; **all active at once** (1 January, month-end) = 500 GB, does not. Month-end: 50 organisations of Nusantara's size × about 10 minutes ≈ 8 hours one at a time, far less in parallel | A storm of waking on the same day; managing 10,000 files — backup and changes of format fully automatic; a noisy neighbour — a share of work per organisation, heavy reports on the copy | The fixed cost per organisation, in memory and on disk; waking, also many at once; one organisation migrating while the others keep their targets; the saving of the shared model |
| **7. Rebuilding derived storage** | Replaying one action at a time is too slow. **The per-entity index and the cards are built in bulk, in parallel**: the whole log read, sorted, written; **kept values computed from the cards per entity**, in parallel — allowed, since a kept value equals a calculation from the facts. **Built beside the old, then swapped at one position** — the same mechanism as preparing the next module set (D-106), not a new one. Snapshots serve recovery too, not only sleep. **Conditions of reactions are rebuilt at the position the reaction scheduler still needs**, then followed forward, so that no change of a condition is skipped — noted for [C3](../c3-evaluator.md#for-the-joint-session-on-storage-and-speed) and [C5](../../2-architecture.md#c5-reaction-engine-and-scheduler) | One at a time for the insurer: 1.5 billion ÷ 1,000 a second ≈ **17 days**. In bulk: reading 1.5–3 TB tens of minutes to an hour; sorting and writing the cards some hours; kept values about an hour — under 24 hours | Sorting billions of facts needs a large temporary disk; kept values lost with no old set to serve (a failed machine) — hence snapshots | The rebuilding targets; results **exactly** equal to those built by following the stream — also a proof of correctness; targets kept during a rebuild beside |

**Small organisations:** **one path for all organisations**, with no special path without cards; its cost for a small organisation is measured.

**Path 8 — the unit of the storage of truth.** Decided last, as the only layer that cannot be rebuilt. **Carried from paths 1–7:** fast reading per entity; two-range cards that can be built and updated, also after backdated corrections; readable from position *N* and copied to a second machine while running; billions of facts from the start, with fast bulk writing; cheap when small and separable per organisation; readable in full, in parallel.

| Option | Truth | Precedents |
|---|---|---|
| A. Journal | One record per action — who, when, why, approval, and its facts as one unit | Event sourcing |
| B. Ledger | One row per fact, plus the action's header | Most business systems |
| **C. Journal + ledger** | **The journal is the truth**; rows per fact are facts rearranged, written alongside | Datomic, XTDB: a log as truth plus derived indexes |

Weighed against the needs: A alone fails fast reading per entity; B writes about ten rows and their indexes per action, heavier for migration. Against [the limits of the storage of truth](#plan-of-the-joint-session-on-storage-and-speed): a journal makes "only appended, enforced" simple (a fingerprint per action), makes export of the journal the export of the truth, and its format can be simple and documented to last; B ties the truth to a database's tables. **Redaction is the journal's one large weakness** — a value buried in a record that may not change.

**Hypothesis C:**

| Layer | Content | Owner | Backed up |
|---|---|---|---|
| Truth | **The journal per action** — ordered by position, only appended, one per organisation | Kernel | Yes |
| Truth | **A value store** for values that may be redacted: the journal holds only a reference ("a sealed envelope"); redaction destroys the value, the journal stays whole, and the redaction is recorded as an action. A fingerprint is computed over the reference, never over a plain personal value ([C1, personal data](02-boundaries-and-life-cycle.md#personal-data-and-redaction)) | Kernel | Yes; its backups must follow a redaction too — for S7 |
| Facts rearranged | **The per-entity index** (the ledger) and **the two-range cards** (on the copy machine); *added by D-119:* the search index and the indexes by action; they may hold plain values, rewritten on a redaction | Kernel | No; rebuilt |
| Projections | Kept values, timelines, summaries ([D-118](../c3-evaluator.md#what-is-kept-ready)) | Evaluator | No; snapshots for sleep and recovery |

Only the journal and the value store must be guarded strictly. **Measured:** (1) the ledger written in the same transaction as the journal, or following with the recent tail held in memory (as Datomic); (2) in migration, the ledger built later in bulk; (3) all values in the value store — simpler and safer, one more step per read — or only those the graph marks as personal — faster, resting on correct marking; (4) the size of the journal, expected below the 1.5–3 TB of facts, since the action's header is not repeated per fact. **Kept open:** B with appending enforced, if measuring shows it far simpler and fast enough; its weak points stay export and lasting. **Not a product choice:** the journal as a table in a database or a file of its own is for S3. *Claude's own criticism:* C means two writes per action, more complex than B; the value store adds a part to guard, but redaction is in v1 (D-55), so the complexity cannot be avoided, only placed.

**What would change if confirmed** — mechanisms, levels 1–4 of what is reopened, changed only at the closing (S9): kernel door 1 accepts **a group of actions** with the same order guard; door 3 gains a variant handing several properties sorted per entity; the evaluator becomes a long-lived process holding memory per organisation; the steps of migration ([§2](../../2-architecture.md#migration)).

**Inputs for S3:** the column engine embedded; choices that run both in the cloud and on own servers (Q-32); open source as the default proposed (Q-33); built by coding agents ([§6 Notes](../../6-implementation.md#notes)) — **a consideration, not a binding limit**; growth ([§5 Notes](../../5-technology.md#notes)); *added by D-119:* a technique and product for **the search index**, with Q-34, and where ready lists live in memory ([below](#reading-needs-added-after-s2)). *Taken up in S3:* the [result of part S3](#result-of-part-s3--two-stacks-to-measure); Q-32 and Q-34 answered there (D-120, D-122).

### Reading needs added after S2

*(D-119)* Four needs of reading missed by paths 1–7, found by Claude and agreed by Fareza on 13 Nov 2026. Like the result of S2, **hypotheses to be measured**; the targets are in [§6](../../6-implementation.md#targets-and-failure-criteria).

| Need | Already covered | Added | Owner | Measured |
|---|---|---|---|---|
| **1. Work lists** — many items now, filtered and sorted by **computed** values, one page at a time: "claims waiting for my approval, oldest first". The most common screen of a business system; a person waits | The meaning: a question whose answer is a table ([C3](../c3-evaluator.md#the-questions-that-can-be-asked)) | **A fourth kind of read**, with its own target. For lists **named in a module**, a **ready list** in the evaluator: the entities that meet the list's condition now, with the values it sorts by, updated while following the stream — **the same mechanism as the timelines of conditions of reactions**, no new one. A list asked freely takes the path of heavy reports. The kernel cannot help: it filters only written values | Evaluator (a projection) | S5; S6, with the cost of the second layer of reading rights on a long list |
| **2. Reading one's own writes** — after approving a claim, the work list must not still show it | One item: always the latest value (path 2) | A reader may ask **"answer at least as of position *N*"** — the position the write's answer already carries; the evaluator waits until its source reaches *N*, or chooses another source. A concrete form of the third check of choosing the source ([C3](../c3-evaluator.md#what-is-kept-ready), point 5); needed for lists, the copy machine, and the doors out, which may be ≤ 5 seconds behind | Evaluator | S5 |
| **3. Search by written values** — part of a name, part of a policy number; people at a search box, agents ("find customer Budi") | An exact lookup by an outside identifier (D-81, S7) | **A search index** over written values, for properties a module's author marks as searchable; at the latest *R* only — a search at a past time takes the cards. **Two conditions:** rewritten on a redaction, as the per-entity index; **searching is reading** — a match on a property closed to the asker never appears, or a search would reveal it. How far search goes in v1: decided below (D-122) | Kernel (facts rearranged) | S5; its physical form in S7 |
| **4. Indexes by action** — "what did agent X do today": **people supervising agents** is central to Uniti | By request key: a door already required (D-28), its technique a simple index from key to position; by time: none needed, as the recorded time rises with the position | **Two small indexes: (actor, position) and (kind of action, position)** — one row per action, about 400,000 a day for the insurer. Read only through the read gate: who may read an agent's actions is a read rule | Kernel (facts rearranged) | S5 |

*Changed by D-125:* work lists, reading one's own writes, search, and the indexes by action are **no longer measured in the thin slice**. Their techniques are common, so they are decided by analysis and the risk is written down; their targets stay, and are checked in the load test of the whole system ([§6](../../6-implementation.md#testing), stage 3).

All four pass the test of derived storage: dropped, every answer stays the same, only slower. **They add work** to rebuilding (path 7) and to redaction (points 1 and 3 of the needs hold values). **For the read gate** ([§2 C12 notes](../../2-architecture.md#c12-read-gate)): a count ("143 claims waiting") can reveal rows closed to the asker, and rows removed after a page is cut leave pages uneven — so filtering comes before counting and before paging.

**Search in v1** *(D-122, answers Q-34)*, agreed by Fareza on 13 Nov 2026: an exact match, a match by the start of a word, and a match by a part of a word ("budi" finds "Budiman"). **No tolerance of typing errors** ("bdui") in v1. Both stacks of [part S3](#result-of-part-s3--two-stacks-to-measure) do this with their built-in search, with no added engine. Tolerance of typing errors can be added later, since the search index is derived storage.

### Result of part S3 — two stacks to measure

*(D-121)* Discussed on 13 Nov 2026. Like the result of S2, **finalists to be measured**, not a final choice: the stack is chosen in S8, by numbers. Every product passes the two filters of [§5](../../5-technology.md#specification) (D-120). Product facts and their sources: [Notes](#product-facts-checked-for-part-s3-13-nov-2026).

*Narrowed in part S4, the same day:* **stack B is measured and stack A is the written fallback** (D-125); **the language is Rust, tried directly** (D-126) — see the [result of part S4](#result-of-part-s4--the-test-bench). The text below is kept as decided in S3, with the changes marked.

**How deep "custom" goes.** Fareza had considered a database built for Uniti alone, and asked whether that still makes sense. A database seen as five layers:

| Layer | Content | Specific to Uniti? | Built by us? |
|---|---|---|---|
| 1. Data model | Facts, two times, only added, the kernel's doors | **Yes** | Yes — the kernel, already designed |
| 2. Format of the truth | The journal per action | **Yes** | Yes — small and simple, since it is only appended |
| 3. Indexes and search | The per-entity index, a column engine for reports, search | No | No — existing engines |
| 4. Storage engine | Writing to disk safely; surviving a crash or a loss of power | No | No — the hardest layer; a fault here loses data |
| 5. Operations | Replication, backup, recovery, upgrades without stopping | No | Stack A: no. Stack B: assembled by us |

- **A fully custom database (layers 1–5) is out of v1.** With coding agents the code is cheap; the proof that data is never lost is not. The risk would sit exactly where "no confirmed action is ever lost" allows none.
- **Custom stays where Uniti is specific** (layers 1–2). No existing database fits those; layers 3–5 are the same for everyone.
- **The door stays open:** an engine that measuring shows to be the bottleneck can be replaced by our own later, one at a time, behind the kernel's doors.

**Finalists are whole stacks, not a list per choice** — *changes the plan's "two or three finalists per choice":* per choice the combinations multiply, and the thin slice is measured for every finalist.

| Need | Stack A — PostgreSQL at the centre | Stack B — a journal of our own and embedded engines |
|---|---|---|
| Truth: the journal per action | A PostgreSQL table, locked as only appended | **A journal file of our own.** Measured beside it: the journal as a table in SQLite, where no code of ours touches the disk |
| Truth: the value store | An ordinary table | SQLite |
| The per-entity index, the indexes by action | Tables and indexes | SQLite; **RocksDB in reserve**, entering only if SQLite fails at the insurer's scale |
| Heavy reports (two-range cards) | DuckDB, embedded | DuckDB, embedded |
| Search (D-122) | PostgreSQL's built-in search | SQLite's built-in search |
| Replication, backup, recovery | PostgreSQL's built-in | Assembled by us: the journal sent on to the standby machine |
| Many organisations | One database per organisation | One folder per organisation |
| The graph | Structures in memory, no graph database | The same |

- **DuckDB is the same in both** on purpose: the stacks then differ only in the storage of truth and its indexes, the prototype is smaller, and the comparison is fair. DuckDB holds only derived storage, so a change of its file format between versions costs a rebuild, nothing more.
- **The graph, structures in memory:** the model graph is small — hundreds to thousands of nodes; its shape is decided ([C2, shape](../c2-model-store/02-shape.md)); a graph database would be one more system to run, with no clear gain.
- **Dropped:** XTDB — its licence (MPL 2.0) is not permissive, and its company has been acquired; kept as a source of ideas (the two-range cards). Closed products and products under other licences fall to filter 1.

**Where each stack is weak, and how it is measured**

| Stack | Weak point | Measured by |
|---|---|---|
| A | Thousands of databases in one server: each has its own catalog, and connections are hard to pool. No official limit, but costly to operate | The fixed cost per idle organisation; 1,000, then 10,000 organisations |
| B | SQLite at the insurer's scale (1.5–3 TB) is beyond its makers' own advice, which is client/server at the scale of terabytes | The insurer's index in SQLite; if it fails, RocksDB enters |
| B | A journal file of our own: we must guarantee that data is really on the disk | Tests of cutting the power and of crashes in the prototype; the journal as a SQLite table as the comparison |
| B | Moving to the standby machine when the main one fails: never two writers at once | Not set yet; replication is in S7 |

**Fareza leans to stack B** — a direction, not a decision. *Decided by D-151:* **stack B for v1**, stack A the written fallback — [§5](../../5-technology.md#specification). *Changed by D-125:* stack A is no longer measured beside it. B is measured; A is the written fallback, tried only if B fails a target; the choice in S8 rests mainly on analysis, with the risk written down. Of the ways of measuring in the table above, only what this machine can reach is done in the session; the rest — thousands of organisations, SQLite at terabytes, cutting the power and crashes — waits for implementation and the load test of the whole system. *Before:* A measured beside B as the comparison, the choice following the numbers — A may prove fast enough and far simpler, since its layers 3–5 are done.

**The language** *(D-123)*

What the core — the kernel, the write gate, the evaluator — asks of its language: fast arithmetic in **exact fractions**, which the standard requires (VALUE-4, CALC-20); all cores used at once; very large data held in memory without stalls; clean bindings to SQLite and DuckDB; written well by coding agents, and easy to install on an organisation's own servers.

| Language | Judgement (Claude's) | Status |
|---|---|---|
| Python | Used by the PoC and the reference calculator; too slow for the evaluator, weak in parallel work | Out for the core; kept for test tools |
| TypeScript | Hard to share a large memory across cores | Out |
| Java, C# | Able and mature; more memory per item, and a separate runtime to install | Out, to keep the focus |
| **Go** | Simple, easy to read, written fluently by coding agents, one program file. A garbage collector: with hundreds of GB in memory it may cost CPU and stall at times. A small cost per call into SQLite and DuckDB | Finalist — the challenger. *Since D-126:* not tried now; the first alternative if Rust fails its gate |
| **Rust** | The fastest and the leanest in memory, no garbage collector; its strict compiler refuses many kinds of fault before the program runs. Harder for a person to read, slow to compile, fewer people know it | **Finalist** — the main candidate. *Since D-126:* **tried directly** |

- **Why Rust first** (Claude's recommendation): stack B builds the core of a database — a journal, a single writer, large data in memory — which is where Rust is strongest; and a strict compiler is one more guard when coding agents write the code.
- **Not decided from theory:** no good public data was found on Go with memory of this size. So **a small check first**: the same mini evaluator written in both — exact fractions, a few kinds of rule, millions of values in memory — measuring speed, memory, stalls, and how smoothly coding agents build it. Its question, time limit, and failure criterion are written in S4 before it starts (D-112). *Changed by D-126:* Go is not tried; the check becomes **a first gate for Rust alone**, with the same content and thresholds ([result of part S4](#result-of-part-s4--the-test-bench)).
- **Then the thin slice for stacks A and B is written in the winner** — two prototypes, not four. *Changed by D-125:* one prototype, for stack B.
- **Fareza supervises through tests and results and does not read the code** ([§6 Notes](../../6-implementation.md#notes)), so Go's ease of reading weighs little. Claude's reading: the community contributes modules, not code of the core, so how many people know the language matters less than in an ordinary project.
- **The language of the doors in** (API and MCP) is decided with C6; official MCP SDKs exist for both finalists, so neither choice is blocked.

**Compared with the plan of S3.** Covered: the storage of truth, transactional reading, analytical reading (a separate engine, embedded), the graph, the language. The loop back to S2 was not used. **Outside the plan, named openly:** (1) finalists as whole stacks, not per choice; (2) the language chosen by a small check before the thin slice, not at the end of the session — S8 only confirms; (3) that check is a new check under the looser rules, specified in S4.

### Result of part S4 — the test bench

*(D-124 – D-128)* Discussed on 13 Nov 2026. This part also **narrowed the whole session**: Fareza saw the stage widening into a project of its own, while six components are not designed yet, and asked that it be set against the whole system again.

**What the session must answer** *(D-125)* — three questions, as Fareza restated the purpose of the stage:

| # | Question |
|---|---|
| 1 | Can the language and the technology be used? |
| 2 | Do the components already designed run together, with correct results? |
| 3 | Is the speed reasonable against the [targets](../../6-implementation.md#targets-and-failure-criteria)? |

Why now: the six components still to design stand on this core, so a core that cannot be fast is cheaper to find before them. Everything else waits; the load test of the whole system has its place during implementation ([§6](../../6-implementation.md#testing), stage 3).

**One prototype, one flow** *(D-125)*: module → small compiler → write gate → evaluator → kernel.

| Before | Now | Why |
|---|---|---|
| Two stacks measured side by side (D-121) | **Stack B measured; stack A the written fallback**, tried only if B fails a target. A or B is chosen in S8 **mainly by analysis**, the risk written down | Claude's judgement, by analysis: at the sizes this machine can hold both stacks pass, and they differ at terabytes, which cannot be tested here; B's main risk is backup and recovery built by us, which a prototype of speed does not measure. What is truly uncertain — the cost of exact fractions, kept values updated after a backdated correction, the write gate checking fast — is logic above storage, the same for either stack |
| Work lists, search, the indexes by action, and reading one's own writes measured in S5 (D-119) | Decided by analysis, the risk written down; their targets stay | Common techniques |
| Reliability tested in the prototype | Designed on paper in S7; tested during implementation | A test of crashes and replication is a project of its own |
| The compiler borrowed or left out | **A small compiler of our own is the front of the prototype**, tested alone first (D-127) | Fareza: the graph and the compiler must be tested too — language, technology, and whether they run, not only speed |

**The limits of the bench** *(D-124)*, stated by Fareza: no rented server, and no process that runs for days.

| Limit | Rule |
|---|---|
| Machine | **This one only** (checked 13 Nov 2026: 10 cores, 16 threads, about 48 GB of memory, a consumer SSD). Limited to 4 cores and 16 GB for Nusantara, the reference machine of [§6](../../6-implementation.md#targets-and-failure-criteria) |
| Time | **At most 3 hours per process.** Long work is done in pieces: the journal is only appended, so filling stops and goes on later; filled data is kept and used again |
| Long targets | Measured on a slice and computed — the valuation of 3 million policies from 30,000 — with the rate measured at several levels of filling, since it may fall as data grows |
| The insurer's scale | **An estimate from a curve, not a proof.** Sizes above Nusantara's volume, with memory limited so that the data stays about ten times the memory, as at the insurer |
| The full test | **An open risk with a trigger:** the insurer's scale on a reference machine is tested **before v1 is offered to a large organisation**. If it misses, only the technology of storage is reopened — it sits behind the kernel's doors |
| Headroom | The prototype's numbers are too good: the read gate and reactions are not measured in it (their correctness is run, D-133), and both add work per read and per write. A target must be met with room to spare. *D-134:* the targets for reading count as met only after the read gate is designed and its read rules measured |

Not provable on this machine: work in parallel on 32 cores (a curve from 1 to 10 only); files and databases at the scale of terabytes — the weak point of stack B; the real speed of writing and reading over billions of facts. **A or B is judged by the slope of the curve**, not by absolute numbers at a small size, where PostgreSQL is at ease.

**Six steps and their budget** *(D-125)*. The session had no limit of time before. In working days; Claude's rough estimates, cut after Fareza judged a first estimate of 30 days far too long — coding agents write the code, so what takes time is waiting for runs, chasing differences the judge finds, and Fareza's decisions.

| Step | Content | Budget |
|---|---|---|
| 1. The gate for Rust | The exact number type and the reader of rules, against thresholds (D-126). **Passed 13 Nov 2026** (D-129) | 1 day |
| 2. The module format | A draft format in JSON per form, the translator from the standard's notation, the five guards (D-127). **Passed 18 Nov 2026** (D-131), in about 2 days | 1.5 days |
| 3. The small compiler | The standard's forms first, until it reads as the Python reader does; then the system's forms one at a time (D-127), to the same bar (D-132): mappings, read rules, and agent workflows run in full, reactions as far as decided (D-133). [The check](../../../test/Q-15-compiler/README.md). **Passed 19 Nov 2026** (D-138), run on 18 Nov in about 1 day (D-137) | **3.5 days** *(D-136; was 2)*: 3 for the compiler, 0.5 for a blind check of the expected results |
| 4. The core | The kernel on stack B, the write gate, the evaluator, and the judge of correctness. *D-139:* the whole flow, the two-range cards included, and the system's forms run in the core; **in six stages** — the evaluator, the write gate in memory, the system's forms, the kernel on storage, the fast paths, closing — meaning first, then storage, then the fast paths; the judge's second rung moved to step 5, where the synthetic data is made. [The check](../../../test/Q-15-core/README.md). **Passed 20 Nov 2026** (D-140), built and closed in about 1.5 days | **4.5 days** *(D-136; was 3.5)* |
| 5. Measuring | Synthetic data, measuring tools, Nusantara's volume, then the curve. *D-141:* **in six stages** — the tools, the model and the data, the core running on with the judge's rungs 2 – 4, Nusantara's volume, the curve, closing; fails by the ten criteria of §6 as far as this machine measures them, and by correctness as in step 4; a target met with less than twice the room marked thin. *D-142:* **only the values and the journal wait for the disk**; the index and the cards are derived, do not wait, and are built again from the journal on start — the recovery built and tested first in stage 5.4. *D-143:* Nusantara's heavy report **failed after tuning** (about 78 s against 10 s); reopening the analytical copy and who computes is brought to the closing of the session. *D-144:* the curve **measured at 15 million actions only**, in a tenth of the memory; writing one after another (42 a second), the heavy report (about 220 s) and the insurer's estimated valuation (68 – 80 minutes, an open risk) brought to the closing too. **Closed 24 Nov 2026** (D-145): correctness run again from the start, all green; the numbers of 15 million found measured with a warm cache — with the cache empty the report about 16 times slower — so the insurer's valuation stays an open risk as a range, about 68 – 80 minutes to about 31 – 40 hours, the bad end above the failure line of 4 hours. [The check](../../../test/Q-15-measure/README.md) | **4 days** *(D-141; was 2)* |
| 6. Deciding | The stack, which format enters the specification, closing. *D-135:* the system's conformance suite placed with its forms; the holes of the draft moved to the components that own them — *changed by D-152:* the base of the format entered the specification, the system's forms enter with their components, and the holes stay in the draft, each owner pointing to its own. *D-146:* **widened by a short try** — the heavy report read through the two-range cards, as designed (D-117, path 3), instead of the per-entity index that step 5 measured; correct only with the same fingerprints; Nusantara's report and the insurer's valuation slice measured cold and warm. [The check](../../../test/Q-15-measure/README.md#step-6--the-heavy-report-through-the-cards). *D-147:* **the try closed** — the same answers; the empty cache no longer decides; Nusantara's report 66 – 74 s, **failed** (criterion 5) by computing, not storage, so **who computes is reopened** as the next decision of step 6; the path through the cards kept for heavy reports; the insurer's valuation about 1.4 – 5.8 hours, an open risk. *D-148:* **who computes — the evaluator in memory, alone**; rules not translated; its speed work for implementation, summaries kept ready for reports asked again and again; Nusantara's report an open risk, measured again in the load test of the whole system — [the evaluator](../c3-evaluator.md#concept-and-boundaries). *D-149:* **the session closed without new code** — what is left of step 6 (writing one after another in little memory, the stack, which format of the module text enters the specification) and parts S7 – S9 (physical form and reliability, the stack, closing) decided by analysis, on paper, one item at a time. *D-153, D-154:* **part S7 done on paper** — [physical form and reliability](05-physical-form.md), the copy to the standby synchronous, switching by a person. *D-150:* **writing one after another in little memory** — kept values get a limit of memory and, past it, are kept on disk as derived storage, read back, not built again from the facts; tested in implementation; at the insurer's scale an open risk — [the evaluator, what is kept ready](../c3-evaluator.md#what-is-kept-ready). *D-151:* **the stack** — Rust confirmed; stack B; stack A the written fallback, tried if B fails a test of implementation — [§5](../../5-technology.md#specification). *D-152:* **the format of the module text** — its base entered the specification ([the graph](../c2-model-store/12-module-text-format.md)); the system's seven forms stay a draft, each entering with the design of its component, the three of designed components at the paper test across the main paths | 1 day; **the try 1.5 days** *(D-146)*, the brake at 2.25 — **run in about 1.5** *(D-147)*; **the rest about 3 days, the brake at 4.5** *(D-149)* |
| **Total** | | **about 20 working days** *(D-149; was about 17, D-146)* |

**The brake:** a step that passes 1.5 times its budget stops, and one of three is chosen — cut its content, extend it once, or decide with the numbers at hand. *Changed by D-135:* the code is kept as a reference when the session closes — the Python judges as the reference judge of the system's forms, the Rust prototype in git, never the starting code base of v1.

**The language: Rust, tried directly** *(D-126; changes D-123)*. Fareza: no need to weigh Go; an alternative is tried only if Rust fails. The small check of S3 becomes **the first gate**, specified in [`test/Q-15-rust-gate/README.md`](../../../test/Q-15-rust-gate/README.md): identical to Python's exact fractions on the same test data; at least 1 million evaluations of a simple rule a second per core; at most 100 bytes per kept value; no pause longer than 10 ms with about 30 GB in memory; built and passing within its budget. One formula with compound interest over 360 steps is measured too — the fractions of a life valuation swell to hundreds of digits, where the fast path for small numbers no longer serves; a question no one has answered, not a fault of the standard.

**The gate for Rust passed** *(D-129)*, run on 13 Nov 2026 and judged by Fareza the same day; the full result is in [the check](../../../test/Q-15-rust-gate/README.md#result).

| Measure | Passes if | Measured |
|---|---|---|
| Correct | Identical to Python's exact fractions | No difference in 300,000 single operations, 147,741 results of the three kinds of rule, and 300 heavy formulas |
| Speed | ≥ 1 million evaluations of a simple rule a second, per core | 9.26 million with values found by position; 5.72 million with values found by key |
| Memory | ≤ 100 bytes per kept value | 16.9 by position; 49.1 – 70.3 by key |
| Pauses | *Restated by D-130:* 9,999 in 10,000 actions within 1 ms with about 30 GB in memory, set against a control | 0.22 – 0.31 ms with 31.5 GB; the same with 2 GB |
| Built smoothly | Built by a coding agent and passing within 1 day | In one sitting; the first run against Python's results had no difference |
| The heavy formula (no threshold) | — | 0.15 – 0.33 ms an evaluation when the fraction is reduced once at the end; 18.5 – 41.1 ms when reduced at every step; numbers of 864 – 1,331 digits |
| 1 million small reads from SQLite (no threshold) | — | 2.15 µs a read from a file; 1.05 µs in memory |

- **The pause threshold as first written — no pause longer than 10 ms — could not be judged:** the machine alone, with no memory and no work, stalls for 10 – 11 ms now and then; the longest pauses measured (8.0 – 14.5 ms) lie in the same range. No pause that grows with the memory was found. So the measure was restated (D-130), and the longest pause is left to the test at the insurer's scale in full.
- **Rust stays "tried directly"**: the gate shows the language can be used; S8 confirms it.
- What the gate showed for the evaluator is noted [there](../c3-evaluator.md#for-the-joint-session-on-storage-and-speed).

**Modules and the compiler** *(D-127)* — the module text is **JSON**; the compiler is written in Rust; the translator from the standard's notation is a Python tool on the reference calculator's reader. Decided in [the graph's shape](../c2-model-store/02-shape.md#module-text), with the five guards of the format. In the prototype the compiler is tested in **three tiers** *(changed by D-133)*:

| Tier | Forms | How far |
|---|---|---|
| **1. Run in full** | The standard's forms; the extensions of the rule language; kinds of action; settings; several modules in one set, with contributions; a question about the past with the rules of the past; examples as proof. *Since D-133:* **mappings, read rules, and agent workflows** — where their component is not designed, by a stand-in that applies only what is decided — and **reactions as far as their meaning is decided** | From the document to the result. Correctness only for the forms run by a stand-in; the speed of read rules waits for the read gate (D-134) |
| **2. Compiled only** | The parts of reactions whose meaning is not decided — among them a period, "skip", and whether "not computable" arms a reaction again. *Before D-133:* reactions, read rules, mappings, agent workflows | Written, checked, and built into structures. Not run: they wait for the reactions and clock |
| **3. Not included** | Freezing and installing modules, the Studio, the base modules | Wait for their design |

- **Why not the standard's forms alone** (Fareza: not realistic): those are proved twice already, by the PoC and the reference calculator. What is unproved is ours — the structured document, the new forms, and the promise that a form is added without changing the old ones. For speed, the standard's forms mostly suffice, except the extensions of the rule language, which make the evaluator much harder ([the graph, rules](../c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)).
- *(D-132)* **The same bar:** the system's forms are tested as the standard's are — each with a suite of examples as its contract, a reference judge, and the same proofs; not set aside because the standard does not hold them.
- **Order:** the standard's forms first, until they pass; then ours, one at a time. If the brake falls, the step stops with a clear list of what is proved.
- **Measured for the graph's technology:** the memory of a compiled model, the time to compile, one model shared by organisations with the same set.

**The bench** *(D-128)*

| Part | Decided |
|---|---|
| **Synthetic data** | **One model shaped like the insurer** — the hardest: a cap read by every claim, policies thirty years old, a valuation — written as modules in the format of D-127, using the system's forms too. The generator writes **one file of actions**, the same for every run, from a fixed seed; filling it through the path of writing is also the test of migration |
| **Knobs** | Most come from the [reference loads](../../6-implementation.md#reference-loads). Added, as assumptions: **backdated corrections are 2% of actions** — 70% within 30 days, 25% within a year, 5% beyond; 0.5% and 10% are run at Nusantara's volume only (Claude's reading, put to Fareza) |
| **Sizes** | Nusantara's volume — about 6.5 million actions; then **15 and 30 million** for the curve |
| **The judge, a ladder** | (1) the standard's conformance cases; (2) the Python calculator on a sample of about 1,000 questions over the synthetic data, **half of them hard cases** the generator marks — backdated corrections, corrections of corrections, retractions, redaction, hot items, long histories; (3) the slow path against the fast paths, over all data — kept values and the two-range cards answer as a calculation straight from the facts; (4) a replay in order — writing in parallel gives what one at a time gives, and rebuilding gives what following the stream gives. Python vouches for the slow path; the slow path vouches for the fast ones |
| **The judge of our own forms** | The Python calculator reads the standard only. For the system's forms the judge is **the examples inside the modules**, their expected results written before the prototype runs — in the words of the business, so Fareza can check them without reading code. *Since D-132 and D-135:* also the Python judges of [the module format](../../../test/Q-15-module-format/README.md), kept as the reference judge of the system's forms |
| **The judge is tested** | Three to five faults are planted in the prototype on purpose; a judge that misses one is blind |
| **When results differ** | An expected result is never changed to pass. Each difference is classed: a fault of the prototype, of the Python calculator, of the generator, or a hole in the standard — recorded in [`standard-findings.md`](../../../standard-findings.md) |
| **Tools** | Everything runs **on Linux, in Docker**, with limits on cores and memory. **The speed of the disk is measured first** — the path of writing rests on one wait for the disk, guessed at 1–3 ms, and a consumer SSD behind a virtual disk may differ much from a server — and the numbers of writing are stated against it. Three tools: a player of load (the file of actions at a set rate, with mixed reads), a timer (99 of 100 requests under what), and a sheet of results per run |

**Compared with the plan of S4.** Covered: the generator, the judge of correctness, the measuring tools, how much of the compiler, the small check of the language. **Outside the plan, named openly:** (1) the limits of the machine and of time (D-124), which change how S5 – S7 run; (2) the session narrowed to three questions, one prototype, and one stack (D-125) — a change to D-121 and to the rows S5 – S8 of the plan; (3) a budget and a brake for the whole session (D-125); (4) the language decided without the comparison (D-126), a change to D-123; (5) the format of the module text (D-127), which the graph had left to its part F; (6) the compiler tested with the system's own forms, in three tiers.

## Notes

### Product facts checked for part S3 (13 Nov 2026)

Checked by Claude against the sources named, on 13 Nov 2026. Facts, not decisions.

| Product | Facts | Source |
|---|---|---|
| PostgreSQL | The latest stable major version is 18 (18.7, 12 Nov 2026); version 19 is at release candidate 2. The PostgreSQL licence, permissive | [postgresql.org](https://www.postgresql.org/) |
| PostgreSQL, many databases | Each database has its own copy of the system catalog; connection pools are per database; no documented limit on the number of databases was found | [AWS guidance on PostgreSQL for many tenants](https://docs.aws.amazon.com/prescriptive-guidance/latest/saas-multitenant-managed-postgresql/matrix.html) |
| SQLite | Version 3.54.1 (16 Oct 2026); public domain; one writer at any instant; at most 281 TB; its makers advise client/server when many writers cannot queue or the data grows to the scale of terabytes | [When to use](https://sqlite.org/whentouse.html), [limits](https://sqlite.org/limits.html), [changes](https://sqlite.org/changes.html) |
| DuckDB | Version 2.0.0 LTS (21 Oct 2026), supported until at least October 2027; MIT; the intellectual property is held by the non-profit DuckDB Foundation, whose statutes keep it under MIT; runs in-process, with a client-server protocol added in 2.0 as an extension; versions before 2.0 cannot read files created by 2.0 | [Announcement of 2.0](https://duckdb.org/2026/10/21/announcing-duckdb-200), [FAQ](https://duckdb.org/faq) |
| RocksDB | Dual licence, Apache 2.0 or GPLv2; maintained by Meta; version 11.8.1 (28 July 2026) | [Wikipedia](https://en.wikipedia.org/wiki/RocksDB) |
| XTDB | MPL 2.0; JUXT, its company, has been acquired by Grid Dynamics | [GitHub](https://github.com/xtdb/xtdb), [announcement](https://discuss.xtdb.com/t/ann-juxt-to-become-part-of-grid-dynamics/497) |
| MCP SDKs | Official SDKs exist for Go and for Rust; their tiers were not verified | [SDK tiers](https://modelcontextprotocol.io/community/sdk-tiers) |

**Not checked:** that SQLite's file format has been stable for over twenty years — from Claude's memory.

### From the architecture discussion

- **The PoC kernel** (`PoC/README.md` §1.1): three PostgreSQL tables (`intent`, `entity`, `assertion`), with triggers and permissions that refuse `UPDATE`, `DELETE`, and `TRUNCATE`. `perform()` is the only write path. Derived tables are built from the log by the calculator, and can be dropped and rebuilt. It is the most stable component of the PoC.
- **Room the standard gives:** any method of calculation if the result is exactly the same (CALC-19); a rule's result depends only on the facts, the module set, parameters, *T*, and *R* (CALC-14); computed results may be stored as projections, but recalculation from the facts always wins (CALC-45..47); the scale test and the measurement of constraint cost are done in the first system (decision 0052 item 5; [ROADMAP](../../../../uniti-standard/ROADMAP.md) §3).
- **Where the load comes from:** see [log](../../../log.md#settled--do-not-revisit). The solution space lies in incremental evaluation, snapshots, and time indexes.
- **From the paper test:** the dependency index plus incremental evaluation needed for performance is the same mechanism the reaction engine needs (C5). One investment, two benefits. *Since D-109* both are in C3.
- Standard: `form/01-facts.md` (FACT-1..25; the parts of a fact in FACT-1).

### Sources for the kernel

- **The first kernel design** (Aug 2026, the basis of PoC 1): `../../../../archived/06-SPEK-KERNEL.md`, `01-ARSITEKTUR.md`, `07-LAPISAN-DAN-BI.md`. History, not a source of truth ([CLAUDE.md](../../../CLAUDE.md#2-sources-of-truth)); read for the reasons behind the design.
- **What P2 carried over from P1:** `PoC/P2.md` §2.

### From the kernel–graph paper test

- **Storing one at a time, checking in parallel, hot items:** decided in [C4](../c4-write-gate.md#order-and-actions-at-the-same-time) (D-97), from this paper test (X1). Left to the joint session: the grain of the read set, when hot items are queued, and the numbers.
- **Load notes:** a backdated change of a setting re-checks many actions only through constraints on state that read it; approval rules read the action and are checked only for the entities it touches (D-79); long histories per entity (insurance policies living for years) matter for indexes; reading through a long-lived scenario layer has a cost; backdated actions have wide read sets and collide more often (D-97, case 2).
- **Testing needs synthetic data**, since a test kernel never copies real data.

### From closing the graph's part C (2 Nov 2026)

Found by the consistency check of D-90; for the kernel and C5, not decided:

- The text of [Doors](04-doors.md#doors) says only C4, C3, C9, and C10 call the kernel, and that doors, identity, the read gate, and reactions never touch it directly. The table of doors names more callers: C5 and export (door 6, stream of changes; §2's main path 3 also starts from "C9 or C5"); C6 and "the read path" (door 7, attachments); C7 and operator procedures (door 9, managing kernels); C12, redaction, and migration (door 10, who refers to this entity); audit (door 8). Some are procedures, not components. To align when C5, C6, C7, C12 and the joint session on storage and speed are discussed: either the text widens, or those callers go through C3 or C4. *(Widened on 3 Nov 2026 by a consistency check; first noted for C5 only.)* *Since D-109:* door 6 is followed by C3 alone for meaning, and by export; C5 gets changes of conditions from C3, and main path 3 starts from C3. *Since D-110:* doors 7 and 8 are called by C12, which releases files and rejection records; export follows door 6 once C12 has released it. Left: C7 and operator procedures (door 9), redaction and migration (door 10).
- Q-05 (speed of the kernel) moved [here](#q-05--how-the-kernel-stays-fast-as-facts-grow) from §2 on 8 Nov 2026, when the joint session was planned. Q-25 (speed of the write gate and the kernel) moved to [C4](../c4-write-gate.md#open) on 3 Nov 2026.

### How sure we are (29 Oct 2026)

| Confidence | Part | Why |
|---|---|---|
| Strong | The form of facts and reading at two times | Set almost entirely by the standard, tested by hundreds of conformance examples and a reference calculator — yet not trusted fully (D-45) |
| Strong | The concept of the kernel and a small kernel | Ran in the PoC; the reasons of the first design are documented |
| Fairly strong | The split of work between components | Tested in two paper tests, still on paper |
| Unknown | **Speed**: one order of writing, reading two times over millions of facts | No numbers yet; measured in the thin slice (D-49) |
| Unknown | **The split of work between kernel and evaluator** for heavy reports | Only the principle (D-48); detail in part E with C3 |

### Inputs for part E (storage and speed)

Material from the discussion of 28 Oct 2026, kept for the joint session with the evaluator (D-47). Not decisions.

**From mappings (D-81):** C4 must find an entity by an outside identifier (a Stripe customer number) — an index on such properties, or door 3 with a filter on the value, which today lists only C3 as caller.

**From the evaluator (D-106):** the shape of what is kept ready is decided — values per entity and timelines for the latest *R* only, updated per action as the evaluator follows the kernel's stream (D-109), the gate never reading a value behind, four layers of proof. Left for this session: where they are stored, the numbers, and the technology.

**How databases work, in short.** Data sits on disk in pages; an index is the table of contents, and most of speed is "which index answers this question". Two families of storage: B-trees change data in place and favour reading (PostgreSQL, MySQL); LSM-trees always append and tidy up in the background, and favour writing (RocksDB, Cassandra) — an append-only kernel resembles the second. Every serious database keeps a **write-ahead log that is only appended to** and recovers from it after a crash: the heart of a database is the same idea as the kernel, hidden instead of readable. Row storage suits transactions, column storage suits reports; an ERP needs both. Databases keep versions internally so readers do not block writers.

**What makes a database fit for enterprises.** Techniques: replication (copies for safety and for readers), partitioning (by a key — **a kernel per organisation is already a natural partition**), separating writing from reading (the write gate and projections), a log at the centre with followers (as Kafka), storage apart from compute (Snowflake, BigQuery, Databricks). Common choices: PostgreSQL, MySQL, Oracle, SQL Server at the core; Spanner, CockroachDB, YugabyteDB when spread over many machines; Kafka for streams; Snowflake, BigQuery, Databricks, ClickHouse for analytics; Redis for caches. "Enterprise" is less about speed than about never losing data (recovery to a point in time), staying up when a machine fails, security (encryption, access trails), upgrades without stopping, **predictable** speed, and an ecosystem with people who know it. Scale: Nusantara's about 55 million facts a year is medium for PostgreSQL, not "big data".

**Databases with two times (as of Oct 2026).** SQL:2011 defines system time and application time. PostgreSQL 18 added temporal keys (WITHOUT OVERLAPS, PERIOD); PostgreSQL 19 had UPDATE/DELETE … FOR PORTION OF in its betas (beta 1, 4 June 2026) — *corrected 13 Nov 2026:* version 19 is not released yet (release candidate 2, 12 Nov 2026), and one source reports the feature was reverted on 15 September 2026, not confirmed in the release notes; PostgreSQL still has no system-versioned tables nor FOR SYSTEM_TIME AS OF. These features are built for data that is **changed**, so they help an append-only kernel little; PostgreSQL stays strong as the storage engine. XTDB v2 (stable since June 2025) keeps two times on every table by SQL:2011, speaks a PostgreSQL-compatible protocol, runs on immutable columnar data and object storage, with a log at the centre; 2.2 (release candidate) can mirror an existing PostgreSQL as two-time history. Closest in idea, but young, with a small ecosystem and a dependency on one small vendor. MariaDB and SQL Server have system-versioned tables; Datomic is immutable with one time only.

**The first design's reason for building its own kernel** rather than using XTDB: XTDB versions per document, the kernel per statement (`../../../../archived/06-SPEK-KERNEL.md`). To be weighed again in E2.

**The PoC's kernel** (`PoC/components/kernel/`): three PostgreSQL tables (intent, entity, assertion), one write function, one read function.

| Strong — worth keeping | Weak — against our decisions or scale |
|---|---|
| A double guard for "only appended": triggers refuse changes, and change rights are revoked in the database | **Every value stored as text** ("10" sorts before "9"; every sum casts every row) — fixed by D-44 |
| A correction is a new fact pointing at the old one, so the belief before it stays readable | **Reads one entity and one property per query** — a report of 18,000 items becomes tens of thousands of queries |
| One well-chosen index for reading one value at two times | The "already corrected?" check per candidate slows down as corrections grow |
| Facts with no table per concept, fitting "capability is content" | **The caller may pass the recorded time** — against FACT-15 and D-43 |
| | Source kinds and confidence levels planted in the schema — against "mechanism, not policy" |
| | No approver, task, rejection area, scenarios, or examples; its reading rule is not the standard's |

**How hard the queries get** in storage by fact (entity–attribute–value):

| Level | Question | Difficulty |
|---|---|---|
| 1 | Maju Jaya's credit limit at *T* as known at *R* | Easy, fast with one index |
| 2 | The credit limit of **every** customer at *T*, *R* | Medium: the winning fact per customer |
| 3 | Stock per item per warehouse at *T*, *R* | Heavy: one movement has about five properties, each needs a join that resolves two times, then a sum over hundreds of thousands of movements. Assumed seconds to minutes from raw facts, milliseconds from a projection |
| 4 | Remaining credit with a module's exceptions | Not realistic by hand: the rule language must be translated by a machine |

So the kernel is not asked complex questions; it offers a few basic access patterns (D-48), and the evaluator either runs rules in memory or translates them into SQL — the open choice of D3 and part E.

**Principles proposed for the kernel's inside**, and where each went: the log is the only truth and the rest is derived (D-37); writing and reading forms kept apart (D-37); a shortcut for "now" (moved to C3 as a projection, D-37); a few basic doors (D-48); the order number first-class (D-43, D-45, D-48); typed values (D-44); partitions per organisation and per kind (D-38, D-40); **a replaceable storage engine behind the kernel's own interface — to decide in E2**.

### Relation to the first kernel design

Checked on 28 Oct 2026 against the first design (`../../../../archived/`) and the standard.

- **The reason for the kernel:** ordinary enterprise systems keep the outcome of a decision and throw away its meaning (context, reasons); storage is now cheap and AI is good at using what was thrown away. Generating tables and forms from metadata is not new (ERPNext has done it for over ten years), so **what sets Uniti apart is being a substrate of evidence**: storage as claims with provenance in every field, not data overwritten.
- **Strengthened** by the standard and this design: only appended, corrections as new facts; no derived values stored; a type is a fact; meaningful codes are not identity; valid time by point; intent on every write (made stricter: approver, proof of approval, task, reason); violations are not facts; the kernel does not judge; AI never owns numbers; machine inferences need a person before they become facts. The standard's **six fact kinds** sharpen "testimony": the world changed (replacement, ending) versus the record was wrong (correction, retraction).
- **Corrected** by the standard — the PoC's implementation, not the concept: recorded time from the caller, the reading rule, source kinds in the schema, values as text, confidence per fact instead of per action. The PoC's code cannot be reused as is; its frame can.
- **Shifted on purpose:** in PoC 1 the definitions lived in the same log as the data. They moved to the graph as frozen modules because **modules are used across organisations, while a kernel belongs to one**; the kernel records only their installation, at two times.
- **A warning kept from the first design:** keeping the kernel small **does not remove complexity, it moves it** to projections and the translator of rules. The kernel is the easiest part to build; its value is not that it is hard but that it **cannot be fixed later**.
- **A tension resolved:** the first design had a separate observation store for machine data, which I-B1 left no room for; resolved by D-36.
