# C1 — Kernel

*In short:* the kernel is **the record of an organisation's testimony**: every claim someone stated, with who stated it, from when it holds, when it became known, and on what basis — only ever added, never changed, so that it serves as evidence. It provides **mechanism, not policy**: it knows the form of an action and a fact, answers **which facts hold** at two times by the standard's steps, keeps the order and the stream of changes, rejection records, and attachments — and never computes, judges, or reads the model. Its main decisions: one organisation, one main kernel, and four kinds of kernel on one mechanism; seams in storage for redaction; ten logical doors, called by the write gate, the evaluator, the module lifecycle, and the read gate; physically, a journal per organisation with every action chained to the one before, a value store, derived storage that can always be rebuilt, and a synchronous standby. Its place: [§2 Components](../../2-architecture.md#components) (D-20); its paths: [§2 Main paths](../../2-architecture.md#main-paths) (D-30).

## Contents

The specification of the component, one file per part, in reading order.

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Definition and purpose](01-concept.md#definition-and-purpose); [What may enter](01-concept.md#what-may-enter); [Files](01-concept.md#files); [Conversations with agents](01-concept.md#conversations-with-agents); [Machine data](01-concept.md#machine-data); [A small kernel](01-concept.md#a-small-kernel) |
| [`02-boundaries-and-life-cycle.md`](02-boundaries-and-life-cycle.md) | [What one organisation is](02-boundaries-and-life-cycle.md#what-one-organisation-is); [Kinds of kernel](02-boundaries-and-life-cycle.md#kinds-of-kernel); [Life cycle](02-boundaries-and-life-cycle.md#life-cycle); [Personal data and redaction](02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| [`03-content.md`](03-content.md) | [Action and fact](03-content.md#action-and-fact); [Fact kinds, values, and entities](03-content.md#fact-kinds-values-and-entities); [Reading at two times](03-content.md#reading-at-two-times); [Relation to the model](03-content.md#relation-to-the-model); [Example: one day in Nusantara](03-content.md#example-one-day-in-nusantara) |
| [`04-doors.md`](04-doors.md) | [Doors](04-doors.md#doors) |
| [`05-physical-form.md`](05-physical-form.md) | [Physical form](05-physical-form.md#physical-form) *(D-153)*; [Replication and the standby machine](05-physical-form.md#replication-and-the-standby-machine) *(D-154)* |
| [`06-closing.md`](06-closing.md) | [Closing](06-closing.md#closing) of the joint session on storage and speed *(D-155)*; [Build sheet](06-closing.md#build-sheet) |

## Open

No open question.

## Notes

### Product facts checked for part S3 (13 Nov 2026)

Checked against the sources named, on 13 Nov 2026. Facts, not decisions.

| Product | Facts | Source |
|---|---|---|
| PostgreSQL | The latest stable major version is 18 (18.7, 12 Nov 2026); version 19 is at release candidate 2. The PostgreSQL licence, permissive | [postgresql.org](https://www.postgresql.org/) |
| PostgreSQL, many databases | Each database has its own copy of the system catalog; connection pools are per database; no documented limit on the number of databases was found | [AWS guidance on PostgreSQL for many tenants](https://docs.aws.amazon.com/prescriptive-guidance/latest/saas-multitenant-managed-postgresql/matrix.html) |
| SQLite | Version 3.54.1 (16 Oct 2026); public domain; one writer at any instant; at most 281 TB; its makers advise client/server when many writers cannot queue or the data grows to the scale of terabytes | [When to use](https://sqlite.org/whentouse.html), [limits](https://sqlite.org/limits.html), [changes](https://sqlite.org/changes.html) |
| DuckDB | Version 2.0.0 LTS (21 Oct 2026), supported until at least October 2027; MIT; the intellectual property is held by the non-profit DuckDB Foundation, whose statutes keep it under MIT; runs in-process, with a client-server protocol added in 2.0 as an extension; versions before 2.0 cannot read files created by 2.0 | [Announcement of 2.0](https://duckdb.org/2026/10/21/announcing-duckdb-200), [FAQ](https://duckdb.org/faq) |
| RocksDB | Dual licence, Apache 2.0 or GPLv2; maintained by Meta; version 11.8.1 (28 July 2026) | [Wikipedia](https://en.wikipedia.org/wiki/RocksDB) |
| XTDB | MPL 2.0; JUXT, its company, has been acquired by Grid Dynamics | [GitHub](https://github.com/xtdb/xtdb), [announcement](https://discuss.xtdb.com/t/ann-juxt-to-become-part-of-grid-dynamics/497) |
| MCP SDKs | Official SDKs exist for Go and for Rust; their tiers were not verified | [SDK tiers](https://modelcontextprotocol.io/community/sdk-tiers) |

**Not checked:** that SQLite's file format has been stable for over twenty years — stated from memory, with no source.

### From the architecture discussion

- **Room the standard gives:** any method of calculation if the result is exactly the same (CALC-19); a rule's result depends only on the facts, the module set, parameters, *T*, and *R* (CALC-14); computed results may be stored as projections, but recalculation from the facts always wins (CALC-45..47); the scale test and the measurement of constraint cost are done in the first system (decision 0052 item 5; [ROADMAP](../../../../uniti-standard/ROADMAP.md) §3).
- **Where the load comes from:** see [log](../../../log.md#settled--do-not-revisit). The solution space lies in incremental evaluation, snapshots, and time indexes.
- Standard: `form/01-facts.md` (FACT-1..25; the parts of a fact in FACT-1).

### Sources for the kernel

- **The first kernel design** (Aug 2026, the basis of PoC 1): `../../../../archived/06-SPEK-KERNEL.md`, `01-ARSITEKTUR.md`, `07-LAPISAN-DAN-BI.md`. History, not a source of truth ([CLAUDE.md](../../../CLAUDE.md#2-sources-of-truth)); read for the reasons behind the design.
- **What P2 carried over from P1:** `PoC/P2.md` §2.

### From the kernel–graph paper test

- **Load notes:** a backdated change of a setting re-checks many actions only through constraints on state that read it; approval rules read the action and are checked only for the entities it touches (D-79); long histories per entity (insurance policies living for years) matter for indexes; reading through a long-lived scenario layer has a cost; backdated actions have wide read sets and collide more often (D-97, case 2).
- **Identifiers of entities moved to another kernel** (selling a subsidiary, D-38): may they stay the same? Touches the standard's open question on entities across organisations (CF-16). Not decided.

### From closing the graph's part C (2 Nov 2026)

**Not aligned, not decided:** the text of [Doors](04-doors.md#doors) says that identity and the rest never touch the kernel directly, while the table of doors names C7 and operator procedures as callers of door 9 (managing kernels), and redaction as a caller of door 10 (who refers to this entity). Either the text widens, or those callers go through C4 or C3.

### Relation to the first kernel design

Background, not decisions. Checked on 28 Oct 2026 against the first design (`../../../../archived/`) and the standard.

- **The reason for the kernel:** ordinary enterprise systems keep the outcome of a decision and throw away its meaning (context, reasons); storage is now cheap and AI is good at using what was thrown away. Generating tables and forms from metadata is not new (ERPNext has done it for over ten years), so **what sets Uniti apart is being a substrate of evidence**: storage as claims with provenance in every field, not data overwritten.
- **The PoC's kernel differs from the standard in its implementation**, not its concept: recorded time from the caller, the reading rule, source kinds in the schema, values as text, confidence per fact instead of per action. No code of the PoC is used in v1 (D-156; [§5](../../5-technology.md#specification)).
- **Definitions live in the graph, not the log:** modules are used across organisations, while a kernel belongs to one; the kernel records only their installation, at two times.
- **A warning from the first design:** keeping the kernel small **does not remove complexity, it moves it** to projections and the translator of rules. The kernel is the easiest part to build; its value is not that it is hard but that it **cannot be fixed later**.
