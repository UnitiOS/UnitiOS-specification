# §2 — Architecture

**Status: Done** (27 Oct 2026). Its remaining questions belong to components and move to their files ([Open](#open)).

## Specification

### Principles and invariants

*(D-18)* Every component keeps all of these. A design that breaks one of them is wrong.

**A. From the standard** — restated as duties of the system; not decided here.

| ID | Invariant | Source |
|---|---|---|
| I-A1 | **Keep, extend, propose** — for the whole system (D-74, which widened D-59). **Keep:** every result the standard defines stays identical. **Extend:** where the standard is silent, has a hole, or limits what the system needs, the system adds its own forms and operations — versioned, proved by examples, **tested to the same bar as the standard's forms** (D-132), within the system's principles (no code, as little reliance on outside systems as possible). **Propose:** what proves itself goes to the standard's v0.2. Outside the standard's scope, the choice is the system's ([CLAUDE.md](../CLAUDE.md) §2) | [decision 0001](../../uniti-standard/decisions/0001-standard-first.md), [0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md), [0059](../../uniti-standard/decisions/0059-compatibility-promise.md) |
| I-A2 | Facts are only added. A recorded fact is never changed or deleted | FACT-3 |
| I-A3 | A computed value is never recorded as a fact. It may be stored as a projection, which is disposable; when a projection differs from a recalculation from the facts, the recalculation wins | FACT-4, CALC-5, CALC-45..47 |
| I-A4 | The same facts, module set, parameters, *T*, and *R* always give the same result | CALC-14 |
| I-A5 | Rules never read the clock. *T* is always supplied from outside the rule | `form/06` §2.7 |
| I-A6 | One action records all its facts or none. Every action has an actor, a recorded time, and a source | FACT-18, FACT-19 |
| I-A7 | An action whose actor is not responsible alone (for example an AI or a machine acting for someone else) names an approver | FACT-20 |
| I-A8 | Every rejected action is recorded with its reason | CALC-42 |
| I-A9 | Every computed value can show its trace | CALC-44 |
| I-A10 | Example and scenario facts never mix with real facts | PROOF-8 |
| I-A11 | A frozen version never changes. Users are not affected until they choose to move to a new version | CHANGE-1, CHANGE-15 |

**B. From earlier decisions**

| ID | Invariant | Source |
|---|---|---|
| I-B1 | All content lives only in the graph and the kernel. There is no business logic in code. One deliberate exception: secrets for outside systems are kept in a vault, not in the graph or the kernel (D-27) | D-06, D-14 |
| I-B2 | Every fact is written through the write gate, whatever the door. Every change to the model goes through the module lifecycle. Installing a version is both (D-23) | D-06, D-23 |
| I-B3 | The API and MCP are generated from the graph | D-07 |
| I-B4 | **Meaning goes out only through the read gate**, to any reader — people, agents, outside systems, the recipients of messages, the organisation itself for an export. With I-B2: **three crossings of the system's boundary, each with one judge** — facts in (the write gate), the model in (the module lifecycle), meaning out (the read gate). **Doors carry; they never judge meaning.** See [Main paths](#main-paths) | D-107, D-110 |

**S. System choices**

| ID | Invariant | Source |
|---|---|---|
| I-S1 | The approver is always a person. For work done with no person present (for example at capability level 6), a person may give the approval in advance, within limits; the gate checks that this approval exists. This is stricter than the standard, which does not require the approver to be a person. How it is recorded and checked: [Approval](#approval) (D-21) | D-19 |
| I-S2 | Every component declares what it offers and what it uses. The form of the declaration: Q-19 | D-10 |
| I-S3 | The actor is always taken from the login, never from the content of a request. *Only exception:* an example kernel takes the actor, the approver, and the recorded time as an example states them, since it holds no testimony ([C1](3-components/c1-kernel/03-content.md#action-and-fact), D-88) | D-21, D-88 |
| I-S4 | **Mechanisms now; procedures as content later.** The system provides the mechanisms likely to be needed; procedures and policies (migration steps, recovery steps, retention, governance, the law) are content in modules, adjusted when the need is known | D-53 |

### Places of content and mechanisms

*(D-06)*

**The graph and the kernel are the only places for content:** data, logic, rules, constraints, reactions, permissions, approval rules, agent workflows (the Studio among them), and proposals.

- **Graph** — versioned modules.
- **Kernel** — facts with two times, only ever added.

**Low-level mechanisms run that content:**

| Mechanism | What it does |
|---|---|
| Write gate | Every write goes through it: constraints, permissions, approvers |
| Read path | Evaluates at (*T*, *R*), with traces; includes stored projections |
| Read gate | Enforces who may read what; the rules themselves are content in the graph |
| Versions | Draft → freezing with examples as proof → installation |
| Reaction trigger | Starts something when a condition becomes true, from data or from time |
| Identity | Authentication, kept outside the kernel; maps a session to the acting entity |
| Doors | API and MCP generated from the graph, in and out, including calls to outside systems |

This table is the first summary (D-06). The components that carry these mechanisms are listed in [Components](#components) (D-20), which adds one that this table does not name: the **model store** with its one compiler (C2, D-60). *The change tracker (C9), once a second, was withdrawn by D-109; its duty joined the evaluator.*

Plus one **build tool**, not part of the running system: a checker that compares component declarations with the code (see Component declarations).

### Kernels, modules, and projections

*(D-09)*

- **Every organisation has its own kernel.** Community OS / the MVP is itself an organisation, with its own kernel. An organisation is one account in Community OS, with one main kernel ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#what-one-organisation-is), D-38).
- **Example, scenario, and test data** live in kernels of their own kind, never in the main kernel (PROOF-8; [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40).
- **Derived tables, operational data, and clusters of data** are projections: derived from the kernel by the shape of the installed modules, bound to the module versions, and disposable and rebuildable. The facts are never touched (CALC-45..47). *Sharpened by D-118:* **facts rearranged** by the kernel — an index per entity, cards with two ranges — are derived too, but are not projections: they need no module and outlive module versions ([C3, what is kept ready](3-components/c3-evaluator.md#what-is-kept-ready), point 5).
- **Modules live in Community OS** / the collaboration platform. People install or download them from there into their own Uniti OS.
- **v1 defines the form of a module package and a door to install it.** A package may come from any source; Community OS will be one of them, and v1 does not depend on it *(D-13)*.

### Agents

*(D-08)*

- **One universal agent** with two abilities: **read** the graph and the kernel, and **write** to them — accurately and efficiently. What it reads and writes, and for what purpose, is governed by modules. Workflows, the Studio among them, are modules that the agent can create and revise.
- **For now the agent runs on an outside platform as an MCP client.** v1 has no internal agent runtime. A reaction that needs an agent wakes it through an outgoing call (doors).
- **Accepted limit:** v1 guarantees results and limits at its gates; it does not guarantee that an outside agent follows a workflow step by step. Work without a person present depends on the outside platform.

*(D-26)* **Roles around an agent's action:**

| Role | Agent used by a person (for example in a chat) | Agent woken by a reaction |
|---|---|---|
| Actor | The agent | The agent |
| On behalf of | That person | The organisation, through the workflow module |
| Approver | That person, at that moment, or by an advance approval for the task (D-94) | An advance approval (the installer, or a specific approval with limits) |
| Responsible person | That person | One person named when the workflow module is installed (by default the installer); receives a summary of what the agent did |

- **An agent is an entity of its own, not a person**, like a service account.
- **An agent acts only through kinds of action** (D-71) at the outside doors: one MCP tool per kind, and its fences stated by kind. The general door "add facts" stays for imports, migration, and authorised people.
- **With no person present, an agent may do only what its workflow module states explicitly:** what it may read, what it may write, and its limits on value, number of actions, and time — the cost of the AI is the outside platform's (D-83). **The form of a workflow is decided in [C2](3-components/c2-model-store/10-agent-workflows.md#agent-workflows)** (D-83): authority = the rights of the party represented ∩ the workflow; limits as settings; a summary computed from the actions recorded; every chat session within a workflow opens a task.
- **Every wake-up by a reaction is one task with a one-time permission** that is limited to that task and expires. Every action of the agent in that task names the task as its source. *Sharpened by D-110:* **the call carries only the task and the permission, no business data**; the agent reads what it needs through the read gate, like any reader ([main path 4](#main-paths)). *Assumption:* the outside agent platform can carry such a permission into the agent's session; if not, the fallback is a wider permission per workflow module, with more risk.
- **An approval is never recorded through an agent's door**, not even when the agent uses the person's token. Identity tells the client apart from the person (D-12); approvals are accepted only from doors a person uses directly, for example a tap in an app or an approval link.

### Identity across organisations

*(D-17)*

- **Every organisation keeps its own record of a person.** A person recorded in two organisations has two entities with two identifiers, as the standard states today (`form/01` §8, question 2). This causes no conflict: each organisation is responsible only for its own records, as in ordinary systems.
- **Within one organisation**, one person is one entity, whatever their roles; roles are references from other entities, each with its own start and end time (`form/04` §2.5, CONCEPT-13).
- **Linking the same person across organisations** (a "same as" fact, and who may state it) is **left out of v1 as a choice of scope**, not because the standard lacks it (D-75, under D-74): ordinary systems do not link them either. The standard plans it for v0.2 ([ROADMAP](../../uniti-standard/ROADMAP.md) §2), and the system may extend here later. A digital identity shared across organisations is far off and not part of v1.

### Reactions

*(D-16)* Reactions are designed and proven in v1 first; their details are worked out in the reaction component. Only after they are proven is their form proposed to the standard, for v0.2.

### Component declarations

*(D-10)*

- Every component of v1 and its code is declared, so that a graph of the system can be derived from the declarations.
- **Every component also declares the content addresses it relies on** (D-84), so that the code's dependence on content is visible, as small as possible, and checked when a base module is frozen ([C2](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)).
- The interface that shows and works with that graph (combining code hosting, boards, discussion) belongs to Community OS.

### Components

*(D-20)* The full map. Checked in a [paper test](../appendix/component-map-paper-test.md) of eight cases: no component is missing, none is unused. The lean map (C9 inside C3, C12 inside the read path) was rejected: the change tracker has six users, and the read gate's rules have no form in the standard yet. *Changed by D-109:* C9 withdrawn and its duty joined C3 — it owned nothing of its own, and a count of users is not a duty ([C3](3-components/c3-evaluator.md#knowing-what-changed)).

| ID | Component | Responsibility | Also owns |
|---|---|---|---|
| C1 | Kernel | The record of an organisation's testimony: facts and actions with two times, only ever added (D-32) | Its rejection records, kept apart from the facts; the attachment store (D-34); the kinds of kernel and their life cycle (D-40, D-41) |
| C2 | Model store | Holds the graph — the model of how the organisation works (D-50): the store of frozen module versions, the one compiler, the compiled models in memory, and the doors (D-60) | Compiles any module set, a draft included, but never stores a draft (D-60) |
| C3 | Evaluator | Computes values and constraints at (*T*, *R*), with traces; **the one place where formulas run**, for reading, judging, reacting, and anticipating (D-100); **knows when results change**, as time passes and as knowledge grows — following the order of actions, keeping the conditions of reactions as timelines (D-109) | Projections: builds, stores, refreshes, and drops them, including a bulk mode |
| C4 | Write gate | The one path for facts: checks every action in order and records it, or its rejection | The proof of approval (D-21); repeated request keys (D-28); checking that an action's attachments exist (D-34); filling in identifiers, order number, recorded time, and version used, and every rule of fact form (D-43, D-44); checks references from other entities when a type is corrected (D-56) |
| C5 | Reactions and clock | Holds the clock and decides what fires, from the changes of conditions that C3 reports (*changed by D-109*; before, it detected when a condition becomes true) | Remembers how far it has run; a simulated clock per scenario |
| C6 | Doors in (API and MCP) | Generated from the graph: input, import, reads; **the one way in for every message from outside**, answers to our own calls included (D-110) | Serving the model to agents; the whole schema of the API and MCP per module set, while which part each reader sees is C12's (D-110); no display or visualisation (D-07) |
| C7 | Identity | Authentication; maps a session to the client and the person (D-12) | The list of organisations and routing to the right kernel; the vault for secrets (D-27); secrets kept per kind of kernel (D-57); the vault and the login map move with a relocation and go with a destruction (D-58) |
| ~~C8~~ | ~~Agent runtime~~ | Withdrawn by D-08. The ID is not reused | |
| ~~C9~~ | ~~Change tracker~~ | Withdrawn by D-109: it owned nothing of its own; its duty joined C3. The ID is not reused | |
| C10 | Module lifecycle | Draft → freezing → installation (D-23); owns the draft workspace and the freeze gate, the one judge (D-60) | The install plan for chained versions; the behaviour-change report and the list of outgoing effects shown before installing; writing the kernel's register of the number of values (D-46) |
| C11 | Doors out | Delivers outgoing effects: calls to outside systems, waking an agent, e-mail — **only delivers** content released by C12 (*narrowed by D-110*; before, it ran the mappings and asked C3 for their content) | Fills the fields of the mapping (D-27); retries; never sends twice; refuses every effect from a scenario; uses only secrets registered for its kernel's kind (D-57) |
| C12 | Read gate | Enforces who may read what, at every door — **decides every release of meaning out, to any reader** (*widened by D-110*) | Filters traces; the narrowest rights for agents (D-25); alone calls the evaluator for meaning out (D-107); the content of outgoing messages, with the recipient as reader; which part of the schema each reader sees; files and rejection records; an export, with the organisation as reader (D-110) |

**Boundary review** (6 – 7 Nov 2026, agreed by Fareza after D-109; closed). Every component was checked with three tests: (1) does it own something no other component owns — data, knowledge, or a decision; (2) can its role be said in one sentence without "and"; (3) if it were removed, would another component be forced outside its role. **All ten pass; none is added or removed.**

| Group | Component | Its role in one sentence |
|---|---|---|
| Two places of content | C1 Kernel | Records what happened |
| | C2 Model store | Holds what it means |
| Three judges | C4 Write gate | The one way in for facts |
| | C10 Module lifecycle | The one way in for changes to the model |
| | C12 Read gate | The one way out for meaning |
| One thinker | C3 Evaluator | The one place where meaning is computed from facts |
| Time and action | C5 Reactions and clock | Decides what happens, and when |
| | C11 Doors out | Delivers decisions outside, exactly once |
| The edge | C6 Doors in | Opens the system to outside parties |
| | C7 Identity | Recognises who comes |

- **Four findings:** outgoing messages went past the read gate, and "does it still hold" sat in C5 — both decided by D-110, with the paths restated as crossings and triggers; **who owns "now"**, and **the vault in C7** — left to those components ([C5 notes](#c5-reaction-engine-and-scheduler), [C7 notes](#c7-identity)), at Fareza's request.
- **Checked and kept:** C6 and C11 as two components — a request waited for, and sending exactly once with retries, fail in different ways; the set resolver in C10, which installs versions; the evaluator, now the largest, one role with three parts inside (D-109). The boundary between C10 and C2, first seen as thin, is clear since D-110: C2 stores and compiles; C10 judges the model coming in.
- **One module traced end to end** (a billing module: drafting, freezing, installing, the doors formed, daily use, late knowledge, an agent woken): every step has one owner, and the graph runs deterministically. Its gaps lie in components not designed yet and are noted with them ([C5](#c5-reaction-engine-and-scheduler), [C10](#c10-module-lifecycle)); the stability of the API across versions is Q-06, and making sure a message comes from its sender is noted in [C7](#c7-identity).

### Approval

*(D-21)*

- **Who may approve what is content**, written as constraints in modules (`form/06` §2.12).
- **Whether the person really approved is a system mechanism in the write gate.** A named approver is accepted only if an approval **recorded by that person, from their own login**, covers the action.
- Three forms, one mechanism:

| Form | How |
|---|---|
| At once | The approver confirms from their own login: **a proposal approved at once**, the same path as "later" (D-94) |
| Later | The actor records a **proposal** (a fact). The approver approves it. The action is then recorded **exactly as proposed**; it cannot be changed after approval |
| In advance | The approver records an approval with limits, for example an amount, a list of suppliers, an end date. The gate checks that it exists, was recorded by that person, and that the action stays within its limits — kinds of limit from **one fixed list, shared with workflows** (changed by D-94: a rule cannot read which approval an action uses) |

- **An advance approval covers the change of a setting only if it names that setting explicitly** — closed unless opened (D-79, [C2](3-components/c2-model-store/06-settings.md#the-marker-for-settings)).
- Approvals and proposals live in **one shared base module** that every organisation uses; the gate depends on its form. It is one of the base modules installed by the birth action ([C1](3-components/c1-kernel/03-content.md#relation-to-the-model), D-46).
- Candidate for the standard: approval as a recorded act, not only a name (CF-07).

### Outgoing effects and outside systems

*(D-22)* **Every outgoing effect is recorded as facts:**

- Two facts per effect: (1) the decision to send, recorded together with the reaction that fired; (2) the final result — sent, failed after giving up, or the answer from outside. Retries are not facts; they stay in a technical log.
- Only effects that really leave the system. A notice inside an application is a computed value, not an effect.
- **The identity of the decision fact is the unique key for sending**, so an effect is never sent twice.
- **The message body is not stored.** It can be produced again from the facts, the module version, and the times. Therefore templates must be content in modules.
- Answers from outside become ordinary facts.

*(D-27)* **Channels and mappings:**

| | What | Where |
|---|---|---|
| Channel | How to talk: HTTP in both directions, e-mail | Mechanism (C6, C11) |
| Mapping | Which data goes to which field, and back | Content in a module |

- **Outgoing:** a message is a computed value, written with ordinary computed properties. No new transformation language. *Sharpened by D-110:* its content is released by C12 with the recipient as reader; C11 only delivers ([main path 6](#main-paths)).
- **Incoming:** a mapping names which field of an incoming message becomes which property of an action. Every incoming message, an answer to our own call included, comes in through C6 (D-110). The action goes through the write gate as usual; if it cannot be mapped or breaks a rule, it is rejected and the reason goes back to the sender. The source of the action names the outside system and its message number.
- The only new form is the mapping itself: field ↔ property. **Its form is decided in [C2](3-components/c2-model-store/08-mappings.md#mappings)** (D-81): outgoing and incoming mappings, six fixed changes on the way in ("find or create" added by D-89), repeating parts in kinds of action, the outside system as actor with the installer's advance approval.
- **Secrets** (passwords, API keys for outside systems) are kept in a vault held by C7, used by C11. Content names a secret, never holds it.
- **v1 core:** HTTP both ways and e-mail; the mapping form; the vault. First uses: waking an agent, and Uniti to Uniti.
- **Showcase modules after the core is stable,** for a global audience of enterprises and developers: payments (Stripe), spreadsheets (Google Sheets), chat notices (Slack). Built as modules on the general channels, ideally by a non-programmer with an agent in Community OS. If one needs code beyond the channels, the channels or the mapping form are not enough. Availability of test modes is checked when they are chosen.
- Routine messages are sent by the system. Messages that need judgement may be drafted by an agent as a proposal, and after approval are still sent through C11.

### Module lifecycle

*(D-23)*

| Stage | Owner | Rule |
|---|---|---|
| **Draft** | C10 (C2 compiles it, D-60) | Freely editable; not a fact; not referred to by other content (CHANGE-4) |
| **Freezing** | C10 | Needs proof (examples pass) and a person; the result never changes (CHANGE-1) and records who froze it (CHANGE-3). A matter for the module's author |
| **Installation** | C10, C4 | An event of the organisation that uses the module, recorded as a **fact in its kernel**, in the same order as all other actions; the actor is the person who installs |

Installation in three phases:

| Phase | What happens | Holds up other actions? |
|---|---|---|
| Preparation | New projections and kept values, the compiled model with its dependency index, and API built beside the old ones (*made precise by D-109*) | No |
| Cut | One fact "version 4 installed" enters the order. Actions before it use the old version, after it the new | A moment |
| Clean-up | Old projections dropped; reactions take a baseline | No |

- **The person who installs a version gives the advance approval for every effect of the reactions in that version**, while it is installed. Before installing, the system **must** show the behaviour-change report and the list of all outgoing effects the version can send, with reactions that record facts automatically and incoming mappings shown apart (D-80, D-81) (the standard only says SHOULD, PROOF-23).
- **Freezing refuses a module whose properties do not each state whether their value is personal data** (CONCEPT-20), so that personal values can be protected later ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), D-42).
- **Chained installs:** C10 computes the install plan — every version that must change with it. If a module of another author has no matching version yet, the install is refused, naming that module (`form/07` §2.5, CHANGE-16).
- Recording installations as facts with two times answers which rules applied at a past time, as known then: an open question of the standard (`form/06` §8, question 8). The PoC did the same (`PoC/README.md` §1.4). Candidate: CF-08.

*(D-24)* **Mechanism now, governance later.**

- Decided now: the three stages; drafts are not facts; frozen versions never change; installation is a fact; freezing and installing by a person, with proof of approval; one version per module per organisation (CHANGE-16); **the lifecycle works the same wherever it runs** — in Community OS or in an organisation's own environment.
- Postponed until the system runs: where a module or an application should be made; who may publish to the community and how it is reviewed; who keeps the shared vocabulary; mentors' holds, stakes, and revenue sharing; privacy of an organisation's applications. These rules can later be written as modules, for example in Community OS's own kernel.
- Conditions that keep the postponement safe: (1) no single place of authoring is assumed; (2) owner names are kept in a local list in v1 — *risk:* two organisations may use the same owner name and clash only when they share modules (ADDRESS-5 leaves registration to v0.2) — closed by D-39: owner names are accounts registered in Community OS; (3) a complete record from day one of who drafted, froze, installed, and derived what.
*(D-39)* **Community OS and organisations around modules.**

| What | Happens in | Recorded in |
|---|---|---|
| Owning a module | Community OS. The owner is **who made it and uploaded it** — mostly community members and contributors | Community OS's kernel |
| Downloading or updating a module | Community OS, with the **organisation account** | Community OS's kernel; actor: the organisation account |
| **Installing** a version | Inside the organisation | The organisation's kernel; actor: the person (D-23) |
| What Community OS knows about an organisation | Only what the account does in Community OS | Community OS's kernel |

- **Downloading is not installing.** Community OS does not learn whether or when a module is installed.
- **Owner names are accounts registered in Community OS:** members for the modules they make, an organisation account for its private modules. So owner names are unique across the ecosystem (ADDRESS-5).
- **Organisations are mainly users of finished modules.** Adjusting a module, from most to least recommended:

| Level | Example | Own module needed? |
|---|---|---|
| **Settings as facts** | "Approval limit 100 million", "main warehouse Surabaya" | No: the module offers properties for its settings; the organisation records their values as facts, with history and two times |
| An added choice | "VIP" in an open choice list | Yes, a small one |
| An added rule | A constraint of the organisation | Yes, a small one |
| A whole module of its own | A process that does not exist | Yes — not recommended: isolated, may not fit community modules, and must be frozen again whenever the modules it uses move on |

- **A guideline for contributors:** a community module should be adjustable through settings as facts, so that organisations rarely need private modules.
- **The application** — which modules and which versions are used together — is the one private module every organisation normally has. It only assembles and adds no meaning — stated precisely by D-87: it holds only what changes no computed result (its modules and versions, examples as acceptance tests, read rules), so it carries no risk of not fitting; the birth package is the first application, and every application installed holds every module of the configuration layer. It is owned by the organisation account and may be assembled in Community OS or in the organisation's environment.
- For a need that is not met, the recommended path is to ask for or fund a community module, or to contribute a private one; the detail is governance (D-24).

- **Changing someone else's module** is not possible: only the owner creates addresses under its name (ADDRESS-6). An organisation either **extends** it in its own module (constraints, open choices, contributions, bridges) and keeps receiving new versions, or **copies** it under its own name and no longer receives them.

*(D-66)* **The Studio as a meta module.** The rules and procedures for making, fixing, and evaluating modules are **content in a module** — a base module of the birth package's capability layer (D-54) — used mainly by agents through MCP and the API, and by people through displays built on the API. **The lifecycle does not change:** the Studio only uses it. Fewer components follow, since more of the system's own logic lives in the graph (I-B1, I-S4).

- **A floor that never depends on content.** The mechanism of the lifecycle — the closed steps and the one judge — is code and always works without the Studio module, so a broken Studio version can always be replaced through the floor (as "always at least one administrator" guards against lock-out, D-54).
- **Rules that refuse freezing** live in the configuration layer (mandatory quality rules), so that removing the Studio never removes them; the Studio keeps advice, its workflow, and health measures (D-86).
- **One judge still.** Checks the Studio adds are run by the same judge, never by a second checker (D-52). How such checks are written: the meta view (D-73, which answered Q-29).
- **Kept tightly:** controlled mainly by Fareza; standard in character, needing few changes. If it cannot be made to fit the rules of other modules, it may be treated differently — *proposed by Claude:* every such difference is named openly as an exception.
- **Read rules** likewise live in modules; the read and write gates enforce them (D-25).

### Read permissions

*(D-25)*

- **Everything readable has its own read rule.** A computed value has a rule apart from its inputs, so a summary can be open while its details are closed.
- **Traces are shown only as far as the reader may read.** A hidden part is marked "exists, but closed to you", never silently dropped.
- History, rejection records, and scenarios follow the rules of the facts inside them. **A scenario inherits its creator's read permissions.**
- The system enforces the rules exactly; it does **not** promise to prevent every inference. Module authors design what is readable by whom.
- **A read rule is a new form of content:** a yes/no rule in the standard's rule language that can refer to the reader. Proven in v1 first, then proposed to the standard, like reactions (CF-06). **Its form is decided in [C2](3-components/c2-model-store/09-read-rules.md#read-rules)** (D-82): the reader and the time of the question; one rule per concept, personal properties named; three layers, only the organisation may close; rights judged when reading.
- **Closed unless opened.** Every module brings its own default read rules, so that installing it gives a sensible division of access. Properties marked as personal data (CONCEPT-20) stay closed unless opened explicitly.
- **An agent reads with the narrowest rights** of the party it acts for and the limits of its workflow module.
- **Every reader, every way out** (*widened by D-110*): the read gate judges meaning going out to people, agents, outside systems, the recipients of messages, and the organisation itself for an export (I-B4, [main paths](#main-paths)).
- C12 never reuses a result filtered for one reader for another reader.
- **The model itself** is read under the same rules, through the meta view (D-82): by default community modules are open to everyone, private modules open to the organisation's members and closed to outside parties; the organisation may close parts, such as a price formula.
- *Assumption:* row-level rules over large reports may be slow; measured at implementation.

### Smaller boundary decisions

*(D-28)*

- **Repeated requests in:** every write request carries a unique key from the sender (*sharpened by D-97:* one key per action, unique per actor, the same key with other content an error at the door; [C4](3-components/c4-write-gate.md#order-and-actions-at-the-same-time)). When the same key comes again, the write gate returns the first result instead of an error, so retrying is always safe. The key is kept with the action. Between organisations the key is the identity of the decision fact (D-22).
- **Rejection records** are kept by every kernel apart from its facts (D-40), only ever added to, never read with the facts (CALC-43). Their personal data can be redacted in v1 (D-55, which answered Q-24); how long they are kept comes later as modules and procedures (see `form/06` §8, question 9).
- **Projections** are owned by C3, which also knows what to refresh (*changed by D-109*; before, C9). Each projection names its *R* (CALC-45, CALC-47) and can be dropped at any time. Read permissions are applied when reading. *Since D-118:* C3 chooses between a projection and the facts; the reader never does, and nothing reads the kernel directly.
- **Chained installs** are planned by C10 (D-23).
- **Simulated clock:** C5 keeps a clock of its own for every scenario. The real clock applies only to real facts.

### Migration

*(D-29)*

- **The steps of a migration are an assumption, not a decision** (D-53): rehearse in a test kernel; migrate before real use; if real use must go on, import in time-ordered batches while real writing pauses for each batch ([paper test](../appendix/kernel-graph-paper-test.md) case 9). *Hypothesis of the joint session (D-117), to be measured:* **imports and real writing run together** — for a large insurer a pause would stop claims for a weekend at every wave; collisions are handled by "still valid?" and checking again; kept values not read by rules, and the cards, are built at the end ([C1, result of S2](3-components/c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure), path 5). *D-155:* not measured in the session; tested in implementation ([§6](6-implementation.md#testing), stage 3).
- **Migration is a procedure, not a component.** It uses what exists: incoming mappings (D-27), request keys (D-28), bulk mode for projections (D-20), installing a loose version of the rules before a strict one (`form/06` §2.12 step 4), and installing modules with reactions after the import. The procedure can be written as a workflow module run by an agent with a person's approval.
- **Imports are ordered by valid time.** An action into the past re-checks all later times (`form/06` §2.12 step 2).
- **A limit explained openly to users:** what was known before the migration cannot be read at its original times; everything is recorded on the import date. The old system's recorded time may be kept as an ordinary property.
- **Speed is a measurable target**, not a guess: Q-25. The standard asks for the result of checking actions one at a time, in order; an implementation may check unrelated actions in parallel if the result is exactly the same (`form/06` §2.12; CALC-19).

### Main paths

*(D-30; restated by D-110)* **Every activity of the system is one trigger followed by one or more crossings of its boundary.** The paths are derived from them; a module only fills them with content. *Before D-110,* five paths were described one by one and patched by later decisions; nothing forbade a side way, such as C11 calling the evaluator and judging read rules on its own.

**The boundary.** Inside: the kernel, the graph, and the mechanisms. Outside: people, agents, outside systems, operators.

**Three crossings, each with one judge** — a closed list:

| Crossing | Judge | Covers |
|---|---|---|
| **Facts in** | Write gate (C4) | Actions of people, agents, and outside systems; imports; a reaction's own actions; the cut of an installation (I-B2) |
| **The model in** | Module lifecycle (C10) | Drafts, freezing, installing (I-B2) |
| **Meaning out** | Read gate (C12) | Values and traces; reasons of rejection and error messages; the model read through the meta view; the schema of the doors per reader; files; rejection records; the content of outgoing messages; an export (I-B4) |

**Three triggers** — a closed list:

| Trigger | Examples |
|---|---|
| **A request from outside** | A person, an agent, an outside system, an import; a person's own step in the module lifecycle |
| **Knowledge grows** | An action recorded changes the condition of a reaction (D-109) |
| **Time passes** | A tick of C5's clock reaches a point of a timeline (D-108) |

**Seven rules:**

| # | Rule |
|---|---|
| 1 | **Nothing crosses without its judge** |
| 2 | **Every activity is one trigger plus one or more crossings.** A path is only a derivation of them |
| 3 | **Doors carry; they never judge meaning.** C6 and C11 carry and change shape — protocols, mappings, delivery exactly once. A door may refuse for a **mechanism** — no login, a rate limit, a size, an effect from a scenario — **never for meaning** |
| 4 | **The system's own initiative is recorded first.** Whatever leaves on the system's initiative is preceded by a fact of decision through the write gate (D-22). An answer to a request is not recorded |
| 5 | **Modules only fill.** The forms of content state *what*; triggers and crossings state *how*. A new path comes only with a new form of the system, and is named openly as widening |
| 6 | **Only the judge makes a crossing.** Stated in the components' manifests and checked by the checker in CI ([Component declarations](#component-declarations)), as "only C12 calls the evaluator for outside askers" already is (D-107) |
| 7 | **Only the boundary.** Cooperation inside goes on through declared doors between components — C4 asking C3, C5 asking C3 for the changes of conditions — not through paths |

- **A judge decides a release; it need not carry every byte.** A whole item — a file, an export — passes whole once C12 has decided. Meaning that may be partly closed — answers, traces, rejection records, the content of a message — is filtered by C12.
- **Determinism.** The same kernel log and the same module versions give the same state, the same decisions of reactions, and the same content of messages. What is not fixed enters only as a recorded input:

| Source | Fixed by |
|---|---|
| The order of arrival | The order given by the write gate, guaranteed by the kernel (D-48) |
| The recorded time | Given by the write gate; never goes back (path 1) |
| "Now" for reactions | The tick of C5's clock (D-108); every firing recorded as an action (path 3) |
| The outside world | Its answers recorded as facts (D-22) |
| Agents | Their actions recorded with an actor and an approver (FACT-19, FACT-20) |
| The compiler | Meaning never changes silently (D-64) |
| The evaluator | No "now", no randomness, no AI (D-100, discipline 4) |

- **The only output that is not fixed** is "not answered, too costly" for a question from outside, since it depends on the speed of the machine. It is never a value, and frozen rules are never cut (D-102).
- **Outside the principle, named openly:**

| What | Why |
|---|---|
| A file uploaded before its action | A waiting room, not yet testimony; an orphan file is removed ([C1](3-components/c1-kernel/01-concept.md), D-34); limits of size and rate at the door |
| Technical logs for operators | Not meaning; they hold no personal values |
| Relocation and backups | Move records that exist; no new content |
| Publishing a module to Community OS | The model going out; placed when the module lifecycle (C10) is discussed |

**The paths, derived:**

| # | Path | Trigger → crossings |
|---|---|---|
| 1 | Write | A request from outside → facts in |
| 2 | Read | A request from outside → meaning out |
| 3 | Reaction | Knowledge grows or time passes → facts in (the decision, or facts recorded automatically) |
| 4 | An agent's request | **Not a path of its own:** paths 1 and 2 with the agent's identity; waking an agent is path 6 |
| 5 | Installing a version | A request from outside → the model in → facts in (the cut) |
| 6 | **Effect out** (*added by D-110*) | Goes on from path 3, or from the approval of a proposal (a request from outside): a fact of decision → meaning out to its recipient, released by C12 → C11 delivers → an answer comes back through C6 as facts in |

Every step names its component. *(D-157)* The paths are tested on paper across the components designed, with what those not designed must deliver: [the paper test across the main paths](../appendix/main-paths-paper-test.md).

**1. Write**

| # | Component | What happens |
|---|---|---|
| 1 | C6 | A request comes in with a unique key |
| 2 | C7 | The actor is taken from the login; the client and the person are recognised |
| 3 | C4 | A key seen before returns the first result |
| 4 | C4 | Takes the frame; checks the form of the facts, the fences, and the structure against the model (D-93) |
| 5 | C3 | Decides which constraints, entities, and times the action touches (*changed by D-109*; before, C9) |
| 6 | C3 | Evaluates every constraint before and after the action |
| 7 | C4 | Checks the proof of approval (D-21) |
| 8 | C4, C1 | The action takes its place in the order and **its recorded time**; checked again if an action before it touched what it read (D-97), asked of C3 (D-109); C1 stores all facts at once, or the rejection record |
| 9 | C3 | Follows the kernel's stream: updates kept values and the timelines of the conditions of reactions (*changed by D-109*; before, C9) |
| 10 | C6 | Answers: accepted, or rejected with its reasons, filtered by C12 (D-98) |

- **The write gate gives the recorded time** when the action takes its place in the order, and the recorded time never goes back compared with the action before it. Actions are checked in the order they are recorded (`form/06` §2.12).

**2. Read**

| # | Component | What happens |
|---|---|---|
| 1 | C6 | A request comes in; without times, *T* is now and *R* is the latest knowledge |
| 2 | C7 | The reader is recognised |
| 3 | C12 | May this be asked at all? |
| 4 | C3 | Uses a projection if it fits, or computes directly; builds the trace only on request, by computing again (D-103) |
| 5 | C12 | Filters the result and the trace, marking closed parts "closed to you" |
| 6 | C6 | Answers, stating *R* (CALC-47) |

- **The read gate filters the output.** A summary may be open while its details are closed (D-25), so the evaluator reads everything and is fully trusted. *Except free questions* (D-100): C12 judges a free question before it is computed, and it reads only details the asker may read — *sharpened by D-107:* C12 alone calls the evaluator for people and agents (*widened by D-110:* for every reader outside), and judges in two layers, before computing and, before anything is released, on what was really read. The filter also covers error messages and the reasons of results that are not computable, because both may name a closed value.
- **The schema of the API and MCP is meaning out too** (D-110): C6 builds the whole schema per module set (I-B3); C12 decides which part each reader sees, so that an agent sees only the tools and fields it may read (D-82).
- **Files and rejection records** are fetched from the kernel by C12 and released by it (D-110): a file whole, by the read rules of the facts that refer to it (D-34); a rejection record filtered, as the answer to a writer (D-98).

**3. Reaction**

| # | Component | What happens |
|---|---|---|
| 1 | C3 | Keeps every condition as a timeline: an action changes it; time only reaches its points (*changed by D-109*) |
| 2 | C5 | Asks C3 for the changes of conditions since the position and tick it reached — in order, with their cause — and decides what fires: from no to yes (*changed by D-109*) |
| 3 | C4 | The reaction records **its own action**: the decision to send, or facts recorded automatically. Actor: **the system**, one entity per kernel, with the reaction named as basis of authority (D-94); approver: the installer of the version (D-23) |

A decision to send goes on as path 6 (*changed by D-110*; before, a step 4 here: "C11 sends").

- **Reactions run after the action that set them off is stored, and the writer does not wait for them.** State (stock, balances, status) is a computed value and is right at once; reactions are only for what must happen.
- **If a reaction's own action is rejected**, the rejection is recorded as usual and the responsible person is told (D-26). The reaction does not retry, because the result would be the same.

**4. An agent's request** — *not a path of its own since D-110:* an agent uses paths 1 and 2 with its own identity.

- *Used by a person:* the agent comes in through MCP (C6); C7 recognises the agent and the person; it reads with the narrowest rights (C12); it writes through C4 as actor, on behalf of that person. An approval is given by the person from a door they use directly, never through the agent (D-26).
- *Woken by a reaction:* the reaction records the decision (one task); by path 6, C11 calls the agent platform carrying **only the task and the one-time permission, no business data** (D-110); the agent comes in through MCP with it and may do only what its workflow module states; every action names the task.
- **An approved proposal is recorded by the write gate automatically when the approval comes in**, with the proposer as actor and the approver as approver. All constraints are checked at that moment. If it is rejected (for example the stock is gone), the proposer and the approver are told; the proposal is then ended, and trying again is a new proposal (D-94).
- **"Does the condition still hold"**, shown when a proposal is read (D-85), is meaning out: C12 asks C3 for it on path 2 (*changed by D-110*; before, C5 computed it).

**5. Installing a version**

Preparation (C10, C3, C6) → the cut, one fact in the order of C4 → clean-up (C3, C5). See [Module lifecycle](#module-lifecycle) (D-23).

**6. Effect out** *(added by D-110)*

| # | Component | What happens |
|---|---|---|
| 1 | C4 | A decision to send is recorded — by a reaction (path 3), or as an approved proposal for a message that needs judgement (D-27) |
| 2 | C11, C12 | For the decision, C11 asks C12 for the content. C12 asks C3 for the content and the recipient, **computed at the position of the decision** as a frozen rule — never cut (D-102, D-107) — and judges it **with the recipient as reader** ([C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 5). A part closed to the recipient: **nothing is released** |
| 3 | C11 | Fills the fields of the mapping; sends exactly once, the identity of the decision fact as key (D-22); retries; refuses an effect from a scenario; uses only secrets registered for its kernel's kind (D-57) |
| 4 | C4 | The result is recorded: sent, failed after giving up, or **not sent, since a part is closed to its recipient** — and then the responsible person is told (D-26) |
| 5 | C6 | An answer from outside comes in as every message from outside does, through an incoming mapping, and goes to C4 as facts in (D-27, D-81) |

- **The content of a message has two natures:** it is computed as a frozen rule that acts — never cut, at the position of the decision, so that it can be produced again exactly (D-107) — and released by the read gate like any meaning out. C12 calls the evaluator for it; C11 never does.
- **An answer to our own call is a message from outside.** Between two Unitis, the effect out of one side is a request from outside on the other: the same path on both sides.

## Open

Nothing is left to decide for the architecture itself. Questions that belong to components. Each moves to its component file in `3-components/` when that file is created.

| ID | Question | Component |
|---|---|---|
| Q-06 | How does the API stay stable when a module moves to a new version? Basis: a frozen version never changes (CHANGE-1), and users are not affected until they choose to move (CHANGE-15) | C6 |
| Q-07 | Which authentication mechanism, and how is a session mapped to an acting entity? | C7 |
| Q-13 | The exact read and write tools exposed through MCP, and how the identity of an agent limits them (roles: D-08) | C6, C7 |
| Q-19 | What counts as one component, what technical form the manifest takes, and what is the best way to declare and check it? To be discussed in technical detail | Component declarations |
| Q-27 | **Authenticity of module packages:** a fingerprint proves a package is whole, not that its owner froze it. Are versions signed by their home store, and how is a signature checked when a package comes from any source (D-24, D-62)? | §4 (security) |

*Moved:* Q-03 to [C2](3-components/c2-model-store/README.md#open) (D-90); Q-25 and Q-30 to [C4](3-components/c4-write-gate.md#open), when its file was created (3 Nov 2026); Q-30 answered there by D-96, with the notes gathered for C4. The notes gathered for C3 moved to [C3](3-components/c3-evaluator.md#notes) when its file was created (4 Nov 2026). Q-05 to [C1](3-components/c1-kernel/README.md#open), when the joint session on storage and speed was planned (8 Nov 2026, D-111).

## Notes

### The picture — direction stated by Fareza

At the centre is the **graph**: the place where all of an organisation's logic, flows, rules, and permission rules are written. Beneath it is the **kernel**: the memory that records every event and never erases anything. **Agents** reason on top of the graph. People, agents, and other systems come in and go out through **doors (an API and MCP) generated from the graph**. People decide when the graph is built, and the graph decides what needs approval while the system runs.

Five beliefs behind this picture:

1. The standard lets the graph hold the scale and complexity of a real organisation. In the PoC, the graph broke when modules were combined; the form of the standard fixes the causes. → C2
2. The graph is the centre of agent reasoning, and agents must be able to navigate it easily, quickly, and efficiently. → C2, [Agents](#agents)
3. The graph is also the system's logic, packaged as an API and MCP generated from the graph — not the PoC's raw generator and compiler. → C6
4. The kernel keeps its principles; its scale and performance are solved with technology. → C1
5. The graph can state reactions ("when X happens, do Y"), and the system can run them without the kernel knowing what is in the graph. → C5

### Anatomy map

From the deck *Anatomy of an Intelligent System*:

| Part | In the new system | Components |
|---|---|---|
| **Memory** | The kernel: facts with two times, only ever added | C1 |
| **Reasoning** | The graph: concepts, calculation rules, constraints, reactions | C2, C3, C5 |
| **Nerves** | Language models connecting people and the system; the agent runs outside v1 (D-08) | C6 |
| **Senses** | Doors in: forms, API, MCP, import and migration | C6 |
| **Hands & feet** | Doors out and actions: API, MCP, reactions, agent proposals | C11, C5 |

### Component declarations (notes)

From *Community OS MVP: Direction and Plan* (16 Oct; partly outdated, see [CLAUDE.md](../CLAUDE.md#2-sources-of-truth)), not yet decided for v1:

- **A declaration is a manifest in the code**, one per component. It lists what the component offers and what it uses — including SQL and HTTP paths — and names its purpose, its district, and its anatomy part.
- **Components meet only through declared doors.**
- **A checker in CI compares each manifest with the code** and refuses a mismatch with a named reason, in the style of a refusal code.
- **Community OS derives its map from the sources, not from v1's kernel or doors:** a reader of the repository (components and edges, from manifests and code), Git hosting (commits), CI (test runs and observed edges), and its own workspaces. Every edge carries its source.

### Component boundaries and the map of the system

- The system is made of clear components: one job, one owner, a declared boundary.
- The structure of the code should be turnable into a graph shown in Community OS, so that the map of the system is **derived from the system itself**, not drawn by hand. One practical coding standard for all contributors.
- From *Community OS MVP: Direction and Plan*: the map must be derived from its sources, never drawn by hand. An experiment on the PoC code showed that reading the code alone gives a wrong map; components must **declare** their connections (*component manifest*, *declared doors*), and those declarations must be checked automatically.

### C5 Reaction engine and scheduler

- **From the write gate (D-97, case 6):** a reaction's own action carries a request key derived from its firing — the reaction, the action that set it off, the time of the condition — so that a firing repeated after a restart gets the first result.
- **From the write gate (D-95, case 2):** when a workflow's limit per period is reached, reactions should not wake its agent again in that period — the count is a computed value, readable before waking — and the responsible person is told once, not once per rejection.
- **From the evaluator (D-104):** a condition not computable or empty does not fire, **and goes on a list of conditions that cannot be computed**, for the installer and agents; "does it still hold" not computable shows as "cannot tell"; C3 answers "when may this change" for every formula, so C5 schedules instead of checking periodically, and asks again when C9 names a new fact. *Changed by D-109:* C3 keeps conditions as timelines and C5 keeps no schedule.
- **From the evaluator (D-107):** the list of conditions that cannot be computed is kept by C5; the evaluator only answers, with its reason. *Changed by D-109:* kept by C3, as a reading of the timelines of conditions.
- **From the evaluator (D-108):** **the clock gives *T* only on its tick**, so that "when may this change" always has a bound — at worst the next tick; the size of the tick is decided here. A condition whose bound is only the next tick is checked at every tick, and is shown before installing. **The list of conditions that cannot be computed conflicts with the Studio's warning** to guard optional values with `exists` ([C2 rules](3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)): a guarded condition turns a missing value into a silent "no" — to be resolved here, with the Studio's quality rules. Whether reactions run in a scenario kernel is decided here.
- **From the evaluator (D-109):** C5 **holds the clock and decides what fires**; detecting when a condition changes is C3's ([knowing what changed](3-components/c3-evaluator.md#knowing-what-changed)). C5 asks C3's door 12 with the position and the tick it reached, and gets the changes of the timelines of conditions in order, one entry per action and per tick, each with its cause — an action, time reached, a new module set, or a redaction. C5 keeps no schedule. **Material, not decided** — the treatment per cause: proposed that a redaction does not fire, since it changes neither the world nor what is known of it, only what can be read; and that "not computable → yes" fires as "no → yes" does, since the need is real (a reorder).
- **From the boundary review (7 Nov 2026), not decided — who owns "now":** it is taken in three places — the recorded time (C4), the default *T* of a reading (C6, main path 2), and the tick (C5). In the main kernel all three follow the wall clock; in a scenario with a simulated clock ("one month ahead", to train staff) it is not said which "now" a reader there uses. *Proposed by Claude, for the shape:* one source of "now" per kernel, the clock, used by readings and reactions; the recorded time stays the write gate's, since it is the order of knowledge, not the time of the world.
- **From the end-to-end scenario of the boundary review (7 Nov 2026), not decided — the baseline at installing** (D-23) keeps a new version from a flood of firings, but then invoices already overdue when a reminder reaction is installed are never reminded: right against a flood, wrong for billing. *Proposed by Claude:* perhaps a choice per reaction, such as "fire for what is already yes at installing", shown before installing.
- **From the crossings and triggers (D-110):** C5 decides what fires and has it recorded through C4; what is sent follows as main path 6. C5 needs **no read rules of recipients**, and **"does the condition still hold" is not C5's** — C12 asks C3 for it when a proposal is read (changes D-85).
- **From the joint session, part S2 (D-117):** when derived storage is rebuilt, the evaluator rebuilds the timelines of conditions **at the position C5 still needs**, then follows forward, so that no change of a condition is skipped ([C3 notes](3-components/c3-evaluator.md#for-the-joint-session-on-storage-and-speed)).
- **The form of a reaction is decided in [C2](3-components/c2-model-store/07-reactions.md#reactions)** (D-80); the form in the paper test below is an earlier proposal. Left to C5: **a firing log with both times** — the basis of once per, of auditing, and of the list of firings set off by knowledge later corrected. *From the end-to-end scenario of the boundary review (7 Nov 2026):* every firing is already recorded in the kernel as the reaction's own action (main path 3), so the log may be read from those facts rather than kept as a second store — to be decided here.
- **The problem:** the graph can write the flows and logic for reactions, but events go into the kernel, and the kernel knows nothing about the graph. The PoC had no reactions; other systems usually hard-code them. See [log](../log.md#settled--do-not-revisit) for what is and is not new.
- **The bridge is half there:** the gate already reads the graph at every action. A constraint refuses when its condition changes from *yes* to *no*; a reaction carries something out when its condition changes from *no* to *yes*. The kernel does not need to learn the graph: the bridge is the **gate** (for actions) plus a **time scheduler** (for time). *Changed by D-109:* the bridge is the evaluator, which keeps conditions as timelines; C5 holds the clock.
- **Paper test** ([appendix](../appendix/reactions-paper-test.md)): an enterprise distributor, seven scenarios, all passed on paper. Main findings:
  - F1 — most ERP automation is really computed values plus constraints (CALC-5); reactions are only for things that must *happen*: notifying, proposing, calling an outside system;
  - F6–F7 — rules do not read "now" (`form/06` §2.7), so the reaction engine holds the clock; most time conditions can compute when they will change;
  - F8–F9 — the two times make "learned late" explainable; reactions need a `late` policy; reactions set off by knowledge later corrected can be detected;
  - F10 — cycles between reactions from different authors can be checked when the application is frozen;
  - F11 — installing a new version gives a baseline and an impact report, not a flood of reactions;
  - scale — the cost of one condition evaluation matters, not the number of reactions.
- Candidate findings CF-01 – CF-05 in [`standard-findings.md`](../standard-findings.md).
- *(D-152)* **The draft of the reaction form**, proved, with its holes: [the draft](../test/Q-15-module-format/format.md#the-reaction), [its holes](../test/Q-15-module-format/format.md#holes-of-the-reaction) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: what "current only" means for a correction learned late; what a period means, and whether a condition still yes fires again at its end; the source, valid time, reason, and request key of a reaction's own action, also of a firing set off by the clock alone; **who is responsible when a reaction's action or message fails** — a reaction has none of its own, only a workflow has; a late notice cannot say it is late, and the *T* its content is read at; when a window of gathering opens and closes, and who stays in the group; the list of firings set off by knowledge later corrected.

### C11 Doors out

- **Decided by D-110** ([main path 6](#main-paths)): C11 only delivers. The content of a message follows the read rules of its recipient (D-80, D-82) and is released by C12, computed at the position of the decision to send it (D-107); **a message holding a part closed to its recipient is not sent** — the result is recorded as a fact and the responsible person told. C11 never calls the evaluator and reads no read rules. Waking an agent carries only the task and the one-time permission. An answer to our call comes back through C6.
- **A crack in D-22:** a message body is produced again from the facts, the module version, and the times. If the compiler or the evaluator changed meaning, a body produced again could differ from what was really sent. Closed for now by D-64 (meaning never changes silently); to be checked when C11 is discussed.
- *(D-152)* **The draft of the outgoing mapping**, proved, with its holes: [the draft](../test/Q-15-module-format/format.md#the-mappings), [its holes](../test/Q-15-module-format/format.md#holes-of-the-mappings) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: send once, keyed by the decision fact, and have C4 record sent, failed, or not sent; link an answer to the decision it answers; a field taken from a property of another concept (the account number of a policy's holder) is read as empty today; waking an agent hands over only the task and the one-time permission, the task as an entity of the base module System (D-85), which the samples of the draft do not use yet ([hole 12 of the agent workflow](../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)).

### C10 Module lifecycle

- **From paper test B (F5):** installing one module means freezing a new version of the application (D-87); a closed step "add to the application and install" would make it easy.
- **From base modules (D-86):** whose rules judge a freeze — those installed at the module's home (Community OS for community modules, the organisation for private ones).
- **From agent workflows (D-89):** the closed list of draft operations that a workflow's "may do" may name.
- **From the write gate (D-96, case 6):** a cut rejected because another cut entered since its preparation is prepared again automatically, and the person installing is told.
- **From the write gate (D-93, case 5):** proposals still waiting for approval that a new version would affect are named in the behaviour-change report, since an approved proposal is checked with the module set in force at approval.
- **From the evaluator (D-105, D-106):** the behaviour-change report gains the numbers of the impact on real data — computed by C3 in the background during preparation, complete or openly partial; in the same preparation C3 builds the kept values of the next set, ready at the cut.
- **From the evaluator (D-108):** examples of the kinds accept and reject are submitted by C10 through C4 in their example kernel, and compared by the evaluator; the decision to install comes after the preparation, so that the impact report is seen first.
- **From the end-to-end scenario of the boundary review (7 Nov 2026), not decided:** who may read and change a draft. Read rules apply to the model installed, read through the meta view (D-82), while a draft lives in C10's workspace (D-60).
- **From the crossings and triggers (D-110):** publishing a module to Community OS is the model going out — named outside the three crossings for now, to be placed here.
- **From the evaluator (D-107):** C10 calls the evaluator's doors 6 – 8 (examples, impact, the next set) and door 4 for quality rules over the meta view of a draft; the impact and the next set's values are computed in one pass, and during the preparation the evaluator keeps both sets up to date; the impact report shown to the person installing passes C12.
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: refuse at freezing a consequence that names a mapping or a workflow not found in the set; a setting with no rule on who may change it; a generic kind outside the configuration layer; **when the personal mark is required** — the standard's own conformance modules leave it out, the mark being provisional (appendix A); which entity is "the organisation" that carries its settings; filling the responsible person of a workflow and the organisation's settings at installing; the installer's advance approval covering reactions, workflows, mappings, and their kinds; which modules are the organisation's own, for closings; the Studio's warning on a step of `iterate` that does not round; proposals pending when a new version is installed.

### C6 Doors (API and MCP)

- **From the write gate (D-93 – D-98):** the form of a request carrying several actions, with "stop" or "continue" and the answer "not tried"; the five answers and errors at the door; rate limits, also for attempts rejected again and again; a request key per action and its fingerprint; the door "check only", only through doors a person uses directly.
- **From the evaluator (D-105):** the rate limits of an agent's doors also count its attempts in scenarios, so a scenario is never a cheaper door than the real one.
- **From the evaluator (D-108):** the mechanical explanation in words — a trace with the graph's labels (D-103, point 6) — is produced at the doors; how an outside AI or system writes into a scenario kernel, assumptions in bulk included ("every price +10%"), with the graph's part D.
- **From the evaluator (D-107):** the doors in never call the evaluator's answering doors directly; every reading by people and agents goes through C12 (only pinning kept values reaches the evaluator from the doors in). Limits on the number of questions an agent asks are the doors' rate limits.
- **From paper test B (F10):** agents need the rejection records through MCP, under the read gate, to find patterns (the learning loop, Q-26).
- **From read rules (D-82):** the schema of the API and MCP per reader, so that an agent sees only the tools and fields it may read. *Changed by D-110:* C6 builds the whole schema per module set; which part each reader sees is decided by C12.
- **From the crossings and triggers (D-110):** C6 is **the one way in for every message from outside**, answers to our own calls included; it carries and changes shape, and refuses only for a mechanism (no login, a rate limit, a size), never for meaning. A file uploaded before its action waits as in a waiting room, not yet testimony, with limits of size and rate at the door.
- **From agent workflows (D-83):** the list of MCP tools per workflow.
- **Parked from the joint session (10 Nov 2026), not decided** — Fareza's idea, checked by Claude: the doors for reading and writing come **automatically from the modules** (as D-07 already holds), with no module written by hand to make an API — a hand-made door for writing could pass around the write gate, and its shape could drift from the kinds of action after a change of version. What a module's author may add are **hints**: names of doors, grouping, descriptions for agents. **Named shapes of reading** — for example "stock per warehouse: item, warehouse, stock, value" — are meaning, so they may live in ordinary modules, and give agents one clear door instead of several questions; whether the standard's forms already hold them is to be checked here. *Added by D-119:* the author also names **work lists** and marks properties **searchable** ([C1, reading needs added after S2](3-components/c1-kernel/README.md#reading-needs-added-after-s2)).
- **Navigating documents by meaning** (parked from the kernel, D-34): the archive takes the structure of the modules' meaning; people and agents navigate it that way, while files stay flat in the kernel. Shared with C3 and C12.

- The graph is the system's logic, but packaged for what people need: **an API or MCP generated from the graph**. Users can build their own interfaces or connect outside systems. The same doors serve **data input, migration, and projection**.
- The standard does not govern display or how people interact (`00-principles.md` §2).
- **Migration fits the two times:** old data comes in with its original valid time; the recorded time is the moment of import; the action's source names the original system (FACT-19).
- The compiler and generator do not disappear; they move behind the doors. Something still has to run the rules.
- The agent is an MCP client (D-08); the read and write tools it uses are exposed here (Q-13).
- Writing through the API needs access rights (C7). Every write goes through the gate (C4).
- *(D-152)* **The draft of the incoming mapping**, proved, with its holes: [the draft](../test/Q-15-module-format/format.md#the-mappings), [its holes](../test/Q-15-module-format/format.md#holes-of-the-mappings) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: carry a call to the write gate, which turns it into facts (D-159), and return the identifiers of new entities; **the valid time when a caller names none** — "now" to the second avoids a rejection of two values on one date ([the draft, hole 2 of the system's forms](../test/Q-15-module-format/format.md#holes-of-the-systems-forms)); hints for the doors (hole 8); at the general door, the source and the request key, a recorded time stated by the caller ignored (FACT-15), targets named by their real identifiers, and who may use it; what keeps an answer from outside from being recorded twice, since an answer has no number of its own; whether a bank's "paid" is an answer or a new message; an answer that is a failure.

### C7 Identity

- **From agent workflows (D-83):** the one-time permission names its workflow and task; every chat session within a workflow opens a task.
- **From mappings (D-81):** an outside system is an entity of its own and the actor of its incoming messages; making sure a message really comes from its sender (for example a signature) belongs here and to §4.
- **From the boundary review (7 Nov 2026), not decided — the vault:** at first sight it lies outside "recognising who comes", since only C11 uses the keys for outside systems. *Claude's reading:* C7 holds **all credentials, both ways** — proving who comes to us, and proving us to outside parties — and both move with a relocation and go with a destruction (D-58); so the vault stays in C7, with its sentence of role sharpened.
- **From the write gate (D-94, case 5):** when a person leaves, a **handover list** — the approvals they gave, the work they are the responsible person for, the versions they installed — so that advance approvals do not lapse unseen and someone is told.
| Part | Where | Note |
|---|---|---|
| Authentication (identities, passwords, tokens) | A common authentication system, as in standard practice; the session reads it *(concept stated by Fareza)* | Its result: this session belongs to entity *X* |
| Who someone is, which role they have, what they may access, what they may do | Content in the graph and the kernel; every access is checked against the session and its role *(concept stated by Fareza, not yet discussed in detail)* | The standard separates type from role (`form/04` §2.5, CONCEPT-13) |
| Write authorisation | Constraints in the graph, run by the gate (C4) | Example in the standard: a purchase above 10 million must be approved by someone else who is a manager (`form/06` §2.12) |
| Read authorisation | Decided in [Read permissions](#read-permissions) (D-25); enforced by C12 | The form of a read rule: [C2](3-components/c2-model-store/09-read-rules.md#read-rules) (D-82) |

Every action has an actor, a recorded time, and a source (FACT-19); an AI or a machine acting for someone else must name an approver (FACT-20).

Decided in [§1](1-scope.md#users) (D-12): identity recognises both the **client** and the **person** on whose behalf it acts. How it does so is Q-07. One login may be mapped to a different entity in each kernel it enters (see [Identity across organisations](#identity-across-organisations), D-17).

**Suggestion by Claude, not decided:** a person's record in each kernel can keep **identifiers from outside** — an e-mail address, an account ID, a tax number for an organisation — as ordinary properties. This needs no new mechanism or form, only a content convention, as ordinary systems do. It lets two organisations recognise each other when they exchange data, without sharing internal identifiers; and if v0.2 of the standard, or a digital identity across organisations, comes later, old records can be linked without being changed — which matters because a defined result may never change ([decision 0059](../../uniti-standard/decisions/0059-compatibility-promise.md)).
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: a login → the acting entity and its kind of actor; an outside sender recognised by the setting that names it; a login → the reader for the read gate; who may approve a proposal, and from which door; the secrets mappings name; the one-time permission of a woken agent; who may use a workflow in a chat.

### C12 Read gate

- **From the evaluator (D-101):** every value a question reads must be readable by the asker, values used to filter included; a computed property of a module counts as one value, under its own read rule; judged before computing (D-100) — *sharpened by D-107:* and on what was really read, per cell, before release.
- **From the evaluator (D-102):** a refusal is never shown as empty or 0; whether an unreadable row is marked or left out of a list is for C12 to decide.
- **From the evaluator (D-103):** inference by subtraction — a total open while some of its details are open reveals the rest, with or without a trace (payroll: the total of ten salaries and nine of them).
- **From the evaluator (D-104):** a read rule whose condition is not computable or empty means closed.
- **From the evaluator (D-107):** C12 alone calls the evaluator for outside askers ([C3 doors](3-components/c3-evaluator.md#the-evaluators-doors), doors 1 and 2) — the one path for meaning out; it judges in two layers, the second on the readable things the evaluator reports it really read per cell, stopping at a computed property of a module; a free question identical to a computed property, by fingerprint, is judged by that property's read rule; the impact report shown to the person installing is filtered by that person's read rules; the cost of the second layer for a large report is measured in the joint session on storage and speed.
- **From the crossings and triggers (D-110):** C12 is **the judge of meaning out to any reader**, and its duty widens accordingly: the content of outgoing messages, with the recipient as reader, asked of C3 at the position of the decision as a frozen rule, never cut; calls to outside systems; which part of the schema of the doors each reader sees; files and rejection records, fetched from the kernel; "does the condition still hold" when a proposal is read; an export, with **the organisation itself as reader**, released on the approval recorded. A whole item — a file, an export — is decided and passes whole; meaning that may be partly closed is filtered. How C12 calls C3 for a message, and its doors, are decided when C12 is designed.
- **From the joint session (D-119):** for work lists, a count ("143 claims waiting") can reveal rows closed to the asker, and rows removed after a page is cut leave pages uneven — so filtering comes before counting and before paging; searching is reading, so a match on a closed property never appears; who may read the actions of an agent is a read rule ([C1, reading needs added after S2](3-components/c1-kernel/README.md#reading-needs-added-after-s2)).
- **From the write gate (D-98):** the answer to a writer and every reading of a rejection record are filtered — entities, times, and values the reader may not read marked "closed to you"; a constraint's address and message stay.
- *(D-152)* **The draft of the read rule form**, proved, with its holes: [the draft](../test/Q-15-module-format/format.md#the-read-rule), [its holes](../test/Q-15-module-format/format.md#holes-of-the-read-rule) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: whether a read rule for a concept opens its computed properties; telling "not there" from "closed"; **who is the reader when a message goes to a system**, not a recipient (Stripe, a bank); "now" as the time of reading; how a trace shows its closed parts, and whether formulas and provenance are shown; whether an ended task still reads (Q-35); **an agent acts only on what it may see** — beyond "only the subject of the task" (D-159). Found on the way: a module that sends messages must open their fields to the recipient, or nothing is sent — closed unless opened (D-25).

### Agents (notes)

The agent runs outside v1 (D-08); these notes inform the doors (C6) and identity and access (C7).

- **From the PoC:** a builder agent put together modules from business language; a separate accountant agent worked out the expected numbers without seeing the model; a person approved every step. Realistic sessions were more honest than scripted evals. Prototype 1 had an MCP connector with 11 tools for outside AI (tag `p1-final`), not carried over to P2.
- **To specify:** the read and write tools exposed through MCP (Q-13); how an agent states uncertainty, using results that are not computable with their reasons (CALC-28..30); mechanical checks that the tools and permissions are enforced (D-03). *Who may see and do what, and the limits enforced by the system, were decided by read rules and agent workflows (D-82, D-83).*
- **What MCP allows** (checked on 26 Oct 2026 against the MCP specification, SEP-2260): a server cannot start an agent session on its own; requests from a server to a client (sampling, elicitation) may only be sent inside a request the client started. So v1 cannot wake an outside agent through MCP; it can only call out (for example to a webhook or a scheduled task of the agent platform), after which the agent connects to v1's MCP. Asking a person for input in the middle of a session (elicitation) is possible while the session runs; support in clients is uneven.
- **What a workflow module states** is decided in [C2](3-components/c2-model-store/10-agent-workflows.md#agent-workflows) (D-83); the proposal first noted here (purpose, trigger, reading, writing, instructions, approvers, proposal or direct, limits) became that form.
- **Safeguard** (proposal): the independent check (the PoC's accountant) runs as a separate session with narrower read permissions — for example, it may not read the draft it checks.
- **Possibility map — what the standard gives agents:**

| In the standard | What agents can do because of it |
|---|---|
| Facts with two times (`form/01`) | Answer "what did we know at the time" |
| Computed values with a trace (CALC-44) | Explain a number from evidence, instead of making it up |
| Concept cards: definition, includes, excludes (CONCEPT-1) | Understand an organisation's terms, and know when a word does *not* mean what it seems to |
| Results that are not computable, with a reason (CALC-28..30) | Know what they do not know, and say so |
| Constraints and rejection records (CALC-38, CALC-42) | Understand why something was refused |
| Examples as proof (`form/08`) | Test their own proposals before showing them |
| Versions and behaviour-change reports (CHANGE-1, PROOF-22) | Propose changes safely |
| An actor and an approver on every action (FACT-19, FACT-20) | Act only with a valid approver |
