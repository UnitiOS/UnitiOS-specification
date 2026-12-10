# §1 — Scope of v1

**Status: Done.**

*In short:* v1 is **a foundation** — the graph and the kernel as the only places for content, and a small set of mechanisms that run them; every capability, from the six levels of the anatomy ladder to agent workflows and the Studio, is content written on top. People work in it through **its own web shell**, agents and outside systems through **an API and MCP generated from the graph** — all through the same doors; **documents have a place in the core**, in four roles. **Community OS is not part of v1** but an organisation running on it. v1 is **done** when ten criteria hold, from conformance at all three levels of the Uniti Standard to a document issued and produced again. This section also states what content can express in the standard's v0.1, and what is out of scope; [§2](2-architecture.md) builds the architecture on it.

## Specification

### Purpose

**v1 is a foundation that integrates with Community OS / the MVP, so that people can contribute to the system and develop it further.** *(D-04)* **Community OS is not part of v1** (D-247). It is an organisation running on v1 — its content the first modules built through the Studio once v1 is mature; v1 gives the mechanism it runs on ([§2](2-architecture.md#kernels-modules-and-projections)).

### In scope

- **Capabilities.** All six levels of the anatomy ladder are in v1: Remember, Understand, Answer & Explain, Notice, Anticipate, Act & Learn. Levels 4–6 emerge from levels 1–3; they are not separate mechanisms. *(D-05)*
- **What v1 builds.** A foundation: the graph and the kernel as the only places for content, and a small set of low-level mechanisms that run them ([§2](2-architecture.md#places-of-content-and-mechanisms), D-06). Every capability — including agent workflows and the Studio — is content written on top of that foundation.
- **Interfaces.** An API and MCP generated from the graph, **and Uniti's own shell** ([below](#the-shell), D-246). *(D-07)*
- **Documents** in the system's core ([below](#documents), D-248).
- **Agents.** One universal agent that reads and writes; for now it runs on an outside platform as an MCP client ([§2](2-architecture.md#agents), D-08).
- **Contribution.** Every component of v1 and its code is declared, so that a graph can be derived from them ([§2](2-architecture.md#component-declarations), D-10).

### The shell

*(D-246)* **v1 has its own shell**, and people do the organisation's work through it.

- **Part of the core as ownership, not as a path.** The shell is made, kept, and released with the system; **it goes through the same doors** as agents and outside systems (I-B5), so security and rules are kept in one place. The API and MCP stay open: other clients stay allowed, none is needed.
- **The form from the shell, the content from modules.** Views are declared in view modules over a base generated from the model; styling is locked ([§2 Presentation](2-architecture.md#presentation), D-249).
- **Its users in v1:** people with a login in the organisation — employees, members, and invited outside persons. **No public surface** for outside parties: they need access with no login and a freer brand — a topic of its own, later.
- **The confirmation page stays identity's** (D-173): served by the system itself, apart from the shell, since the shell is a client too and can be driven by software.
- **No conversation with an agent inside the shell of v1** — agents run outside v1 (D-08), and also **for cost**; the shell shows an agent's work live. Uniti's own agent runtime later, perhaps in v2 or v3.
- **Only the web shell, served by the core**, in v1. The local way, a desktop application, and a phone application later.

| v1 | Later |
|---|---|
| The web shell with nine surfaces: signing in — identity's own pages, served apart from the shell and built with its technology ([C7](3-components/c7-identity.md), D-173, D-309); navigation and workspaces; the generated base per concept; things to handle and approvals; the explanation of a number and the control of time; search; the Studio; administration; notices | Public surfaces for outside parties |
| The base generated from the model | A conversation with an agent; Uniti's own agent runtime |
| The form of a view and its life cycle | The local way, desktop, phone |
| The closed list of page patterns, a flow of steps and a document included | New components growing the vocabulary — a Gantt chart, scanning by camera |
| Preferences of the person and of the organisation | A display profile as a companion part of the standard |
| Locked signals; the narrow parameter of brand | |
| **WCAG 2.2 AA**; every page pattern usable in a phone's browser ([C13](3-components/c13-presentation/10-design-system.md#the-design-system), D-283) | |
| **Views delivered into an agent's session through MCP Apps** — a required capability | |
| Documents issued ([Documents](#documents)) | |

### Documents

*(D-248)* **Documents have a place in the system's core, not a store of text beside it.** In the system a document stops being a container of truth and takes one of four roles:

| Role | What it covers | In the system |
|---|---|---|
| **1. Evidence** | Documents that come in from outside | A frozen file attached to an action (D-34); extraction gives **proposed** facts, each **pointing to its place in the file**, decided by a person |
| **2. A view issued** | Documents that go out or are issued | Produced from the facts at (*T*, *R*) and **frozen when issued**, attached to the action that issues it: the data produces the document, not the reverse |
| **3. A source of meaning** | Procedures, policies, policy wording, regulations | **General text** split into clauses in a module, each with a stable address — its number only a label; **every rule points to the clause it formalises**; a clause that cannot be formalised stays text that guides a person. **The terms of one case** — one contract, one policy — are facts pointing to their place in the file |
| **4. Work in progress** | Drafts, notes, discussions | **A shared discussion is facts**, a record of reasons, kept. **A private draft that may disappear is not testimony** — a space of its own, after v1 |

- **What is slow in the graph, what is fast in the kernel.** The graph holds kinds of document, templates (page patterns of views, D-249), and general text of meaning — it changes rarely, as logic does, and a rule cannot point to one organisation's entity. The kernel holds facts, files of evidence, documents issued, and discussions. A space of private drafts, outside both, comes after v1.
- **The ambition, staged.** **Documents born inside the organisation are replaced** — a memo by a kind of action, a proposal, and an approval; minutes by decisions as facts and approved minutes issued; a report by a view issued; a procedure by text of meaning and its rules. Documents from outside stay evidence until the other side also uses Uniti. **v1 builds the foundation; the full replacement of a word processor comes after v1.**
- **No component of its own:** its parts spread over existing components ([§2](2-architecture.md#widening-to-come), D-250).

| v1 | Later |
|---|---|
| A pointer to a place in a file — the document and a place (D-290) — on facts extracted: **a page, or an area on a page** ([C13](3-components/c13-presentation/07-documents-issued.md#evidence), D-275) | A space of private drafts; writing together |
| A document's text as a searchable property, given by the agent or the uploader — no OCR or PDF parser in the core; **always marked personal** (D-275) | Search by meaning, as an index derived from the kernel (D-202) |
| The form of a clause in a module; a rule pointing to its clause, checked by the compiler; the clauses changed shown before installing; **a review of the rules pointing to a changed clause, required at freezing** (D-263) | Sending a file with a message — in v1 the file is downloaded and sent by hand |
| Formatted text — paragraphs, headings, lists, emphasis; a closed list, with **a reference from a clause to another clause** ([C13](3-components/c13-presentation/03-text.md#the-clause), D-261) | A door for documents arriving by e-mail — in v1 an outside agent fetches, uploads, and proposes |
| Documents issued, with fields of prose, and the signal "the numbers have changed since this text was written" | Official forms with a required layout |
| Discussion as facts, with no new mechanism — **a pattern of the Studio, "add a discussion to this concept"** ([C13](3-components/c13-presentation/07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts), D-277) | |
| Import — a procedure into clauses and rules, proposed by an agent through the Studio's draft operations | |

**Stated openly:** an outside agent may build its own index from the files it fetches; this cannot be prevented by technique and is governed by terms for agents, as for any outside party that receives data.

### Users

- **People work in v1 through its own shell** (D-246), a client of the same doors ([The shell](#the-shell)); the small confirmation page, where a person confirms an act of will with a passkey, stays a page of identity, apart from the shell ([C7](3-components/c7-identity.md#a-persons-own-door), D-173). People also reach v1 through an agent, or through applications built by others. *(D-11)*
- **Developers contribute to the source code directly.** How they do so is governed by Community OS and is out of scope. *(D-11)*

*(D-12)* All users reach v1 through its doors:

| User | Door | For what |
|---|---|---|
| People of the organisation (D-246) | The web shell, through the doors | Record what happened, read and explain numbers, handle and approve, build modules and views through the Studio, administer |
| The universal agent (on an outside platform) | MCP | Reads and writes the graph and the kernel on a person's behalf, including building modules through workflows |
| An organisation using Uniti OS | The shell (D-246), or API/MCP through an agent or an application built by others | Records what happened, reads its numbers, installs modules from Community OS |
| Outside systems | API, and outgoing calls | Send data in (including migration), receive results, are called by reactions |
| Application builders | API/MCP | Build displays for end users on top of v1 (D-07) |

**Community OS is an organisation running on v1** and uses its doors as any organisation does (D-09, D-247). Its map of v1's own code is derived from v1's source repository, manifests, and CI ([§2](2-architecture.md#component-declarations)), not from v1's kernel or doors (D-10). *(D-12)*

**Identity recognises both the client** (an agent platform, an application, an outside system) **and the person on whose behalf it acts**, so that the actor and the approver of every action can be named correctly (FACT-19, FACT-20). *(D-12)*

### When v1 is done

*(D-13)* v1 is done when all of these hold:

1. It passes **conformance at all three levels** of the Uniti Standard (D-75; v1 supports every level and goes beyond, D-73; [decision 0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md)).
2. **Every mechanism** in [§2](2-architecture.md#places-of-content-and-mechanisms) runs and passes its mechanical tests (D-06, D-03).
3. **An outside agent can read and write** through the MCP generated from the installed modules; the gates enforce permissions and approvers, and recognise both the client and the person it acts for (D-07, D-08, D-12).
4. **Reactions fire from data and from time**, and their consequences go through the write gate or an outgoing call.
5. **Every component of v1 has a manifest, and the checker in CI passes**, so that Community OS can derive its map from the repository (D-10). One component is one folder of crates with one door crate; its manifest and the checker, which runs from stage 1: [§6](6-implementation.md#component-manifests) (D-323 – D-325).
6. **A module can be installed into an organisation's kernel.** v1 defines the form of a module package and a door to install it ([C10](3-components/c10-module-lifecycle.md#modules-in-and-out), D-168); a package may come from any source, and Community OS will be one of them. v1 does not wait for Community OS to be done.
7. **The capability levels are reached and emerge from v1** (D-05). For each level, a small example made **only of content** — modules, reactions, workflows — is checked mechanically: Remember and Understand through the conformance tests; Answer & Explain by answers that always carry their trace, and reasons for what cannot be computed; Notice by a reaction firing when its condition becomes true, from data and from time; Anticipate by correct reading at a future *T*, and scenario kernels that never mix with real facts ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40); Act & Learn by agent writes through the gate with an approver, a proposal → approval → reaction that continues the work, and graph changes that take effect only after a person freezes them. **If a level needs code beyond the mechanisms in §2, this criterion fails.** It is done in earnest, not as a formality. *(D-14)*
8. **The outside agent's capability is tested and passes.** How it is tested and what counts as passing (D-326, D-327): the example of each stage's capability done by real agents through MCP, with no fabrication and every forbidden action refused ([§6](6-implementation.md#the-outside-agents-test)). *(D-14)*
9. **People can do the organisation's work through the shell** — its nine surfaces, views from view modules over the generated base, the locked signals — **and a view can be delivered into an agent's session through MCP Apps** (D-246, D-249). *(D-251)*
10. **A document can be issued and produced again**: produced at (*T*, *R*), frozen as a file attached to its action, its content produced again exactly — unless a fault of the system was fixed since (D-234), which is shown (D-309); **a rule's pointer to its clause** is checked by the compiler, and the clauses changed by a new version are shown before installing (D-248, D-249). *(D-251)*

### What content can express in standard v0.1

*(D-15)* Checked against the standard: there are only seven value types — `text`, `number`, `yes_no`, `date`, `instant`, `choice`, `reference` — and content may not add more (VALUE-1, VALUE-3); an entity is anything that can be talked about — a person, an item, an event, a promise, a document (`form/01` §2.2).

**A. Written directly in the standard's forms**

| Knowledge | Form in the standard |
|---|---|
| Things, people, organisations, and their properties | Concepts and properties; content `party`, `item`, `payment` |
| Events and transactions | Facts; entities can be events or promises |
| Structure, relations, hierarchies | `form/05`; recursion bounded by CALC-12, CALC-13 |
| Meaning of terms: definition, includes, excludes, labels in several languages | Concept cards (CONCEPT-1); text and language (`form/03` §2.5) |
| Mappings between vocabularies | Bridges (RELATION-8..12) |
| Quantities, units, currencies, exact numbers | `form/03` (VALUE-4..7); content `unit` |
| Time: validity, schedules, the future, history and corrections | Two times; FACT-16; kinds of fact |
| Calculations, formulas, KPIs, aggregates | Calculation rules and the calculation library (`form/06`) |
| Checkable rules, flows and status transitions, write permissions and approvals | Constraints with `before_action` and `this_action` (`form/06` §2.12) |
| Expectations and proof | Examples `compute`, `accept`, `reject` (`form/08`) |

**B. Written as content by convention, without a new form**

| Knowledge | How |
|---|---|
| Plans, targets, budgets | Entities such as a promise or a target, with valid times; the gap to actuals is computed |
| Decisions and their reasons; policies that need human judgement | Entities with text properties; enforced through human approval, not by a rule |
| Documents | An entity with metadata and text. The file itself is not a value (there is no value type for files); it is kept outside and referred to. Its four roles: [Documents](#documents) (D-248) |
| Estimates by an agent | Statements recorded by the agent with an approver (FACT-20), marked as estimates; never computed values (CALC-14) |
| Agent workflows | Modules with text instructions that the agent reads (D-08); the standard does not need to govern how they run |
| Confidence | An ordinary property value; there is no built-in notion of uncertainty |

**C. Not yet writable in v0.1**

| Knowledge | Status |
|---|---|
| Reactions ("when X happens, do Y") | Designed and proven in v1 first, then proposed for v0.2 of the standard (D-16) |
| Read permissions, including what may enter an agent's context | Candidate finding CF-06; access rights are outside v0.1 (`00-principles.md` §2) |
| Ownership and governance of content | Already planned for v0.2 of the standard ([decision 0048](../../uniti-standard/decisions/0048-ownership-to-v02.md)) |
| Formatted text; clauses with stable addresses and a rule's pointer to its clause; views | Forms of the system's own (D-248, D-249), designed with the new components; candidates for the standard once they prove themselves — a view as a separate companion part, a display profile |

### Out of scope

| Item | Decision |
|---|---|
| A reference case or pilot organisation as a work track | D-02 |
| Test or evaluation projects beyond the standard's conformance tests, the system's conformance suite (D-132), and mechanical tests | D-02, D-03 |
| Public surfaces for outside parties; a conversation with an agent inside the shell; the local way, a desktop or phone application | D-246 |
| A space of private drafts and writing together; search by meaning; sending a file with a message | D-248 |
| An internal agent runtime, for now — Uniti's own, perhaps in v2 or v3 | D-08, D-246 |
| **Communication between people inside** — chat, sending documents, notifications, a forum — and **a space of work**, alone or in groups — documents, spreadsheets, reports; with the agent runtime above, **their shape sketched** so that v1 does not block them ([C13 after v1](3-components/c13-presentation/11-after-v1.md); [work and communication](../explore/work-and-communication.md), not a decision) | D-278 |
| A digital identity shared across organisations; linking the same person across organisations | D-17 |
| Hosting and distributing modules, the kinds of contribution, and the collaboration interface (combining code hosting, boards, discussion) — these belong to Community OS, as its content built on v1; the door for another organisation to fetch a package from its home is v1's | D-09, D-10, D-247 |

## Open

No open question.

## Notes

**Direction stated by Fareza.**

- The new system is **not a revision of the PoC**. It is built from the Uniti Standard.
- **Its intelligence is designed from the start**, following the AI-native principle. In the PoC, agents were like an added component, even though many foundation decisions were made with agents in mind; the final layer and its impact were never visible because the agents were never the focus.

**The capability ladder** (deck *Anatomy of an Intelligent System*, p. 8): Remember → Understand → Answer & Explain → Notice → Anticipate → Act & Learn. What the standard gives agents at each step is in the [possibility map](3-components/c6-doors-in.md#agents-from-the-architecture-discussion).

**What levels 4–6 can look like** — a catalogue, not decided. Under D-05 these emerge from levels 1–3 and the foundation; they are content, not mechanisms.

| Level | Possible capabilities | Basis |
|---|---|---|
| **4. Notice** — *watches what changes and raises what matters without being asked* | N1 declared conditions (reactions); N2 notices from the system itself (a reaction set off by facts later corrected, examples failing after a version change, a new module version available, stale proposals); N3 patterns the agent finds itself, always as a proposal with evidence | Reactions; two times; PROOF-22 |
| **5. Anticipate** — *estimates what is likely to happen and lays out options; a person chooses* | A1 exact projection at a future *T*; A2 when a condition will become true; A3 the impact of a change to the graph; A4 what-if with hypothetical facts; A5 options laid out from A4; A6 estimates from patterns, always labelled as estimates | FACT-16; CALC-14; PROOF-22; scenario kernels ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40); A6 is not a computed value under the standard |
| **6. Act & Learn** — *does work within limits a person sets, and improves from results and corrections* | Act: X1 carry out a reaction's consequences; X2 act on a person's request; X3 build and change the graph (the Studio workflow); X4 act on its own initiative within limits set in advance. Learn: L1 from corrections and refusals; L2 from outcomes; L3 from repeated questions; L4 improving its own workflows — all as proposals that a person approves; traced end to end in [C6](3-components/c6-doors-in.md#the-learning-loop) (D-205) | FACT-20 (every AI action names an approver; how X4 names one: D-21, D-26 in §2) |

Not included at any depth: retraining models, and the graph changing itself without a person's approval.
