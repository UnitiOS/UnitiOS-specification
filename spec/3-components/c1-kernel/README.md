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

**The limits of the storage of truth** (principle 2), named by Claude and agreed: facts only added, and that enforced, not only hoped for (D-37); redaction of a value in v1 (D-55), which formats that cannot be changed make hard; export and relocation that can be verified (D-58); lasting for decades and easy to move, with as little reliance on outside systems as possible; and the warning of the first design that the kernel cannot be fixed later ([relation to the first design](#relation-to-the-first-kernel-design)).

**Parts**

| Part | Main question | Content | Result |
|---|---|---|---|
| **S1. Reference loads and targets** | How fast and how large, and when has the architecture failed? | The insurer's profile, written in [§6](../../6-implementation.md#testing) with the other reference loads; how many questions a day people and agents ask (D-107); many organisations on one infrastructure; targets per path — above all the writer waiting for the write gate and a person waiting for an answer — migration of about 40 actions a second (Q-25 in [C4](../c4-write-gate.md#open)), and how far a follower of the stream may fall behind. **Failure criteria, and which decision is reopened if each fails** — for example: storing one at a time with the order guard too slow → the order (D-48, D-97); kept values not keeping up with writing → D-106; storage by fact too slow even with projections → the kernel's form of storage, never its meaning | Targets and failure criteria. **Done 9 Nov 2026:** reference loads (D-114) and targets and failure criteria (D-115), in [§6](../../6-implementation.md#reference-loads) |
| **S2. The shape of the work** | Which layer and which need of access does what, and how is the work split between the kernel and the evaluator? | The unit of the storage of truth: a row per fact, or a record per action with derived indexes; who joins two properties at once ([door 3](04-doors.md#doors)); the evaluator in memory, or rules translated for the database, and which filters the kernel may run ([C3](../c3-evaluator.md#concept-and-boundaries), discipline 2); **who owns an analytical copy** — facts rearranged are the kernel's, summaries the evaluator's; where kept values and timelines are stored (D-106); the grain of the read set and when hot items are queued (D-97) | Hypotheses to measure |
| **S3. Candidates for the stack** | Which choices pass the principles of the system? | Per layer and need of access: the storage of truth, transactional reading, analytical reading (one engine for all, or separate engines), the graph (structures in memory or a graph database), the language. Filter: deterministic, only added, two times, enterprise reliability, as little reliance on outside systems as possible, an ecosystem and people who know it. First candidates already named: PostgreSQL behind the kernel's own interface, and XTDB, with the first design's reason weighed again ("versioned per statement, not per document"); open to others where the filter gives a reason | Two or three finalists per choice |
| **S4. The test bench** | With what is it measured, and how is it known to be right? | A generator of synthetic data, written as modules, for Nusantara and the insurer (a test kernel never copies real data); **the judge of correctness:** the standard's conformance cases and its reference calculator — fast but different is a failure; measuring tools; how much of the graph's compiler the thin slice needs — a small prototype compiler, or a minimal model written by hand | Shared tools (D-112) |
| **S5. The thin slice at Nusantara's size** | Do the core paths meet the targets? | Writing: the order guard, checking in parallel, "still valid?"; transactional reading; kept values updated per action; following the stream of changes; a heavy report at two times — for every finalist | Numbers per finalist |
| **S6. The insurer's scale** | Does the core hold where two times press hardest? | Long histories and backdated changes; hot items (a policy's cap read by every claim); data that does not fit in memory; the bulk mode of migration; many organisations; the cost of the second layer of reading rights for a large report (D-107) | Numbers; finalists dropped |
| **S7. Physical form and reliability, per layer** | How is the data stored and kept at the level of an enterprise? | Tables, indexes, partitions (per organisation, per area, per time), archive of old history; an index on outside identifiers (D-81); **redaction in the storage of truth**; backup, recovery to a point in time, replication, upgrades without stopping, encryption; export and relocation that can be verified (D-58) | The kernel's physical design |
| **S8. The stack** | Which stack does v1 use? | The language, the storage per layer, the graph's technology, tooling (D-113); how the API and MCP are produced only checked for feasibility, its detail with C6; access to language models closed briefly, since agents run outside v1 (D-08) | Q-15 answered |
| **S9. Closing** | What is left to close? | What the PoC leaves — which frame is reused, which parts are rewritten (Q-16); minimal mechanical tests: conformance examples, guard tests, a replay that gives identical results; consistency: everything deferred to this session in the kernel, the graph, the evaluator, and the write gate answered, Q-05 closed. **Not here:** closing the graph as a whole, which waits for its part E with C10 (D-91) | Q-16 answered; this file complete |

**Not kernel topics** — parked when they come up, and noted for their owner: the current state, projections, and the speed of computing reports (C3 evaluator); what a change affects (C3 evaluator, D-109; C9 withdrawn); judging business rules and proof of approval (C4 write gate); who may read what (C12 read gate); login and secrets (C7 identity).

**Rules of the discussion:** one part at a time, each closed with a clear list of decisions; every proposal checked against the standard and against the reasons of the first kernel design, with facts and assumptions marked; recorded at the end of each part when Fareza asks.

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
