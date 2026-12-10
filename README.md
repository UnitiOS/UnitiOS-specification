# System Design — The First System Built on the Uniti Standard

This directory produces one thing: **the specification and implementation guide** for the first system built on the [Uniti Standard](../uniti-standard/README.md) ([D-01](log.md)). Working rules are in [`CLAUDE.md`](CLAUDE.md).

## Uniti in plain words

**Uniti** is a project that wrote a standard: [the Uniti Standard](../uniti-standard/README.md), a shared way to record what an organisation knows — what happened, what is true, and how its numbers are worked out. **This directory specifies the first system built on it**, Uniti OS; v1 is its first version. v1 is **a foundation**: an organisation's facts live in **a kernel**, only ever added, with two times; what they mean — concepts, rules, permissions, reactions, workflows — lives in **a graph** of versioned modules. Every capability, from remembering and explaining a number to acting, noticing, and anticipating, is **content written in modules**, not code. **People** work through v1's own web shell; **agents and outside systems** through an API and MCP generated from the graph — all through the same doors, so that every write passes one write gate and every release of meaning one read gate. **Documents** have a place in the core: evidence that comes in, and documents issued from the facts and produced again exactly. Agents run outside v1, on outside platforms, and an approval always comes from a person. **Community OS**, where modules are shared and built together, is not part of v1: it is an organisation running on v1, built later as its first modules.

## Status

The specification is **complete in its build-ready edition**: every component cleaned to state only what holds now, each with a build sheet and numbered doors, and tests of readiness run on nine components, the kernel, the graph and presentation still to come ([§6, handing over](spec/6-implementation.md#handing-over-to-implementation)). **Next:** its closing — a blind paper test and a consistency check — then [stage 0](spec/6-implementation.md#stages) of implementation.

**The progress of implementation:** kept in the README of the repository of implementation *(link added when stage 0 creates it)*.

## The components

The twelve components of v1 ([§2](spec/2-architecture.md#components)). Every activity is one trigger followed by one or more **crossings** of the system's boundary, **each crossing with one judge**; doors carry and never judge ([§2, main paths](spec/2-architecture.md#main-paths)).

```mermaid
flowchart TB
    people(["People"])
    agents(["Agents on outside platforms"])
    systems(["Outside systems"])

    subgraph sg_edge["The edge: doors carry, never judge"]
        C14["C14 Web shell"]
        C6["C6 Doors in<br/>API and MCP"]
        C7["C7 Identity"]
        C11["C11 Doors out"]
    end

    subgraph sg_judges["Three crossings, one judge each"]
        C4{{"C4 Write gate<br/>judge of facts in"}}
        C10{{"C10 Module lifecycle<br/>judge of the model in"}}
        C12{{"C12 Read gate<br/>judge of meaning out"}}
    end

    subgraph sg_inside["Inside"]
        C13["C13 Presentation"]
        C3["C3 Evaluator"]
        C5["C5 Reactions and clock"]
        C1[("C1 Kernel<br/>the facts")]
        C2[("C2 Model store<br/>the graph")]
    end

    people --> C14
    C14 -->|"only through the doors"| C6
    agents -->|"MCP"| C6
    systems -->|"API, messages in"| C6
    C6 -->|"who comes"| C7
    C6 -->|"facts in"| C4
    C6 -->|"the model in"| C10
    C6 -->|"meaning out"| C12
    C6 -->|"a page"| C13
    C13 -->|"asks as the reader"| C12
    C12 -->|"computes"| C3
    C4 -->|"constraints"| C3
    C4 -->|"records"| C1
    C3 --> C1
    C3 --> C2
    C10 -->|"freezes, installs"| C2
    C10 -->|"the cut"| C4
    C5 -->|"changes of conditions"| C3
    C5 -->|"its own action"| C4
    C11 -->|"decisions to send"| C3
    C11 -->|"content released"| C12
    C11 -->|"calls, e-mail"| systems
    C11 -->|"wakes"| agents
```

**The stages of implementation** — each adds one capability and cuts through every layer; stages 1 – 8 are the core of v1, and the format of the data is frozen at the end of stage 8 ([§6, stages](spec/6-implementation.md#stages)):

```mermaid
flowchart LR
    S0["0 Preparing"] --> S1["1 Remember"] --> S2["2 Understand,<br/>Answer and Explain"] --> S3["3 Act"] --> S4["4 Notice"] --> S5["5 Learn and build"] --> S6["6 Anticipate"] --> S7["7 Presentation<br/>and documents"] --> S8["8 Hardening<br/>and freezing"]
```

## Two ways of reading

| Reader | Read first | Then | Background |
|---|---|---|---|
| **People** | This README; [§1 Scope](spec/1-scope.md) | The "*In short*" and [the system's own terms](spec/2-architecture.md#the-systems-own-terms) of [§2](spec/2-architecture.md); then the "*In short*" at the head of any component ([the list](spec/2-architecture.md#components)) | [`log.md`](log.md) for the reason behind a decision |
| **Coding agents** (D-334) | **Only [`spec/`](spec/) and [the standard](../uniti-standard/README.md).** Start at [§6 stages](spec/6-implementation.md#stages) and [component manifests](spec/6-implementation.md#component-manifests) | The build sheet of the component being built ([the map of topics](#map-of-topics)); the system's own terms in [§2](spec/2-architecture.md#the-systems-own-terms); the samples in [`spec/conformance/`](spec/conformance/README.md); the stage's files below | `log.md`, `explore/`, `appendix/`, `test/` — opened only to find a reason |

## Ways of reading per stage

For every stage, also: [§2 terms](spec/2-architecture.md#the-systems-own-terms) and [main paths](spec/2-architecture.md#main-paths); [§6 stages](spec/6-implementation.md#stages) with its rules for every stage; [testing](spec/6-implementation.md#testing) and [change control](spec/6-implementation.md#change-control); the matters decided at implementation, column "Stage" of [§6 notes](spec/6-implementation.md#notes); [the catalogue of codes](spec/4-cross-cutting.md#the-catalogue-of-codes).

| Stage | Capability | Read | Conformance suites ([`spec/conformance/`](spec/conformance/README.md)) |
|---|---|---|---|
| 0 | Preparing | [§6 the frame](spec/6-implementation.md#the-frame-of-implementation); the order of preparing in [stages](spec/6-implementation.md#stages); [handing over](spec/6-implementation.md#handing-over-to-implementation); [component manifests](spec/6-implementation.md#component-manifests); [the maintainer's handbook](spec/6-implementation.md#the-maintainers-handbook) — the sheet of the keys; [§5](spec/5-technology.md#specification) — keys, releases, CI, tools; [C14 build sheet](spec/3-components/c14-web-shell.md#build-sheet) — the tool for the browser's libraries | — |
| 1 | Remember | **Its own:** [C1](spec/3-components/c1-kernel/README.md) and [its build sheet](spec/3-components/c1-kernel/06-closing.md#build-sheet); [C2](spec/3-components/c2-model-store/README.md) — [shape](spec/3-components/c2-model-store/02-shape.md), [doors](spec/3-components/c2-model-store/03-doors.md), [base modules](spec/3-components/c2-model-store/11-base-modules.md), [the module text](spec/3-components/c2-model-store/12-module-text-format.md), [build sheet](spec/3-components/c2-model-store/13-closing.md#build-sheet); [C4](spec/3-components/c4-write-gate.md#build-sheet); [C6](spec/3-components/c6-doors-in.md#build-sheet); [C7](spec/3-components/c7-identity.md#build-sheet), [a person's own door](spec/3-components/c7-identity.md#a-persons-own-door); [C14](spec/3-components/c14-web-shell.md); [C13 concept](spec/3-components/c13-presentation/01-concept.md) and [the generated base](spec/3-components/c13-presentation/04-generated-base.md). **Ahead of their stage** ([what stage 1 takes](spec/6-implementation.md#what-stage-1-takes-from-later-stages)): [C3 doors](spec/3-components/c3-evaluator.md#the-evaluators-doors), [C5 doors](spec/3-components/c5-reactions-and-clock.md#its-doors), [C10](spec/3-components/c10-module-lifecycle.md#build-sheet), [C12 doors](spec/3-components/c12-read-gate.md#its-doors) | Runs `module-text/`, `system/`, and `read/` in part, and the standard's cases with no calculation rule; **brings `read/` in line** |
| 2 | Understand, Answer & Explain | [C3](spec/3-components/c3-evaluator.md) and [its build sheet](spec/3-components/c3-evaluator.md#build-sheet); [C12](spec/3-components/c12-read-gate.md) in full, [its doors](spec/3-components/c12-read-gate.md#its-doors); [C2 rules and examples](spec/3-components/c2-model-store/05-rules-and-examples.md), [read rules](spec/3-components/c2-model-store/09-read-rules.md); [the extensions of the rule language](spec/3-components/c2-model-store/12-module-text-format.md#the-extensions-of-the-rule-language) | Runs `rules/` and `read/` in full; the standard's conformance at all three levels |
| 3 | Act | [C4 who acts, and approval](spec/3-components/c4-write-gate.md#who-acts-and-approval), [agents and workflows at the gate](spec/3-components/c4-write-gate.md#agents-and-workflows-at-the-gate), [special actions](spec/3-components/c4-write-gate.md#special-actions); [§2 approval](spec/2-architecture.md#approval); [C7 a person's own door](spec/3-components/c7-identity.md#a-persons-own-door); [C2 agent workflows](spec/3-components/c2-model-store/10-agent-workflows.md), [their form](spec/3-components/c2-model-store/12-module-text-format.md#the-agent-workflow); [C13 meeting the gates](spec/3-components/c13-presentation/08-meeting-the-gates.md); "my list" in [§4](spec/4-cross-cutting.md#what-the-organisation-sees) | Runs `workflows/`; **brings `workflows/` in line** |
| 4 | Notice | [C5](spec/3-components/c5-reactions-and-clock.md) and [its doors](spec/3-components/c5-reactions-and-clock.md#its-doors); [C11](spec/3-components/c11-doors-out.md) and [its doors](spec/3-components/c11-doors-out.md#its-doors); [C6 messages from outside](spec/3-components/c6-doors-in.md#messages-from-outside); [C2 reactions](spec/3-components/c2-model-store/07-reactions.md), [mappings](spec/3-components/c2-model-store/08-mappings.md); the forms [reaction](spec/3-components/c2-model-store/12-module-text-format.md#the-reaction), [incoming](spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping) and [outgoing mapping](spec/3-components/c2-model-store/12-module-text-format.md#the-outgoing-mapping) | Runs `reactions/` and `mappings/`; **brings both in line** |
| 5 | Learn and build | [C10](spec/3-components/c10-module-lifecycle.md) and [its build sheet](spec/3-components/c10-module-lifecycle.md#build-sheet); [§2 module lifecycle](spec/2-architecture.md#module-lifecycle), [Community OS's place and owner names](spec/2-architecture.md#community-oss-place-and-owner-names); [C6 building through the Studio](spec/3-components/c6-doors-in.md#building-through-the-studio), [the learning loop](spec/3-components/c6-doors-in.md#the-learning-loop); [C11 doors](spec/3-components/c11-doors-out.md#its-doors) 1 – 4; [C7 the life of an identity](spec/3-components/c7-identity.md#the-life-of-an-identity); [C13 composition and life cycle](spec/3-components/c13-presentation/05-composition-and-life-cycle.md); [§4 the authenticity of module packages](spec/4-cross-cutting.md#the-authenticity-of-module-packages) | — |
| 6 | Anticipate | [C3 anticipating and testing](spec/3-components/c3-evaluator.md#anticipating-and-testing); [C1 kinds of kernel](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel); [C5 the clock and "now"](spec/3-components/c5-reactions-and-clock.md#the-clock-and-now) | — |
| 7 | Presentation and documents | [C13](spec/3-components/c13-presentation/README.md), every part, and [its doors](spec/3-components/c13-presentation/01-concept.md#its-doors); [C14](spec/3-components/c14-web-shell.md); [§1 the shell](spec/1-scope.md#the-shell), [documents](spec/1-scope.md#documents); [§2 presentation](spec/2-architecture.md#presentation); [the forms of presentation](spec/3-components/c2-model-store/12-module-text-format.md#the-forms-of-presentation); [§5](spec/5-technology.md#specification) — the shell, PDF/A | — |
| 8 | Hardening and freezing | [C1 physical form](spec/3-components/c1-kernel/05-physical-form.md); [§4](spec/4-cross-cutting.md) — personal data, observability, performance targets; [§6 the point of freezing](spec/6-implementation.md#the-frame-of-implementation), [reference loads](spec/6-implementation.md#reference-loads), [targets](spec/6-implementation.md#targets-and-failure-criteria), [the outside agent's test](spec/6-implementation.md#the-outside-agents-test); [C12 speed](spec/3-components/c12-read-gate.md#speed) | — |

## Sections

Statuses: **Not started**, **In discussion**, **Done**. A section is done when it has no open items.

| § | Section | File | Status | Open questions |
|---|---|---|---|---|
| 1 | Scope of v1 — purpose, in and out of scope, the shell, documents, users, when v1 is done | [`spec/1-scope.md`](spec/1-scope.md) | Done | — |
| 2 | Architecture — the system's own terms, principles, places of content and mechanisms, components and their boundaries, main paths | [`spec/2-architecture.md`](spec/2-architecture.md) | Done | — |
| 3 | Components — one file or folder per component | `spec/3-components/` — [C1 kernel](spec/3-components/c1-kernel/README.md), [C2 model store](spec/3-components/c2-model-store/README.md), [C3 evaluator](spec/3-components/c3-evaluator.md), [C4 write gate](spec/3-components/c4-write-gate.md), [C5 reactions and clock](spec/3-components/c5-reactions-and-clock.md), [C6 doors in](spec/3-components/c6-doors-in.md), [C7 identity](spec/3-components/c7-identity.md), [C10 module lifecycle](spec/3-components/c10-module-lifecycle.md), [C11 doors out](spec/3-components/c11-doors-out.md), [C12 read gate](spec/3-components/c12-read-gate.md), [C13 presentation](spec/3-components/c13-presentation/README.md), [C14 web shell](spec/3-components/c14-web-shell.md) | Done — every component with its build sheet | — |
| 4 | Cross-cutting — security, refusals and errors, personal data, versions, observability, performance targets | [`spec/4-cross-cutting.md`](spec/4-cross-cutting.md) | Done | — |
| 5 | Technology | [`spec/5-technology.md`](spec/5-technology.md) | Done | — |
| 6 | Implementation — testing, change control, the frame, stages, manifests, the outside agent's test, operations, handing over | [`spec/6-implementation.md`](spec/6-implementation.md) | Done | — |

## Structure

| Place | Contents | Kind |
|---|---|---|
| [`README.md`](README.md) | The front door: Uniti in plain words, the status, the components, ways of reading, the map of topics | Guide |
| [`CLAUDE.md`](CLAUDE.md) | Working rules: sources of truth, accuracy, where things go, how the directory may grow | Rules of this directory |
| [`spec/`](spec/) | One file per section; a component is a file, or a folder when it outgrew one | **The specification** |
| [`spec/conformance/`](spec/conformance/README.md) | The system's own conformance suites: the samples of its forms | **The specification** |
| [`log.md`](log.md) | One line per decision (D-xx), withdrawn questions, and points settled that must not be revisited | Background — not specification |
| [`explore/`](explore/README.md) | Topics that may widen or re-evaluate the design; not decisions | Background — not specification |
| [`appendix/`](appendix/) | Supporting analyses that a specification section cites | Background — not specification |
| [`test/`](test/README.md) | Short, time-boxed checks allowed by D-03 | Background — not specification |
| [`standard-findings.md`](standard-findings.md) | Candidate *findings* for the Uniti Standard | Background — not specification |
| [`ecosystem.md`](ecosystem.md) | Notes on ownership and value in the ecosystem around modules; not decisions | Background — not specification |
| [`tools/`](tools/README.md) | Scripts that check links, IDs, statuses | Checks of this directory |

## Map of topics

Where each topic is decided: **one main place** per topic. Search [`log.md`](log.md) for the decisions behind it. When a section or a part file is added, it is added here ([`CLAUDE.md`](CLAUDE.md) §5).

**Scope and architecture**

| Topic | Main place |
|---|---|
| Purpose, scope, users, when v1 is done | [§1 Scope](spec/1-scope.md) |
| The shell: its users, what v1 holds and what comes later | [§1](spec/1-scope.md#the-shell) |
| Documents: the four roles, slow in the graph and fast in the kernel, what v1 holds | [§1](spec/1-scope.md#documents) |
| What content can and cannot express in the standard's v0.1 | [§1](spec/1-scope.md#what-content-can-express-in-standard-v01) |
| What is out of scope | [§1](spec/1-scope.md#out-of-scope) |
| The system's own terms — time and order, kernels and modules, crossings and doors, reading, approval and agents, outgoing, testing, the shell | [§2](spec/2-architecture.md#the-systems-own-terms) |
| Principles and invariants — keep, extend, propose; no logic in code | [§2](spec/2-architecture.md#principles-and-invariants) |
| The graph and the kernel the only places of content; the mechanisms | [§2](spec/2-architecture.md#places-of-content-and-mechanisms) |
| Kernels, modules, and projections; Community OS an organisation running on v1 | [§2](spec/2-architecture.md#kernels-modules-and-projections) |
| The components and their duties; the three tests of a boundary, each component's role in one sentence | [§2](spec/2-architecture.md#components) |
| Crossings and triggers: three crossings with one judge each, three triggers, seven rules, determinism; the eight main paths | [§2](spec/2-architecture.md#main-paths) |
| Agents: one universal agent outside v1, its four roles | [§2](spec/2-architecture.md#agents) |
| Presentation: one layer, two outputs; views in modules over a generated base; locked style and signals; preferences | [§2](spec/2-architecture.md#presentation) |
| Approval: at once, later by proposal, in advance | [§2](spec/2-architecture.md#approval) |
| Module lifecycle; Community OS and organisations; the Studio as a meta module | [§2](spec/2-architecture.md#module-lifecycle) |
| Community OS a registry and a home, not a parent; owner names unique by a signed certificate of name; the organisation's key in the certificate | [§2](spec/2-architecture.md#community-oss-place-and-owner-names) |
| Outgoing effects as facts; channels | [§2](spec/2-architecture.md#outgoing-effects-and-outside-systems) |
| Read permissions | [§2](spec/2-architecture.md#read-permissions) |
| Identity across organisations | [§2](spec/2-architecture.md#identity-across-organisations) |
| Migration | [§2](spec/2-architecture.md#migration) |
| Request keys, rejection records, projections, the simulated clock | [§2](spec/2-architecture.md#smaller-boundary-decisions) |
| Component declarations (manifests) | [§2](spec/2-architecture.md#component-declarations); [§6](spec/6-implementation.md#component-manifests) |
| What the shell, presentation, and documents ask of each component | [§2](spec/2-architecture.md#widening-to-come) |
| The paper test across the main paths: goals, paths, method, cases | [appendix](appendix/main-paths-paper-test.md) |

**Technology and implementation**

| Topic | Main place |
|---|---|
| Technology: the two filters — licence, and where v1 runs; the stack of v1; what the PoC leaves | [§5](spec/5-technology.md#specification) |
| v1's own licence — Apache-2.0; the passkey library and the narrow exception to the first filter | [§5](spec/5-technology.md#specification) |
| The web shell's technology — TypeScript, React, React Aria; the file of a document issued — PDF/A by Typst | [§5](spec/5-technology.md#specification) |
| The keys in two levels — a root offline, working keys; the key of names; the tools that guard libraries | [§5](spec/5-technology.md#specification) |
| Two kinds of release; where v1 runs; CI; the store of files | [§5](spec/5-technology.md#specification) |
| The keys completed — purpose, certificates, revocation by the root, the list of genuine versions; a release built twice | [§5](spec/5-technology.md#closing-of-the-technology-section); [appendix](appendix/technology-blind-test.md) |
| Testing; the system's own conformance suites to the same bar; speed and load; the checks made, kept as a reference | [§6](spec/6-implementation.md#testing); [`test/`](test/README.md) |
| The four reference loads | [§6](spec/6-implementation.md#reference-loads) |
| Targets and failure criteria | [§6](spec/6-implementation.md#targets-and-failure-criteria) |
| Change control: the specification changed first; the line is behaviour | [§6](spec/6-implementation.md#change-control) |
| The frame of implementation: two environments, four phases; the point of freezing the format of the data and its gates | [§6](spec/6-implementation.md#the-frame-of-implementation) |
| The stages: cut by capability as vertical slices; the core of v1; the eight stages, their scope and exit; the rules for every stage; the order of preparing | [§6](spec/6-implementation.md#stages) |
| What stage 1 takes from later stages; the harness of conformance | [§6](spec/6-implementation.md#what-stage-1-takes-from-later-stages) |
| Component manifests: one component a folder of crates with one door crate; the manifest; the doors as a numbered table; the checker in CI | [§6](spec/6-implementation.md#component-manifests) |
| The outside agent's test: what is judged, how it runs, what counts as passing | [§6](spec/6-implementation.md#the-outside-agents-test) |
| Operations: security releases, the review of libraries, backups off the machine, notices to the operator, a second person | [§6](spec/6-implementation.md#operations) |
| Handing over: the build-ready edition, how the repository of implementation reaches the specification, the environment of Claude Code, the README as the front door | [§6](spec/6-implementation.md#handing-over-to-implementation) |
| The maintainer's handbook; the sheets of what cannot be made again | [§6](spec/6-implementation.md#the-maintainers-handbook) |
| The matters decided at implementation, each with its stage | [§6 notes](spec/6-implementation.md#notes) |
| The system's own conformance suites; their known debt and the stage that clears it | [`spec/conformance/`](spec/conformance/README.md); [known debt](spec/conformance/README.md#known-debt) |

**The kernel (C1)** — [folder](spec/3-components/c1-kernel/README.md)

| Topic | Main place |
|---|---|
| The kernel as a whole; its parts in reading order | [C1](spec/3-components/c1-kernel/README.md) |
| What the kernel is; what may enter; files; a small kernel | [01 concept](spec/3-components/c1-kernel/01-concept.md) |
| One organisation; kinds of kernel (main, test, scenario, example) | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) |
| Birth, relocation, export, destruction, recovery | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| Personal data and redaction | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| The parts of an action and a fact; values; entities | [03 content](spec/3-components/c1-kernel/03-content.md) |
| Reading at two times; corrections and retractions | [03](spec/3-components/c1-kernel/03-content.md#reading-at-two-times) |
| The kernel's doors; the order guard; finding an action by its request key | [04 doors](spec/3-components/c1-kernel/04-doors.md) |
| Physical form and reliability: the layout per organisation, the journal, the value store, redaction, backup, upgrades, encryption, export, attachments, indexes, the needs of reading | [05 physical form](spec/3-components/c1-kernel/05-physical-form.md) |
| Replication and the standby machine | [05](spec/3-components/c1-kernel/05-physical-form.md#replication-and-the-standby-machine) |
| The joint session on storage and speed: its three questions answered, the open risks and their triggers, the numbers left to implementation | [06 closing](spec/3-components/c1-kernel/06-closing.md#closing) |
| The kernel's build sheet | [06](spec/3-components/c1-kernel/06-closing.md#build-sheet) |

**The graph (C2)** — [folder](spec/3-components/c2-model-store/README.md)

| Topic | Main place |
|---|---|
| The graph as a whole; its parts in reading order | [C2](spec/3-components/c2-model-store/README.md) |
| What the graph is; the boundary with the kernel; its disciplines | [01 concept](spec/3-components/c2-model-store/01-concept.md) |
| The layers; module text; module store; compiled model; compiler | [02 shape](spec/3-components/c2-model-store/02-shape.md) |
| The graph's doors — 48 numbered doors, door 1 the set resolver | [03 doors](spec/3-components/c2-model-store/03-doors.md) |
| Values, units, choice lists | [04](spec/3-components/c2-model-store/04-vocabulary.md#values) |
| Concepts and properties; kinds of action; relations and bridges | [04 vocabulary](spec/3-components/c2-model-store/04-vocabulary.md) |
| Calculation rules, constraints, extensions of the language, the meta view | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints) |
| The module header; examples as proof, contract, teaching material | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| Settings | [06](spec/3-components/c2-model-store/06-settings.md) |
| Reactions | [07](spec/3-components/c2-model-store/07-reactions.md) |
| Mappings (outside systems, Uniti to Uniti) | [08](spec/3-components/c2-model-store/08-mappings.md) |
| Read rules (who may know what) | [09](spec/3-components/c2-model-store/09-read-rules.md) |
| Agent workflows (an agent's fence and brief) | [10](spec/3-components/c2-model-store/10-agent-workflows.md) |
| Base modules, the application, the birth package | [11](spec/3-components/c2-model-store/11-base-modules.md) |
| The module text format: its principles; the system's forms — settings, the kind of action, the extensions of the rule language, the read rule, the reaction, the mappings, the agent workflow, the hold, the forms of presentation; the checks of the format; the fingerprint | [12 format](spec/3-components/c2-model-store/12-module-text-format.md) |
| The graph's closing; the load map; its build sheet | [13 closing](spec/3-components/c2-model-store/13-closing.md); [build sheet](spec/3-components/c2-model-store/13-closing.md#build-sheet) |
| Agents reading and building the graph; the learning loop | [C6](spec/3-components/c6-doors-in.md#mcp-tools), from MCP tools to the learning loop |

**The evaluator (C3)** — [file](spec/3-components/c3-evaluator.md)

| Topic | Main place |
|---|---|
| What the evaluator is; what counts as a formula; its disciplines; free questions; its role per capability level; its boundaries | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| One form of question; lists and reports as tables; comparison at several points; the module set for a past question | [C3](spec/3-components/c3-evaluator.md#the-questions-that-can-be-asked) |
| The parts of an answer; four outcomes, with "not answered"; limits on cost, frozen rules never cut; how fresh an answer is | [C3](spec/3-components/c3-evaluator.md#honest-answers) |
| Traces, rebuilt not stored; depth in levels; five kinds of explanation; from a trace to words | [C3](spec/3-components/c3-evaluator.md#traces-and-explanations) |
| Yes/no questions; "plus this action being checked"; "when may this change"; late knowledge | [C3](spec/3-components/c3-evaluator.md#yesno-questions) |
| Anticipating: a future *T*, what-if, a preview with a chosen module set, the impact in numbers; running examples | [C3](spec/3-components/c3-evaluator.md#anticipating-and-testing) |
| What is kept ready: values and timelines, projections, facts rearranged, ready lists | [C3](spec/3-components/c3-evaluator.md#what-is-kept-ready) |
| The evaluator's doors: two groups of callers, reading rights in two layers, the doors and their load | [C3](spec/3-components/c3-evaluator.md#the-evaluators-doors) |
| Knowing what changed: two axes of change; following the order of actions; "still valid?"; conditions of reactions as timelines | [C3](spec/3-components/c3-evaluator.md#knowing-what-changed) |
| Its closing; its build sheet | [C3](spec/3-components/c3-evaluator.md#closing); [build sheet](spec/3-components/c3-evaluator.md#build-sheet) |

**The write gate (C4)** — [file](spec/3-components/c4-write-gate.md)

| Topic | Main place |
|---|---|
| What the write gate is and is not; its disciplines; where an attempt starts | [C4](spec/3-components/c4-write-gate.md#concept-and-boundaries) |
| The stages of checking one action; what stops and what is gathered; several actions in one request | [C4](spec/3-components/c4-write-gate.md#checking-one-action) |
| Four kinds of actor; agents acting for a person; the proof of approval; one fixed list of limits | [C4](spec/3-components/c4-write-gate.md#who-acts-and-approval) |
| What the gate checks of agents: tasks, limits as fences, the limit per period, approved proposals | [C4](spec/3-components/c4-write-gate.md#agents-and-workflows-at-the-gate) |
| The closed list of special actions; retracting a type; "find or create"; merging duplicate entities | [C4](spec/3-components/c4-write-gate.md#special-actions) |
| Order and parallel checking; read sets; hot items; request keys | [C4](spec/3-components/c4-write-gate.md#order-and-actions-at-the-same-time) |
| Rejection records; answers and warnings; "check only"; the gate's doors | [C4](spec/3-components/c4-write-gate.md#rejections-answers-and-doors) |
| Its closing; its build sheet | [C4](spec/3-components/c4-write-gate.md#closing); [build sheet](spec/3-components/c4-write-gate.md#build-sheet) |

**Reactions and clock (C5)** — [file](spec/3-components/c5-reactions-and-clock.md)

| Topic | Main place |
|---|---|
| What C5 is and is not: not a judge; never runs a formula; how far it has run; one per kernel | [C5](spec/3-components/c5-reactions-and-clock.md#concept-and-boundaries) |
| The clock and "now": one clock per kernel; the instant and the tick; a scenario's clock | [C5](spec/3-components/c5-reactions-and-clock.md#the-clock-and-now) |
| Deciding what fires: armed again only when no; by cause; at installing; once per; late | [C5](spec/3-components/c5-reactions-and-clock.md#deciding-what-fires) |
| A reaction's own action: the responsible person; "told"; the reason and the request key | [C5](spec/3-components/c5-reactions-and-clock.md#a-reactions-own-action) |
| Gathering and waking agents | [C5](spec/3-components/c5-reactions-and-clock.md#gathering-and-waking-agents) |
| Reactions across time: pausing and resuming; a window at a cut; the firing log from the facts | [C5](spec/3-components/c5-reactions-and-clock.md#reactions-across-time) |
| Its closing; its build sheet and its doors; the form of a reaction | [C5](spec/3-components/c5-reactions-and-clock.md#closing); [build sheet](spec/3-components/c5-reactions-and-clock.md#build-sheet); [its doors](spec/3-components/c5-reactions-and-clock.md#its-doors); [format](spec/3-components/c2-model-store/12-module-text-format.md#the-reaction) |

**Doors in (C6)** — [file](spec/3-components/c6-doors-in.md)

| Topic | Main place |
|---|---|
| What the doors in are and are not; the one edge of the network; generated or fixed doors; the closed list of refusals at the door | [C6](spec/3-components/c6-doors-in.md#concept-and-boundaries) |
| One list of doors, two protocols; doors named by address; stability across versions; the named reading; the MCP library | [C6](spec/3-components/c6-doors-in.md#the-shape-of-the-doors) |
| Writing in: the body of an action; several actions and request keys; the general door; files waiting; writing in a scenario | [C6](spec/3-components/c6-doors-in.md#writing-in) |
| Messages from outside: answers to our calls, senders, the match, formats, the raw message | [C6](spec/3-components/c6-doors-in.md#messages-from-outside) |
| Reading out: the doors for reading; one shape for every cell; search; explanation in words; my list, documents, pinning | [C6](spec/3-components/c6-doors-in.md#reading-out) |
| Limits of mechanism: what is counted and per whom; starting numbers; failed passkeys and signatures | [C6](spec/3-components/c6-doors-in.md#limits-of-mechanism) |
| MCP tools: an agent's list by caller; the list not the guard; the tool "my task"; MCP's authorisation | [C6](spec/3-components/c6-doors-in.md#mcp-tools) |
| Agents at work: limits by person or branch; acting only on what may be seen; stating uncertainty; the door "rejections" | [C6](spec/3-components/c6-doors-in.md#agents-at-work) |
| The form of the model for agents: a map and cards; errors back to the agent; the graph as a semantic layer | [C6](spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents) |
| Building through the Studio: the Studio's agent an ordinary workflow; no whole module text from an agent | [C6](spec/3-components/c6-doors-in.md#building-through-the-studio) |
| The learning loop of agents; the doors "corrections" and "repeated questions" | [C6](spec/3-components/c6-doors-in.md#the-learning-loop) |
| Its closing; its build sheet | [C6](spec/3-components/c6-doors-in.md#closing), [appendix](appendix/doors-in-blind-test.md); [build sheet](spec/3-components/c6-doors-in.md#build-sheet) |

**Identity (C7)** — [file](spec/3-components/c7-identity.md)

| Topic | Main place |
|---|---|
| What identity is and is not; its disciplines; the vault as credentials both ways | [C7](spec/3-components/c7-identity.md#concept-and-boundaries) |
| A person's own door: two levels; the confirmation page and the passkey; bound to what was shown | [C7](spec/3-components/c7-identity.md#a-persons-own-door) |
| Who comes: OAuth as MCP requires; the passkey the only login; logins per organisation; addresses and routing; kinds of client | [C7](spec/3-components/c7-identity.md#who-comes) |
| Agents and outside systems: a chat task as one allowing; a woken agent's token; signatures and keys of outside systems | [C7](spec/3-components/c7-identity.md#agents-and-outside-systems) |
| The life of an identity: invitations, several passkeys, recovery, leaving and the handover list, erasure, relocation, operator access | [C7](spec/3-components/c7-identity.md#the-life-of-an-identity) |
| The vault: entering and never showing secrets; backup and the installation's key; replacing a secret | [C7](spec/3-components/c7-identity.md#the-vault) |
| Its closing; its build sheet and its doors | [C7](spec/3-components/c7-identity.md#closing); [build sheet](spec/3-components/c7-identity.md#build-sheet); [its doors](spec/3-components/c7-identity.md#its-doors) |

**The module lifecycle (C10)** — [file](spec/3-components/c10-module-lifecycle.md)

| Topic | Main place |
|---|---|
| What the module lifecycle is and is not; its disciplines; packages from any source and the birth's installation judged here | [C10](spec/3-components/c10-module-lifecycle.md#concept-and-boundaries) |
| The draft workspace: several drafts and their base; who may start, read, change, freeze; the closed list of draft operations | [C10](spec/3-components/c10-module-lifecycle.md#the-draft-workspace) |
| Freezing: the stages of the freeze gate; only from a person's own door; the personal mark | [C10](spec/3-components/c10-module-lifecycle.md#freezing) |
| Quality: three layers; the health measures; who confirms an expected result | [C10](spec/3-components/c10-module-lifecycle.md#quality) |
| Installing: the three closed steps and one confirmation; what is seen before deciding; the advance approval per module version | [C10](spec/3-components/c10-module-lifecycle.md#installing) |
| Modules in and out: the module package and its door; a draft sent home, offers; publishing to Community OS | [C10](spec/3-components/c10-module-lifecycle.md#modules-in-and-out) |
| Its closing; its build sheet | [C10](spec/3-components/c10-module-lifecycle.md#closing); [build sheet](spec/3-components/c10-module-lifecycle.md#build-sheet) |

**Doors out (C11)** — [file](spec/3-components/c11-doors-out.md)

| Topic | Main place |
|---|---|
| What the doors out are and are not; the one edge outward; "once" stated honestly — "safe to send again", "outcome unknown"; the closed list of refusals | [C11](spec/3-components/c11-doors-out.md#concept-and-boundaries) |
| Channels and the shape of a call: HTTP, the ways to prove who calls, e-mail through SMTP; destinations refused | [C11](spec/3-components/c11-doors-out.md#channels-and-the-shape-of-a-call) |
| The outgoing mapping and its content: the recipient and its address, "not sent" and its reasons, pairs between Unitis | [C11](spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content) |
| Delivering once: keys per channel; three states of what comes back; giving up; the result as a fact; going on after a crash | [C11](spec/3-components/c11-doors-out.md#delivering-once) |
| Waking agents: a token per task, a key per workflow, and the risk of the second | [C11](spec/3-components/c11-doors-out.md#waking-agents) |
| Limits, and kinds of kernel: per organisation, per destination, the ceiling per mapping per day; the load map | [C11](spec/3-components/c11-doors-out.md#limits-and-kinds-of-kernel) |
| Its closing; its build sheet and its doors | [C11](spec/3-components/c11-doors-out.md#closing), [appendix](appendix/doors-out-blind-test.md); [build sheet](spec/3-components/c11-doors-out.md#build-sheet); [its doors](spec/3-components/c11-doors-out.md#its-doors) |

**The read gate (C12)** — [file](spec/3-components/c12-read-gate.md)

| Topic | Main place |
|---|---|
| What the read gate is and is not; the closed list of what passes it; its disciplines; the floor; the record of releases of personal values | [C12](spec/3-components/c12-read-gate.md#concept-and-boundaries) |
| Who reads: the reader per way out; an agent in a chat; a woken agent; applications serving many persons | [C12](spec/3-components/c12-read-gate.md#who-reads) |
| The form of a read rule; the mark "opened only when named"; the reason of a closed answer | [C12](spec/3-components/c12-read-gate.md#the-form-of-a-read-rule) |
| How it judges: two layers; rights judged now; rules of several concepts | [C12](spec/3-components/c12-read-gate.md#how-it-judges) |
| What is released, and how: lists and counts, the scope stated; how what is closed appears | [C12](spec/3-components/c12-read-gate.md#what-is-released-and-how) |
| Messages out and exports: the address of a message; the notice "not sent"; the record of releases | [C12](spec/3-components/c12-read-gate.md#messages-out-and-exports) |
| Speed: rules sorted by what they read; kept values; verdicts within one request | [C12](spec/3-components/c12-read-gate.md#speed) |
| Its closing; its build sheet and its doors | [C12](spec/3-components/c12-read-gate.md#closing); [build sheet](spec/3-components/c12-read-gate.md#build-sheet); [its doors](spec/3-components/c12-read-gate.md#its-doors) |

**Presentation (C13) and the web shell (C14)** — [folder](spec/3-components/c13-presentation/README.md)

| Topic | Main place |
|---|---|
| Presentation as a whole; its parts in reading order; its closing | [C13](spec/3-components/c13-presentation/README.md); [appendix](appendix/presentation-blind-test.md) |
| Concept and boundaries — no new crossing or judge, asking as the reader, the page description the one contract; two paths; the four roles of a document as mechanisms | [01 concept](spec/3-components/c13-presentation/01-concept.md) |
| Presentation's build sheet and its doors — compose a page, issue a document, produce it again, a view's examples rendered | [01](spec/3-components/c13-presentation/01-concept.md#build-sheet); [its doors](spec/3-components/c13-presentation/01-concept.md#its-doors) |
| The form of a view: the nine page patterns; pointing by address, a condition for showing; named parts and extending; the written form `view` and the example `shows` | [02 form of a view](spec/3-components/c13-presentation/02-form-of-a-view.md) |
| Text: formatted text; the clause; a rule and its clause; import and proof | [03 text](spec/3-components/c13-presentation/03-text.md) |
| The generated base: computed from the model, names from model addresses, personal properties never a column of a generated list | [04 generated base](spec/3-components/c13-presentation/04-generated-base.md) |
| Composition and life cycle: a view checked at installation; navigation; preferences pointing to nothing; removal; fetching a package | [05 composition and life cycle](spec/3-components/c13-presentation/05-composition-and-life-cycle.md) |
| Preferences and locked signals: the base module Presentation, the closed list of locked signals, the brand, preferences of accessibility | [06 preferences and signals](spec/3-components/c13-presentation/06-preferences-and-signals.md) |
| Documents issued: the action "issue" and its reader; evidence; erasing within a document issued; discussion as facts | [07 documents issued](spec/3-components/c13-presentation/07-documents-issued.md) |
| Meeting the gates: a refusal naming its part, the official shell a person's application, a door pushing "changed", one confirmation for a list | [08 meeting the gates](spec/3-components/c13-presentation/08-meeting-the-gates.md) |
| Channels: one page description for the shell and MCP Apps; the reader's language; notices | [09 channels](spec/3-components/c13-presentation/09-channels.md) |
| The design system: the closed vocabulary of v1, inputs per value type, kinds of chart, WCAG 2.2 AA, a phone's browser | [10 design system](spec/3-components/c13-presentation/10-design-system.md) |
| After v1: one meaning, several places of keeping; the space of work; the guards v1 keeps now | [11 after v1](spec/3-components/c13-presentation/11-after-v1.md) |
| The web shell: its role and boundary; its build sheet | [C14](spec/3-components/c14-web-shell.md); [build sheet](spec/3-components/c14-web-shell.md#build-sheet) |

**Cross-cutting (§4)** — [file](spec/4-cross-cutting.md)

| Topic | Main place |
|---|---|
| Security: the map of attackers — seven attackers, what guards each, what is still open | [§4](spec/4-cross-cutting.md#the-map-of-attackers) |
| The authenticity of module packages: signed by the home; the keys; a signature not yet checkable | [§4](spec/4-cross-cutting.md#the-authenticity-of-module-packages) |
| Backups at rest and raw access: encrypted per organisation, the installation's key in two places | [§4](spec/4-cross-cutting.md#backups-at-rest-and-raw-access) |
| Watching attacks: who is told of what; a summary recorded as a fact over a threshold | [§4](spec/4-cross-cutting.md#watching-attacks) |
| "Not there" and "closed": guessing by identifier; "find or create" by a value | [§4](spec/4-cross-cutting.md#not-there-and-closed) |
| Libraries: few with reasons, locked and copied, updated on purpose, no cryptography of our own, releases signed | [§4](spec/4-cross-cutting.md#code-of-others--libraries); [closing of part A](spec/4-cross-cutting.md#closing-of-part-a) |
| Refusals and errors: ten families; one catalogue of codes for the whole system | [§4](spec/4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes) |
| The shape of the catalogue: its columns; trying again | [§4](spec/4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again) |
| The language of messages: the reader's language; for agents the code; the system's own texts translated | [§4](spec/4-cross-cutting.md#the-language-of-messages) |
| The catalogue of codes, by family; the results of sending; the heaviest mark per answer, per cell, per action | [§4](spec/4-cross-cutting.md#the-catalogue-of-codes); [closing of part B](spec/4-cross-cutting.md#closing-of-part-b) |
| Personal data: the inventory | [§4](spec/4-cross-cutting.md#the-inventory) |
| The rights of the person the data is about: the reach of erasure; a hold for a duty of law; "give a person their data" | [§4](spec/4-cross-cutting.md#the-rights-of-the-person-the-data-is-about) |
| How long things are kept: two kinds of record; defaults; erasure by time | [§4](spec/4-cross-cutting.md#how-long-things-are-kept) |
| The address of origin: kept in the technical log for 30 days, the one exception | [§4](spec/4-cross-cutting.md#the-address-of-origin) |
| The form `hold`; a redacted value at every *R* | [§4](spec/4-cross-cutting.md#closing-of-part-c) |
| Versions: what has a version | [§4](spec/4-cross-cutting.md#what-has-a-version) |
| The versions of the module text format: a form's version 2; a form taken into the standard; numbering the checks | [§4](spec/4-cross-cutting.md#the-versions-of-the-module-text-format); [closing of part D](spec/4-cross-cutting.md#closing-of-part-d) |
| The versions of the system: the system's own promise; release numbers; the fixed doors and the catalogue only grow; exports versioned | [§4](spec/4-cross-cutting.md#the-versions-of-the-system) |
| Between Unitis: a package with a form version not read; the protocol of messages | [§4](spec/4-cross-cutting.md#between-unitis) |
| Observability: the signals that exist | [§4](spec/4-cross-cutting.md#what-signals-exist) |
| What the operator sees: the health of the installation; alarms; a chain that fails closed for writing; the technical log | [§4](spec/4-cross-cutting.md#what-the-operator-sees) |
| What the organisation sees: "my list"; business work lists in named readings | [§4](spec/4-cross-cutting.md#what-the-organisation-sees) |
| The boundary between operator and organisation; the operator's notice recorded as a fact | [§4](spec/4-cross-cutting.md#the-boundary-between-operator-and-organisation); [closing of part E](spec/4-cross-cutting.md#closing-of-part-e) |
| Performance targets: what exists; targets for the paths with none; what is measured | [§4](spec/4-cross-cutting.md#what-targets-exist); [the paths with none](spec/4-cross-cutting.md#targets-for-the-paths-with-none); [closing of part F](spec/4-cross-cutting.md#closing-of-part-f); the numbers in [§6](spec/6-implementation.md#targets-and-failure-criteria) |
| The closing of the cross-cutting section | [§4](spec/4-cross-cutting.md#closing-of-the-cross-cutting-section); [appendix](appendix/cross-cutting-blind-test.md) |

**Outside the specification** (background): candidate findings for the standard — [`standard-findings.md`](standard-findings.md); ownership and value — [`ecosystem.md`](ecosystem.md); topics that may widen the design — [`explore/`](explore/README.md); paper tests and analyses — [`appendix/`](appendix/).

## Related directories

- [`uniti-standard/`](../uniti-standard/README.md) — the standard this system is built on. Where it defines a result, the system follows it; where it is silent or has holes, the system decides and records a candidate finding ([`CLAUDE.md`](CLAUDE.md) §2).
- [`PoC/`](../PoC/README.md) — the closed prototypes: a source of lessons, not a code base.
- [`doc/`](../doc/) — vision documents (PDF).
