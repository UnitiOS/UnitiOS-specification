# Explore — Topics That May Widen the System

A place for discussions that may widen or re-evaluate the system's design, **before** they are ready to enter the specification. Added on 6 Dec 2026 at Fareza's request ([`CLAUDE.md`](../CLAUDE.md) §5).

## Rules

1. **Not decisions.** Nothing here binds. The specification does not cite these files. A decision is made only in the specification, in the usual way ([`CLAUDE.md`](../CLAUDE.md) §6).
2. **Rough, but in order.** One file per topic. Each file holds, in this order: its **status**, **the question**, **what exists today**, **the analysis**, **the thesis**, **tensions**, **open points**, **links to other topics**, **the landing map** (which parts of the specification it would change), and **the next step**.
3. **Statuses:** *raw* → *maturing* → *ready to land* → *partly landed* (added 6 Dec 2026: its decisions in the specification, the material later steps still need kept here).
4. **The way out.** When a topic is ready to land, a landing plan is agreed with Fareza: where it enters the specification and what it adds or changes. The decisions are then recorded as usual, with new IDs. The topic file is then cut down to a pointer, or removed; git keeps its history. *Added 6 Dec 2026:* what later steps still need — outlines, gaps, cases — may stay, the status *partly landed*, each part removed when its step takes it.
5. **No IDs of its own.** Open points are numbered inside each file only. Decision, question, and finding IDs are given only when something enters the specification or [`standard-findings.md`](../standard-findings.md).
6. **It does not stop other work.** The specification's sections go on. When a topic may affect one of them — for example the stages of implementation — its landing map says so.

## Topics

| Topic | Status | In short |
|---|---|---|
| [Documents](documents.md) | **Partly landed** (6 Dec 2026, D-248 – D-250) | The place of organisational documents in the system's core: four roles of a document — evidence, a view issued, a source of meaning, work in progress — what is slow in the graph, what is fast in the kernel; documents born inside replaced, staged; one layer of presentation with the interface |
| [Interface](interface.md) | **Partly landed** (6 Dec 2026, D-246, D-249, D-250) | Uniti's own shell: it governs the form, people declare the content in view modules of their own, built through the Studio; styling locked; toward the standard as a companion part. Linked closely to documents |
| [Running](running.md) | **Partly landed** (6 Dec 2026, D-246, D-247); the rest for §5 and §6 | Where the core and the shell run, and who runs them; Vercel and the like for static pages only; the preview on a plain VM on Google Cloud's credit; two environments, the kernel of Uniti moved to production; four phases to a live Community OS; the pipeline of CI/CD |
| [Work and communication](work-and-communication.md) | **Partly landed** (8 Dec 2026, D-278; D-284 – D-286) | The blind spots after v1: communication between people inside, a space of work alone or in groups, Uniti's own agent runtime; a third place — a space of work, not testimony — with a step "make it a record"; sketched at C13's closing |

**The order agreed by Fareza (6 Dec 2026):** running, interface, documents, each made ready to land; then landed, and their new components designed in full, before §5 and §6 — the [order of work](../README.md).

**All three topics are on the critical path before the stages of implementation are set** in [§6](../spec/6-targets-and-conformance.md) (6 Dec 2026): the shell is live from the first stage, and Community OS, the first trial, needs the interface and part of documents.
