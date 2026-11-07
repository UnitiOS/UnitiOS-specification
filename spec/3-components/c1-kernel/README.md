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

### Discussion plan

Agreed by Fareza on 28 Oct 2026 as the order of the kernel discussion. It may change as the discussion goes; topics may be answered early or added.

The order runs from the abstract to the concrete — concept → boundaries → content → doors → physical form → closing — so that every later decision is checked against the earlier ones, other components depend only on the kernel's doors and not on its storage, and technology serves the requirements instead of shaping them.

**A. Concept** — decided on 28 Oct 2026 (D-32 – D-37); see Specification.

**B. Boundaries and life cycle** — decided on 28–29 Oct 2026 (D-38, D-40 – D-42; D-39 in §2); see Specification.

**C. Content** — decided on 29 Oct 2026 (D-43 – D-46); see Specification.

**D. Doors** — decided on 29 Oct 2026 (D-48); see Specification.

**E. Physical form and scale** — postponed by D-47: discussed after the graph and the evaluator, as one session on storage and speed for the kernel and the evaluator; the graph's part F (load, technology) joins it (D-91). Before the physical design is locked, a **thin slice** (the kernel, the write gate, and a little of the evaluator) is measured with data of Nusantara's size and then of a large insurer (D-49).

| Topic | Main question |
|---|---|
| E1. Measurable targets | Reference numbers for speed and size: Nusantara, then many organisations on one infrastructure (with Q-05, Q-25 in [§2](../../2-architecture.md#open)) |
| E2. Technology | PostgreSQL behind a replaceable interface, or XTDB; the first design's reason ("versioned per statement, not per document") checked again |
| E3. Physical structure | Tables, indexes, partitions (per organisation, per area, per time), archive of old history |
| E4. Enterprise reliability | Backup, recovery to a point in time, replication, upgrades without stopping, encryption |

**F. Closing** — after part E (D-47).

| Topic | Main question |
|---|---|
| F1. What the PoC leaves | Which frame is reused, which parts are rewritten |
| F2. Minimal mechanical tests | Conformance examples, guard tests, a replay that gives identical results |
| F3. Recording | This file complete; questions moved here answered |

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
- Q-05 (speed of the kernel) is still under Open in [§2](../../2-architecture.md#open), though this file exists; it moves here, or to C3, when part E starts. Q-25 (speed of the write gate and the kernel) moved to [C4](../c4-write-gate.md#open) on 3 Nov 2026.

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
