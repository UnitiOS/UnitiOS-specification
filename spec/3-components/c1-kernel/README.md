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

## Open

### Q-05 — How the kernel stays fast as facts grow

Moved from [§2](../../2-architecture.md#open) when the joint session on storage and speed was planned (8 Nov 2026). How does the kernel stay fast as facts grow (storage, incremental evaluation, projections)? The PoC was never tested with large data. Measured, not only analysed (D-49): a load map per component, then a thin slice at Nusantara's size and a large insurer's. Shared with C3. Answered in the joint session, by its [plan](#plan-of-the-joint-session-on-storage-and-speed) (D-111), and closed in its part S9.

### Q-34 — How far search goes in v1

Raised with the [reading needs added after S2](#reading-needs-added-after-s2) (D-119), 13 Nov 2026. Is search in v1 only exact and by the start of a word, or also tolerant of typing errors? Fareza agreed to the search index, but this choice was not made. Decided in the joint session: the technique in S3, the physical form in S7.

### Discussion plan

Agreed by Fareza on 28 Oct 2026 as the order of the kernel discussion. It may change as the discussion goes; topics may be answered early or added.

The order runs from the abstract to the concrete — concept → boundaries → content → doors → physical form → closing — so that every later decision is checked against the earlier ones, other components depend only on the kernel's doors and not on its storage, and technology serves the requirements instead of shaping them.

**A. Concept** — decided on 28 Oct 2026 (D-32 – D-37); see Specification.

**B. Boundaries and life cycle** — decided on 28–29 Oct 2026 (D-38, D-40 – D-42; D-39 in §2); see Specification.

**C. Content** — decided on 29 Oct 2026 (D-43 – D-46); see Specification.

**D. Doors** — decided on 29 Oct 2026 (D-48); see Specification.

**E. Physical form and scale** and **F. Closing** — postponed by D-47: discussed after the graph and the evaluator. *Since D-111:* **one joint session on storage and speed**, with the evaluator (C3), the numbers of the write gate (C4), and the graph's part F (load and technology, D-91), by the [plan below](#plan-of-the-joint-session-on-storage-and-speed), which replaces the topics E1 – E4 and F1 – F3 listed here before. Its result for the kernel is written in two new part files of this folder: physical form, and closing. Before the physical design is locked, a **thin slice** (the kernel, the write gate, and a little of the evaluator) is measured with data of Nusantara's size and then of a large insurer (D-49).

### Plan of the joint session on storage and speed

*(D-111)* Agreed by Fareza on 8 Nov 2026. This session differs from the earlier ones: it measures, builds small prototypes of the core, and decides part of the technology — under looser rules of testing for this session only (D-112), with most of §5 moved here (D-113).

**Principles of the session**

| # | Principle |
|---|---|
| 1 | **Targets first, then analysis, then measuring, then deciding.** Nothing is measured before its target and its failure criterion are written down |
| 2 | **Three layers, with no compromise between them** (proposed by Fareza): the **logical layer** — facts with two times, actions, the kernel's doors — follows the needs of the system, people, and agents; it is decided and is not changed here. **The storage of truth** (the log) follows the machine, within the limits of safety and lasting. **Derived storage** follows the machine alone, and can be dropped and rebuilt |
| 3 | **Three needs of access**, served apart where measuring demands it: **appending** to the log; **transactional reading**, never behind for the write gate; **analytical reading**, which may be behind if the answer is marked (D-102) |
| 4 | **Tests under D-112**, only for the core already designed: the kernel, the write gate, the evaluator, the graph's compiler |
| 5 | **Two steps:** Nusantara's size first, then the insurer's (D-49) |
| 6 | **What is proved:** that the core of the architecture holds in speed and scale — not the whole architecture. Reactions, agents, and doors are not tested here; the paper test across the main paths follows the session (D-91) |
| 7 | **A test of feasibility** *(D-116)*: the decisions of the components are inputs, not held sacred. The session may challenge a mechanism through the levels of what is reopened ([§6](../../6-implementation.md#targets-and-failure-criteria), levels 1–4), never the meaning (level 5) |

**The limits of the storage of truth** (principle 2), named by Claude and agreed: facts only added, and that enforced, not only hoped for (D-37); redaction of a value in v1 (D-55), which formats that cannot be changed make hard; export and relocation that can be verified (D-58); lasting for decades and easy to move, with as little reliance on outside systems as possible; and the warning of the first design that the kernel cannot be fixed later ([relation to the first design](#relation-to-the-first-kernel-design)).

**Parts**

| Part | Main question | Content | Result |
|---|---|---|---|
| **S1. Reference loads and targets** | How fast and how large, and when has the architecture failed? | The insurer's profile, written in [§6](../../6-implementation.md#testing) with the other reference loads; how many questions a day people and agents ask (D-107); many organisations on one infrastructure; targets per path — above all the writer waiting for the write gate and a person waiting for an answer — migration of about 40 actions a second (Q-25 in [C4](../c4-write-gate.md#open)), and how far a follower of the stream may fall behind. **Failure criteria, and which decision is reopened if each fails** — for example: storing one at a time with the order guard too slow → the order (D-48, D-97); kept values not keeping up with writing → D-106; storage by fact too slow even with projections → the kernel's form of storage, never its meaning | Targets and failure criteria. **Done 9 Nov 2026:** reference loads (D-114) and targets and failure criteria (D-115), in [§6](../../6-implementation.md#reference-loads) |
| **S2. The shape of the work and its techniques** | For every path with a target, which layer serves it, who does the work, and with which technique? | *Restructured by D-116:* **by the paths of the targets** (D-115), so that the list is complete — (1) writing one action, (2) light and medium reads, (3) heavy reports, now and past, (4) following the stream of changes, (5) migration in bulk, (6) many organisations, (7) rebuilding derived storage, and **last (8) the unit of the storage of truth**, derived from the needs of the others plus safety, redaction, and export. Each path gives candidate techniques, rough numbers, precedents (products named only as proof that a technique works, not as a choice), and hypotheses. The six questions first listed here — the unit of the storage of truth; who joins two properties at once ([door 3](04-doors.md#doors)); the evaluator in memory or rules translated, and which filters the kernel may run ([C3](../c3-evaluator.md#concept-and-boundaries), discipline 2); who owns an analytical copy; where kept values and timelines are stored (D-106); the grain of the read set and when hot items are queued (D-97) — all fall within the paths, with what had been left out: what counts as cheap ([C3](../c3-evaluator.md#honest-answers)), idle organisations, heavy reports at a past time, and whether kept values are updated inside the transaction of writing | Hypotheses to measure. **Done 10 Nov 2026** (D-117): [result below](#result-of-part-s2--hypotheses-to-measure) |
| **S3. From techniques to products** | Which products run the techniques of S2 well, and pass the principles of the system? | *Narrowed by D-116.* Per layer and need of access: the storage of truth, transactional reading, analytical reading (one engine for all, or separate engines), the graph (structures in memory or a graph database), the language. Filter: deterministic, only added, two times, enterprise reliability, as little reliance on outside systems as possible, an ecosystem and people who know it. First candidates already named: PostgreSQL behind the kernel's own interface, and XTDB, with the first design's reason weighed again ("versioned per statement, not per document"); open to others where the filter gives a reason. **One loop back to S2 is allowed**, for one path only, if no product runs its technique well | Two or three finalists per choice |
| **S4. The test bench** | With what is it measured, and how is it known to be right? | A generator of synthetic data, written as modules, for Nusantara and the insurer (a test kernel never copies real data); **the judge of correctness:** the standard's conformance cases and its reference calculator — fast but different is a failure; measuring tools; how much of the graph's compiler the thin slice needs — a small prototype compiler, or a minimal model written by hand | Shared tools (D-112) |
| **S5. The thin slice at Nusantara's size** | Do the core paths meet the targets? | Writing: the order guard, checking in parallel, "still valid?"; transactional reading; kept values updated per action; following the stream of changes; a heavy report at two times; *added by D-119:* a work list, a search, and reading one's own writes ([reading needs added after S2](#reading-needs-added-after-s2)) — for every finalist | Numbers per finalist |
| **S6. The insurer's scale** | Does the core hold where two times press hardest? | Long histories and backdated changes; hot items (a policy's cap read by every claim); data that does not fit in memory; the bulk mode of migration; many organisations; the cost of the second layer of reading rights for a large report (D-107) *and, added by D-119, for a long work list* | Numbers; finalists dropped |
| **S7. Physical form and reliability, per layer** | How is the data stored and kept at the level of an enterprise? | Tables, indexes, partitions (per organisation, per area, per time), archive of old history; an index on outside identifiers (D-81); *added by D-119:* the search index and the indexes by action, rewritten on a redaction where they hold values; **redaction in the storage of truth**; backup, recovery to a point in time, replication, upgrades without stopping, encryption; export and relocation that can be verified (D-58); *added by D-116:* **the storage of attachments** (about 25 GB a day for the insurer), which had no place in the plan before | The kernel's physical design |
| **S8. The stack** | Which stack does v1 use? | The language, the storage per layer, the graph's technology, tooling (D-113); how the API and MCP are produced only checked for feasibility, its detail with C6; access to language models closed briefly, since agents run outside v1 (D-08) | Q-15 answered |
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
| **3. Heavy reports, now and past** | **The analytical copy: two-range cards** — every fact with valid from / until and known from / until, possibly several rows per fact after a backdated change (precedent: XTDB); reading at two times becomes a range filter, fast in a **column engine**. The cards are derived: rewritten on a backdated correction, always rebuildable; the log stays only appended. **The split:** the kernel filters the facts in force at (*T*, *R*) and values as written (no rules, no conversion of units), and hands several properties at once **sorted per entity** — a variant of door 3; the evaluator computes in memory, **in batches of entities**. **Rules are not translated into SQL** — two readers of the rule language was the lesson of both prototypes — unless failure criterion 5 forces it. Reports run **on the copy machine** (behind ≤ 5 seconds, marked), so they do not slow writing. **Ownership:** cards are the kernel's; summaries the evaluator's. **What counts as cheap, for reports:** fresh by default; a kept summary used when current, marked "as of position *X*, *n* relevant new facts"; the limit "too costly" counted in work, not seconds (D-102), its number set after measuring. *Added later in the discussion:* the column engine preferably **embedded in the application**, not a server of its own, for fewer systems to run — decided in S3 | Nusantara, three years, about 165 million facts: seconds. The insurer's valuation: filtering in minutes; about 1 ms per policy × 3 million ÷ 32 cores ≈ 2 minutes, **if** the formula is that fast | (1) Turning the six fact kinds — corrections of corrections, retracted corrections, redaction — into ranges with results **exactly** as the reference calculator; a kind that cannot become ranges is a finding. (2) Backdated corrections in a column engine, which dislikes changing old data (append, then tidy in the background). (3) The real valuation formula may be far heavier — a realistic sample formula in S4 | The report targets; on 30-year policies with backdated corrections; conformance cases on the cards |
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

**Inputs for S3:** the column engine embedded; choices that run both in the cloud and on own servers (Q-32); open source as the default proposed (Q-33); built by coding agents ([§6 Notes](../../6-implementation.md#notes)) — **a consideration, not a binding limit**; growth ([§5 Notes](../../5-technology.md#notes)); *added by D-119:* a technique and product for **the search index**, with Q-34, and where ready lists live in memory ([below](#reading-needs-added-after-s2)).

### Reading needs added after S2

*(D-119)* Four needs of reading missed by paths 1–7, found by Claude and agreed by Fareza on 13 Nov 2026. Like the result of S2, **hypotheses to be measured**; the targets are in [§6](../../6-implementation.md#targets-and-failure-criteria).

| Need | Already covered | Added | Owner | Measured |
|---|---|---|---|---|
| **1. Work lists** — many items now, filtered and sorted by **computed** values, one page at a time: "claims waiting for my approval, oldest first". The most common screen of a business system; a person waits | The meaning: a question whose answer is a table ([C3](../c3-evaluator.md#the-questions-that-can-be-asked)) | **A fourth kind of read**, with its own target. For lists **named in a module**, a **ready list** in the evaluator: the entities that meet the list's condition now, with the values it sorts by, updated while following the stream — **the same mechanism as the timelines of conditions of reactions**, no new one. A list asked freely takes the path of heavy reports. The kernel cannot help: it filters only written values | Evaluator (a projection) | S5; S6, with the cost of the second layer of reading rights on a long list |
| **2. Reading one's own writes** — after approving a claim, the work list must not still show it | One item: always the latest value (path 2) | A reader may ask **"answer at least as of position *N*"** — the position the write's answer already carries; the evaluator waits until its source reaches *N*, or chooses another source. A concrete form of the third check of choosing the source ([C3](../c3-evaluator.md#what-is-kept-ready), point 5); needed for lists, the copy machine, and the doors out, which may be ≤ 5 seconds behind | Evaluator | S5 |
| **3. Search by written values** — part of a name, part of a policy number; people at a search box, agents ("find customer Budi") | An exact lookup by an outside identifier (D-81, S7) | **A search index** over written values, for properties a module's author marks as searchable; at the latest *R* only — a search at a past time takes the cards. **Two conditions:** rewritten on a redaction, as the per-entity index; **searching is reading** — a match on a property closed to the asker never appears, or a search would reveal it. How far search goes in v1 is Q-34 | Kernel (facts rearranged) | S5; its physical form in S7 |
| **4. Indexes by action** — "what did agent X do today": **people supervising agents** is central to Uniti | By request key: a door already required (D-28), its technique a simple index from key to position; by time: none needed, as the recorded time rises with the position | **Two small indexes: (actor, position) and (kind of action, position)** — one row per action, about 400,000 a day for the insurer. Read only through the read gate: who may read an agent's actions is a read rule | Kernel (facts rearranged) | S5 |

All four pass the test of derived storage: dropped, every answer stays the same, only slower. **They add work** to rebuilding (path 7) and to redaction (points 1 and 3 of the needs hold values). **For the read gate** ([§2 C12 notes](../../2-architecture.md#c12-read-gate)): a count ("143 claims waiting") can reveal rows closed to the asker, and rows removed after a page is cut leave pages uneven — so filtering comes before counting and before paging.

## Notes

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

**Databases with two times (as of Oct 2026).** SQL:2011 defines system time and application time. PostgreSQL 18 added temporal keys (WITHOUT OVERLAPS, PERIOD); PostgreSQL 19 (beta 1, 4 June 2026) adds UPDATE/DELETE … FOR PORTION OF; PostgreSQL still has no system-versioned tables nor FOR SYSTEM_TIME AS OF. These features are built for data that is **changed**, so they help an append-only kernel little; PostgreSQL stays strong as the storage engine. XTDB v2 (stable since June 2025) keeps two times on every table by SQL:2011, speaks a PostgreSQL-compatible protocol, runs on immutable columnar data and object storage, with a log at the centre; 2.2 (release candidate) can mirror an existing PostgreSQL as two-time history. Closest in idea, but young, with a small ecosystem and a dependency on one small vendor. MariaDB and SQL Server have system-versioned tables; Datomic is immutable with one time only.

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
