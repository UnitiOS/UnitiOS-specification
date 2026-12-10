# C1 — Kernel

*In short:* the kernel is **the record of an organisation's testimony**: every claim someone stated, with who stated it, from when it holds, when it became known, and on what basis — only ever added, never changed, so that it serves as evidence. It provides **mechanism, not policy**: it knows the form of an action and a fact, answers **which facts hold** at two times by the standard's steps, keeps the order and the stream of changes, rejection records, and attachments — and never computes, judges, or reads the model. Its main decisions: one organisation, one main kernel, and four kinds of kernel on one mechanism; seams in storage for redaction; ten logical doors, called by the write gate, the evaluator, the module lifecycle, and the read gate; physically, each organisation's journal kept apart, every action chained to the one before, a value store, derived storage that can always be rebuilt, backups to any point of the last 30 days, and a synchronous standby. The storage chosen and the joint session on storage and speed are in [the guide's kernel](../../../implementation/components/c1-kernel.md). Its place: [§2 Components](../../2-architecture.md#components) (D-20); its paths: [§2 Main paths](../../2-architecture.md#main-paths) (D-30).

## Contents

The specification of the component, one file per part, in reading order.

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Definition and purpose](01-concept.md#definition-and-purpose); [What may enter](01-concept.md#what-may-enter); [Files](01-concept.md#files); [Conversations with agents](01-concept.md#conversations-with-agents); [Machine data](01-concept.md#machine-data); [A small kernel](01-concept.md#a-small-kernel) |
| [`02-boundaries-and-life-cycle.md`](02-boundaries-and-life-cycle.md) | [What one organisation is](02-boundaries-and-life-cycle.md#what-one-organisation-is); [Kinds of kernel](02-boundaries-and-life-cycle.md#kinds-of-kernel); [Life cycle](02-boundaries-and-life-cycle.md#life-cycle); [Personal data and redaction](02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| [`03-content.md`](03-content.md) | [Action and fact](03-content.md#action-and-fact); [Fact kinds, values, and entities](03-content.md#fact-kinds-values-and-entities); [Reading at two times](03-content.md#reading-at-two-times); [Relation to the model](03-content.md#relation-to-the-model); [Example: one day in Nusantara](03-content.md#example-one-day-in-nusantara) |
| [`04-doors.md`](04-doors.md) | [Doors](04-doors.md#doors) |
| [`05-physical-form.md`](05-physical-form.md) | [Physical form](05-physical-form.md#physical-form) — what is kept, backed up, and recovered *(D-153)*; [Replication and the standby machine](05-physical-form.md#replication-and-the-standby-machine) *(D-154)* |
| [`06-closing.md`](06-closing.md) | [Closing](06-closing.md#closing) — the numbers left open *(D-155)* |

## Open

No open question.

## Notes

### From the architecture discussion

- **Room the standard gives:** any method of calculation if the result is exactly the same (CALC-19); a rule's result depends only on the facts, the module set, parameters, *T*, and *R* (CALC-14); computed results may be stored as projections, but recalculation from the facts always wins (CALC-45..47); the scale test and the measurement of constraint cost are done in the first system (decision 0052 item 5; [ROADMAP](../../../../uniti-standard/ROADMAP.md) §3).
- **Where the load comes from:** see [log](../../../log.md#settled--do-not-revisit). The solution space lies in incremental evaluation, snapshots, and time indexes.
- Standard: `form/01-facts.md` (FACT-1..25; the parts of a fact in FACT-1).

### Sources for the kernel


### From the kernel–graph paper test

- **Load notes:** a backdated change of a setting re-checks many actions only through constraints on state that read it; approval rules read the action and are checked only for the entities it touches (D-79); long histories per entity (insurance policies living for years) matter for indexes; reading through a long-lived scenario layer has a cost; backdated actions have wide read sets and collide more often (D-97, case 2).
- **Identifiers of entities moved to another kernel** (selling a subsidiary, D-38): may they stay the same? Touches the standard's open question on entities across organisations (CF-16). Not decided.

### From closing the graph's part C (2 Nov 2026)

**Not aligned, not decided:** the text of [Doors](04-doors.md#doors) says that identity and the rest never touch the kernel directly, while the table of doors names C7 and operator procedures as callers of door 9 (managing kernels), and redaction as a caller of door 10 (who refers to this entity). Either the text widens, or those callers go through C4 or C3.
