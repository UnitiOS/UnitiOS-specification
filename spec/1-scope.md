# §1 — Scope of v1

**Status: Done** (26 Oct 2026).

## Specification

### Purpose

**v1 is a foundation that integrates with Community OS / the MVP, so that people can contribute to the system and develop it further.** *(D-04)*

### In scope

- **Capabilities.** All six levels of the anatomy ladder are in v1: Remember, Understand, Answer & Explain, Notice, Anticipate, Act & Learn. Levels 4–6 emerge from levels 1–3; they are not separate mechanisms. *(D-05)*
- **What v1 builds.** A foundation: the graph and the kernel as the only places for content, and a small set of low-level mechanisms that run them ([§2](2-architecture.md#places-of-content-and-mechanisms), D-06). Every capability — including agent workflows and the Studio — is content written on top of that foundation.
- **Interfaces.** Only an API and MCP generated from the graph. *(D-07)*
- **Agents.** One universal agent that reads and writes; for now it runs on an outside platform as an MCP client ([§2](2-architecture.md#agents), D-08).
- **Contribution.** Every component of v1 and its code is declared, so that a graph can be derived from them ([§2](2-architecture.md#component-declarations), D-10).

### Users

- **People never interact with v1 directly.** *One narrow exception (D-173):* a small confirmation page, where a person confirms an act of will with a passkey; it shows no business display ([C7](3-components/c7-identity.md#a-persons-own-door)). v1 is only a foundation. People reach it through an agent, through Community OS, or through applications built by others. *(D-11)*
- **Developers contribute to the source code directly.** How they do so is governed by Community OS and is out of scope. *(D-11)*

*(D-12)* All users reach v1 through its doors:

| User | Door | For what |
|---|---|---|
| The universal agent (on an outside platform) | MCP | Reads and writes the graph and the kernel on a person's behalf, including building modules through workflows |
| An organisation using Uniti OS | API/MCP, through an agent or an application built by others | Records what happened, reads its numbers, installs modules from Community OS |
| Outside systems | API, and outgoing calls | Send data in (including migration), receive results, are called by reactions |
| Application builders | API/MCP | Build displays for end users on top of v1 (D-07) |

**Community OS is not a user of v1's doors.** It derives its map of v1 from v1's source repository, manifests, and CI ([§2](2-architecture.md#component-declarations-notes)), and modules live there (D-09). *(D-12, corrected 26 Oct)*

**Identity recognises both the client** (an agent platform, an application, an outside system) **and the person on whose behalf it acts**, so that the actor and the approver of every action can be named correctly (FACT-19, FACT-20). *(D-12)*

### When v1 is done

*(D-13)* v1 is done when all of these hold:

1. It passes **conformance at all three levels** of the Uniti Standard (D-75, which raised this from level 1: v1 supports every level and goes beyond, D-73; [decision 0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md)).
2. **Every mechanism** in [§2](2-architecture.md#places-of-content-and-mechanisms) runs and passes its mechanical tests (D-06, D-03).
3. **An outside agent can read and write** through the MCP generated from the installed modules; the gates enforce permissions and approvers, and recognise both the client and the person it acts for (D-07, D-08, D-12).
4. **Reactions fire from data and from time**, and their consequences go through the write gate or an outgoing call.
5. **Every component of v1 has a manifest, and the checker in CI passes**, so that Community OS can derive its map from the repository (D-10). The technical form of the manifest and the best way to declare and check it are still to be discussed (Q-19).
6. **A module can be installed into an organisation's kernel.** v1 defines the form of a module package and a door to install it; a package may come from any source, and Community OS will be one of them. *Defined by D-168* ([C10](3-components/c10-module-lifecycle.md#modules-in-and-out)). v1 does not wait for Community OS to be done.
7. **The capability levels are reached and emerge from v1** (D-05). For each level, a small example made **only of content** — modules, reactions, workflows — is checked mechanically: Remember and Understand through the conformance tests; Answer & Explain by answers that always carry their trace, and reasons for what cannot be computed; Notice by a reaction firing when its condition becomes true, from data and from time; Anticipate by correct reading at a future *T*, and scenario kernels that never mix with real facts ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40); Act & Learn by agent writes through the gate with an approver, a proposal → approval → reaction that continues the work, and graph changes that take effect only after a person freezes them. **If a level needs code beyond the mechanisms in §2, this criterion fails.** It is done in earnest, not as a formality. *(D-14)*
8. **The outside agent's capability is tested and passes.** How it is tested and what counts as passing: Q-23 in [§6](6-implementation.md#open). *(D-14)*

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
| Documents | An entity with metadata and text. The file itself is not a value (there is no value type for files); it is kept outside and referred to |
| Estimates by an agent | Statements recorded by the agent with an approver (FACT-20), marked as estimates; never computed values (CALC-14) |
| Agent workflows | Modules with text instructions that the agent reads (D-08); the standard does not need to govern how they run |
| Confidence | An ordinary property value; there is no built-in notion of uncertainty |

**C. Not yet writable in v0.1**

| Knowledge | Status |
|---|---|
| Reactions ("when X happens, do Y") | Designed and proven in v1 first, then proposed for v0.2 of the standard (D-16) |
| Read permissions, including what may enter an agent's context | Candidate finding CF-06; access rights are outside v0.1 (`00-principles.md` §2) |
| Ownership and governance of content | Already planned for v0.2 of the standard ([decision 0048](../../uniti-standard/decisions/0048-ownership-to-v02.md)) |

### Out of scope

| Item | Decision |
|---|---|
| A reference case or pilot organisation as a work track | D-02 |
| Test or evaluation projects beyond the standard's conformance tests, the system's conformance suite (D-132), and mechanical tests | D-02, D-03 |
| An end-user application or display beyond the API and MCP | D-07 |
| An internal agent runtime, for now | D-08 |
| A digital identity shared across organisations; linking the same person across organisations | D-17 |
| Hosting and distributing modules, the kinds of contribution, and the collaboration interface (combining code hosting, boards, discussion) — these belong to Community OS | D-09, D-10 |

## Open

Nothing open. New out-of-scope items may still be added under Out of scope.

## Notes

**Direction stated by Fareza.**

- The new system is **not a revision of the PoC**. It is built from the Uniti Standard.
- **Its intelligence is designed from the start**, following the AI-native principle. In the PoC, agents were like an added component, even though many foundation decisions were made with agents in mind; the final layer and its impact were never visible because the agents were never the focus.

**The capability ladder** (deck *Anatomy of an Intelligent System*, p. 8): Remember → Understand → Answer & Explain → Notice → Anticipate → Act & Learn. What the standard gives agents at each step is in the [possibility map](3-components/c6-doors-in.md#agents-from-the-architecture-discussion).

**What levels 4–6 can look like** — a catalogue from the discussion of 26 Oct, not decided. Under D-05 these emerge from levels 1–3 and the foundation; they are content, not mechanisms.

| Level | Possible capabilities | Basis |
|---|---|---|
| **4. Notice** — *watches what changes and raises what matters without being asked* | N1 declared conditions (reactions); N2 notices from the system itself (a reaction set off by facts later corrected, examples failing after a version change, a new module version available, stale proposals); N3 patterns the agent finds itself, always as a proposal with evidence | Reactions; two times; PROOF-22 |
| **5. Anticipate** — *estimates what is likely to happen and lays out options; a person chooses* | A1 exact projection at a future *T*; A2 when a condition will become true; A3 the impact of a change to the graph; A4 what-if with hypothetical facts; A5 options laid out from A4; A6 estimates from patterns, always labelled as estimates | FACT-16; CALC-14; PROOF-22; scenario kernels ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40); A6 is not a computed value under the standard |
| **6. Act & Learn** — *does work within limits a person sets, and improves from results and corrections* | Act: X1 carry out a reaction's consequences; X2 act on a person's request; X3 build and change the graph (the Studio workflow); X4 act on its own initiative within limits set in advance. Learn: L1 from corrections and refusals; L2 from outcomes; L3 from repeated questions; L4 improving its own workflows — all as proposals that a person approves; *traced end to end by D-205* ([C6](3-components/c6-doors-in.md#the-learning-loop)) | FACT-20 (every AI action names an approver; how X4 names one: D-21, D-26 in §2) |

Not included at any depth: retraining models, and the graph changing itself without a person's approval.

**The application layer for users.**

- The standard deliberately does not govern display (`00-principles.md` §2). With D-07, whatever a person running a shop, a clinic, or a school sees is built by others on top of the API and MCP — including by the users themselves.
- The PoC screens proved the ideas but were too technical for most people.
- The standard's guide says software built on it may offer forms or an assistant, and leaves this open ([introduction §5](../../uniti-standard/guide/introduction.md#5-questions-people-ask)).
