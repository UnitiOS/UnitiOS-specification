# System Design — The First System Built on the Uniti Standard

This directory produces one thing: **the specification and implementation guide** for the first system built on the [Uniti Standard](../uniti-standard/README.md) ([D-01](log.md)). Working rules are in [`CLAUDE.md`](CLAUDE.md).

*Status on 2 Nov 2026: §1 and §2 done. Kernel (C1): parts A–D decided (D-32 – D-48); parts E–F wait for a joint session on storage and speed with the evaluator (D-47, D-49). Graph (C2): part A, the concept (D-50 – D-52); part B, the shape — four layers, compiler, doors (D-60 – D-66); part C, the content, C0–C5 (D-67 – D-77), with paper test A passed (D-78), C6, the marker for settings (D-79), C7, the four new forms (D-80 – D-83), and C8, base modules, the application, and the birth package (D-84 – D-88). Across the system: keep, extend, propose (D-59, D-74, D-75). Paper test B passed (D-89); part C closed with the concrete doors (D-90). Next: C2 part D, agents.*

## Structure

| Place | Contents |
|---|---|
| [`CLAUDE.md`](CLAUDE.md) | Working rules: sources of truth, accuracy, where things go, how the directory may grow |
| [`log.md`](log.md) | One line per decision (D-xx), withdrawn questions, and points settled that must not be revisited |
| [`spec/`](spec/) | **The specification** — one file per section; a component file is created when its discussion starts, and becomes a folder when it outgrows one file |
| [`appendix/`](appendix/) | Supporting analyses that a specification section cites |
| [`test/`](test/README.md) | Short, time-boxed checks allowed by D-03 |
| [`tools/`](tools/README.md) | Scripts that check the directory itself: links, IDs, statuses. Not part of the specification |
| [`standard-findings.md`](standard-findings.md) | Candidate *findings* for the Uniti Standard |
| [`ecosystem.md`](ecosystem.md) | Notes on ownership and value in the ecosystem around modules; not decisions, not part of the specification |

## Sections

Statuses: **Not started**, **In discussion**, **Done**. A section is done when it has no open items.

| § | Section | File | Status | Open questions |
|---|---|---|---|---|
| 1 | Scope of v1 — purpose, in and out of scope, users, when v1 is done | [`spec/1-scope.md`](spec/1-scope.md) | Done | — |
| 2 | Architecture — places of content, mechanisms, principles, components and their boundaries, main paths | [`spec/2-architecture.md`](spec/2-architecture.md) | Done; its component questions move to the component files | Q-05 – Q-07, Q-13, Q-19, Q-25, Q-27, Q-30, by component |
| 3 | Components — one file or folder per component | `spec/3-components/` — [C1 kernel](spec/3-components/c1-kernel/README.md), [C2 model store](spec/3-components/c2-model-store/README.md) | C1 kernel: parts A–D decided, E–F after the graph and the evaluator. C2 model store (the graph): in discussion — parts A–C decided and closed; part D (agents) next | Q-03, Q-26 |
| 4 | Cross-cutting — refusals and errors, versions, observability, performance targets, personal data (CONCEPT-20) | `spec/4-cross-cutting.md` | Not started; created when discussed | — |
| 5 | Technology | [`spec/5-technology.md`](spec/5-technology.md) | Not started | Q-15, Q-16 |
| 6 | Implementation — stages, testing, change control | [`spec/6-implementation.md`](spec/6-implementation.md) | In discussion (testing decided, D-03, D-14) | Q-23 |

**Order of work:** §1 → §2 → components, most impact first *(D-47, which replaced D-31)*: (1) C1 kernel parts A–D, then C2 model store (the graph); (2) C4 write gate, C3 evaluator, C9 change tracker, then C1 parts E–F together with C3 as one session on storage and speed; (3) C10 module lifecycle, C7 identity, C12 read gate; (4) C5 reactions and clock, C6 doors in, C11 doors out → §4 → §5 → §6.

## Map of topics

Where each topic is decided: **one main place** per topic. Search [`log.md`](log.md) for the decisions behind it. When a section or a part file is added, it is added here ([`CLAUDE.md`](CLAUDE.md) §5).

**The whole system**

| Topic | Main place |
|---|---|
| Purpose, scope, users, when v1 is done | [§1 Scope](spec/1-scope.md) |
| What content can and cannot express in the standard's v0.1 | [§1](spec/1-scope.md#what-content-can-express-in-standard-v01) |
| Principles and invariants — keep, extend, propose; no logic in code | [§2](spec/2-architecture.md#principles-and-invariants) |
| The components and their duties | [§2](spec/2-architecture.md#components) |
| The five main paths: write, read, reaction, an agent's request, installing | [§2](spec/2-architecture.md#main-paths) |
| Agents: one universal agent outside v1, its four roles | [§2](spec/2-architecture.md#agents) |
| Approval: at once, later by proposal, in advance | [§2](spec/2-architecture.md#approval) |
| Module lifecycle; Community OS and organisations; the Studio as a meta module | [§2](spec/2-architecture.md#module-lifecycle) |
| Outgoing effects as facts; channels | [§2](spec/2-architecture.md#outgoing-effects-and-outside-systems) |
| Identity across organisations | [§2](spec/2-architecture.md#identity-across-organisations) |
| Migration | [§2](spec/2-architecture.md#migration) |
| Request keys, rejection records, projections, the simulated clock | [§2](spec/2-architecture.md#smaller-boundary-decisions) |
| Component declarations (manifests) | [§2](spec/2-architecture.md#component-declarations) |
| Testing; speed and load; the four reference loads | [§6](spec/6-implementation.md#testing) |

**The kernel** — [folder](spec/3-components/c1-kernel/README.md)

| Topic | Main place |
|---|---|
| What the kernel is; what may enter; files; a small kernel | [01 concept](spec/3-components/c1-kernel/01-concept.md) |
| One organisation; kinds of kernel (main, test, scenario, example) | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) |
| Birth, relocation, export, destruction, recovery | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| Personal data and redaction | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| The parts of an action and a fact; values; entities | [03 content](spec/3-components/c1-kernel/03-content.md) |
| Reading at two times; corrections and retractions | [03](spec/3-components/c1-kernel/03-content.md#reading-at-two-times) |
| The kernel's doors | [04 doors](spec/3-components/c1-kernel/04-doors.md) |
| Storage and speed — **not decided yet**; material for parts E–F | [README notes](spec/3-components/c1-kernel/README.md#inputs-for-part-e-storage-and-speed) |

**The graph** — [folder](spec/3-components/c2-model-store/README.md)

| Topic | Main place |
|---|---|
| What the graph is; the boundary with the kernel; its disciplines | [01 concept](spec/3-components/c2-model-store/01-concept.md) |
| Module text, module store, compiled model, compiler | [02 shape](spec/3-components/c2-model-store/02-shape.md) |
| The graph's doors — the 46 concrete doors | [03 doors](spec/3-components/c2-model-store/03-doors.md) |
| Values, units, choice lists | [04](spec/3-components/c2-model-store/04-vocabulary.md#values) |
| Concepts and properties; kinds of action; bridges | [04 vocabulary](spec/3-components/c2-model-store/04-vocabulary.md) |
| Calculation rules, constraints, extensions of the language, the meta view | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints) |
| The module header; examples as proof, contract, teaching material | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| Settings | [06](spec/3-components/c2-model-store/06-settings.md) |
| Reactions | [07](spec/3-components/c2-model-store/07-reactions.md) |
| Mappings (outside systems, Uniti to Uniti) | [08](spec/3-components/c2-model-store/08-mappings.md) |
| Read rules (who may know what) | [09](spec/3-components/c2-model-store/09-read-rules.md) |
| Agent workflows (an agent's fence and brief) | [10](spec/3-components/c2-model-store/10-agent-workflows.md) |
| Base modules, the application, the birth package | [11](spec/3-components/c2-model-store/11-base-modules.md) |
| Agents reading and building the graph; the learning loop — **next: part D** | [README open](spec/3-components/c2-model-store/README.md#open) |

**Components not designed yet** — what has been gathered for them, waiting until their discussion starts

| Component | Gathered in |
|---|---|
| C3 Evaluator | [§2 notes](spec/2-architecture.md#c3-evaluator) |
| C4 Write gate | [§2 notes](spec/2-architecture.md#c4-write-gate) |
| C5 Reactions and clock | [§2 notes](spec/2-architecture.md#c5-reaction-engine-and-scheduler) |
| C6 Doors in (API and MCP) | [§2 notes](spec/2-architecture.md#c6-doors-api-and-mcp); [agents notes](spec/2-architecture.md#agents-notes) |
| C7 Identity | [§2 notes](spec/2-architecture.md#c7-identity) |
| C9 Change tracker | Only its duties in [§2 Components](spec/2-architecture.md#components) |
| C10 Module lifecycle | [§2 notes](spec/2-architecture.md#c10-module-lifecycle) |
| C11 Doors out | [§2 notes](spec/2-architecture.md#c11-doors-out) |
| C12 Read gate | [§2 Read permissions](spec/2-architecture.md#read-permissions); what read rules defer to it in [graph 09](spec/3-components/c2-model-store/09-read-rules.md) |
| Open questions by component | [§2 Open](spec/2-architecture.md#open) |

**Outside the specification:** candidate findings for the standard — [`standard-findings.md`](standard-findings.md); ownership and value — [`ecosystem.md`](ecosystem.md); paper tests — [`appendix/`](appendix/).

## Related directories

- [`uniti-standard/`](../uniti-standard/README.md) — the standard this system is built on. Where it defines a result, the system follows it; where it is silent or has holes, the system decides and records a candidate finding ([`CLAUDE.md`](CLAUDE.md) §2).
- [`PoC/`](../PoC/README.md) — the closed prototypes: a source of lessons, not a code base.
- [`doc/`](../doc/) — vision documents (PDF).
