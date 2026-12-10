# §2 — Architecture

*In short:* the architecture holds what every component keeps — the invariants from the standard, from earlier decisions, and from the system's own choices (D-18) — and the system's own terms. All content lives only in the graph and the kernel, run by low-level mechanisms that twelve components carry, C1 – C14, C8 and C9 withdrawn (D-06, D-20, D-250). **Every activity is one trigger followed by one or more crossings of the system's boundary, each crossing with one judge** — the write gate for facts in, the module lifecycle for the model in, the read gate for meaning out — and doors carry, never judge; the eight main paths are derived from them (D-30, D-110). It also holds the decisions no one component owns: agents, presentation, approval, outgoing effects, the module lifecycle and the place of Community OS, read permissions, and migration.

## Specification

### The system's own terms

The terms the system adds, each with one sentence taken from the specification and a link to where it is defined. **Derived from the sections of the specification; no new decision.** Placed first because the invariants below already use them. The standard's own terms — fact, action, actor, approver, valid time, recorded time, module, module set, draft, freeze, install, projection, rejection, rejection record, example, and the rest — are in [its glossary](../../uniti-standard/01-glossary.md) and are not repeated. Where a term has several meanings, each is named.

**Time and order**

| Term | Meaning | Defined in |
|---|---|---|
| **Order number** | The number the write gate gives an action when it takes its place in the order; it gives the definite order the standard needs where actions share a recorded time, and a higher number never has an earlier time | [C1 action and fact](3-components/c1-kernel/03-content.md#action-and-fact) |
| **Position** | A place in a kernel's order of actions, named by its order number: "as of position *N*", "the position of the decision", "how far it has run" (D-356) | [C1 doors](3-components/c1-kernel/04-doors.md) |
| **The order guard** | The write gate adds an action saying "this follows order number *N*", and the kernel accepts it only if its last action is *N*; otherwise it returns an error and the write gate checks again | [C1 doors](3-components/c1-kernel/04-doors.md#doors) |
| **The clock, "now"** | One clock per kernel, held by C5; every "now" in that kernel — the recorded time, the default *T* and valid time, the read gate's time of reading, the ticks — is read from it; a scenario's clock is the real clock plus a shift that only grows | [C5 the clock and "now"](3-components/c5-reactions-and-clock.md#the-clock-and-now) |
| **Tick** | The clock read for changes of conditions caused by time passing — one minute, on the whole minute; readings and recording use **the instant** instead | [C5 the clock and "now"](3-components/c5-reactions-and-clock.md#the-clock-and-now), point 2 |
| **The point a tick reached** | How far reactions and clock have run — a position and a tick — given to the evaluator, which answers the changes of conditions since, in order, each with its cause; a change at a future *T* is not returned until a tick reaches it, so C5 keeps no schedule | [C3 knowing what changed](3-components/c3-evaluator.md#knowing-what-changed), point 6 |
| **The present** | Given by the caller with each question — the read gate's time of reading, the write gate's recorded time; an example kernel's present is its clock; only an *R* after the present is refused | [C3 the questions that can be asked](3-components/c3-evaluator.md#the-questions-that-can-be-asked) |
| **Time of reading** | The instant at which the read gate judges rights: one for one whole request, the same instant as the request's default *T*, so that a list is never judged under two states of rights | [C12 how it judges](3-components/c12-read-gate.md#how-it-judges), point 1 |
| **Timeline** | A value as a function of *T*, kept only at its points of change; the conditions of reactions are kept so, per entity — an action changes a timeline, time only reaches its points | [C3 what is kept ready](3-components/c3-evaluator.md#what-is-kept-ready); [path 3](#main-paths) |
| **The cut** | The one fact "version *N* installed" entering the order between the preparation and the clean-up of an installation: actions before it use the old version, after it the new | [Module lifecycle](#module-lifecycle) |

**Kernels and modules**

| Term | Meaning | Defined in |
|---|---|---|
| **Uniti OS; an installation** | **Uniti OS** is the system this specification describes, as an organisation uses it; v1 is its first version. **An installation** is one running copy of it on a server, serving one or many organisations — not to be confused with installing a version of a module (D-356) | [§1](1-scope.md); [§6, operations](6-implementation.md#operations) |
| **Kinds of kernel** | One mechanism, four kinds, set when a kernel is born and never changed: **main** — real testimony, never discarded; **test** — test data, effects only to test destinations; **scenario** — assumptions, nothing leaves; **example** — a module's example data, rebuilt from the module | [C1 kinds of kernel](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) |
| **Scenario layer** | A scenario is a layer on the main kernel at one *R*, holding facts of assumption; the base stays at that *R*, and a scenario has no birth action of its own | [C1 kinds of kernel](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel); [life cycle](3-components/c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| **Birth action** | The first action of a main kernel: it installs one frozen version of the birth package and records the defaults of its settings, the organisation itself, its founder as administrator, its default time zone, and the system entity | [C1 life cycle](3-components/c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| **Birth package** | An application — a set of module versions frozen together, owned by the base modules' owner — installed when a kernel is born | [C2 base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package), point 5 |
| **Base modules** | The content shipped with the system, in the birth package's two layers: the **configuration layer** — **System**, **Permissions**, **Approvals and proposals**, **Documents**, **Presentation**, **Mandatory quality rules**, **Meta vocabulary**, and the standard's **Units** and **Parties** — which the mechanisms depend on, which cannot be uninstalled and only grows; and the **capability layer**, useful from the first day and removable, the Studio among it | [C2 base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) |
| **`uniti-base`** | The owner account of the system's base modules, apart from the standard's owner `uniti`; its name is fixed once the format of the data is frozen | [C2 base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package), point 4 |
| **The application** | The one private module every organisation normally has — which modules and which versions are used together; it only assembles and changes no computed result; the birth package is the first | [Module lifecycle](#module-lifecycle) |
| **Settings** | Properties a module offers for its settings, whose values the organisation records as facts, with history and two times | [Module lifecycle](#module-lifecycle); [C2 settings](3-components/c2-model-store/06-settings.md#the-marker-for-settings) |
| **Kind of action** | A form of the system: a minimal declaration of one act, such as "approve an order"; agents act only through kinds of action, one MCP tool per kind | [C2 kinds of action](3-components/c2-model-store/04-vocabulary.md#kinds-of-action); [Agents](#agents) |
| **Set resolver** | The module lifecycle's answer to which module set kernel *K* uses at *R* or at order number *N* — the graph's door 1 | [C2 doors](3-components/c2-model-store/03-doors.md#doors), point 2 |
| **Home** | The one store that gives a module its version numbers, and where it is frozen: Community OS for a community module, the organisation's store for a private one | [C2 module store](3-components/c2-model-store/02-shape.md#module-store), point 2 |
| **Local store** | An organisation's store of module versions: copies of every version it has used and the home of its private modules, shared by its main, test, scenario, and example kernels; a package enters it only when judged by the module lifecycle | [C2 module store](3-components/c2-model-store/02-shape.md#module-store), points 3, 4 |
| **Draft workspace** | The module lifecycle's place for drafts: not facts, changed only through closed steps derived from the forms, several at once, each naming its base | [C10 the draft workspace](3-components/c10-module-lifecycle.md#the-draft-workspace) |
| **Meta view** | The content of modules read as entities and facts of a fixed meta vocabulary, emitted by the compiler; rules about the content of modules are written over it, and the model itself is read through it under read rules | [C2 rules](3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints), point 6; [C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 7 |
| **Kept value** | A computed value the evaluator keeps ready; not a fact — if it differs from a calculation from the facts, the facts win | [C3 what is kept ready](3-components/c3-evaluator.md#what-is-kept-ready) |
| **Cards with two ranges** | Facts rearranged by the kernel, beside the index per entity: derived, but not projections — they need no module and outlive module versions; not the standard's concept and property cards | [Kernels, modules, and projections](#kernels-modules-and-projections) |

**Crossings, gates, and doors**

| Term | Meaning | Defined in |
|---|---|---|
| **Crossing** | One of three ways across the system's boundary — facts in, the model in, meaning out — each with one judge | [Main paths](#main-paths) |
| **Judge** | The one component that makes a crossing: the write gate (C4) for facts in, the module lifecycle (C10) for the model in, the read gate (C12) for meaning out | [Main paths](#main-paths), rules 1 and 6 |
| **Trigger** | What starts an activity: a request from outside, knowledge growing, or time passing | [Main paths](#main-paths) |
| **Door** | Two meanings: **the system's doors** — the API and MCP generated from the graph, in (C6) and out (C11), which carry and change shape and never judge meaning; and **a component's doors** — what it offers other components, each a door of its door crate, numbered in its build sheet | [Places of content and mechanisms](#places-of-content-and-mechanisms); [Main paths](#main-paths), rule 3; [§6 component manifests](6-implementation.md#component-manifests) |
| **Door crate** | The one crate of a component's folder that is its door: the only part other components may use | [§6 component manifests](6-implementation.md#component-manifests) |
| **Manifest** | One file per component stating, among others, its role, the doors it offers and uses, the crossing it judges, the content addresses it relies on, and its reach outside the process; checked by the checker in CI | [§6 component manifests](6-implementation.md#component-manifests) |
| **Fixed doors** | The doors not generated from the module set — upload a file, the login pages, the general door; they only grow | [§4 the versions of the system](4-cross-cutting.md#the-versions-of-the-system), point 2 |
| **General door** | The door "add facts", for an action with no kind of action: for imports, migration, and people holding the right "may add facts directly" | [Agents](#agents); [C4 checking one action](3-components/c4-write-gate.md#checking-one-action) |
| **Stage** | Three meanings: **the stages of the write gate** — 0 admission, 1 frame, 2 fact form and fit of values, 3 fences, 4 structure, 5 constraints, 6 proof of approval, 7 outcome; **the stages of a module** — draft, freezing, installation; **the stages of implementation**, 0 – 8 | [C4 checking one action](3-components/c4-write-gate.md#checking-one-action); [Module lifecycle](#module-lifecycle); [§6 stages](6-implementation.md#stages) |
| **Fence** | A check of the write gate's stage 3: the kind of action exists and the action fits it; attachments exist; a workflow's fences — kind allowed, the task alive, limits per task; every check of limits; no approval through an agent's door | [C4 checking one action](3-components/c4-write-gate.md#checking-one-action) |
| **Error at the door** | A request with no login, or one that cannot be read as an action: not recorded, so the kernel cannot be flooded | [C4 concept](3-components/c4-write-gate.md#concept-and-boundaries) |
| **Refusal, rejection** | **A refusal at the door** is for a mechanism — not recognised, a rate limit, a size, not readable — and is kept in the technical log only, nothing recorded and no request key used; **a rejection by the write gate** — a constraint failed, a fact's form wrong, a fence — is kept in a rejection record, apart from the facts; the module lifecycle also refuses, at freezing and for a package | [§4 the inventory](4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes); [C6 limits of mechanism](3-components/c6-doors-in.md#limits-of-mechanism) |
| **Catalogue of codes** | One closed, published, versioned list: every outcome of every component that does not succeed names a code from it, with its family and whether it may be tried again | [§4 the inventory](4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes); [the catalogue](4-cross-cutting.md#the-catalogue-of-codes) |
| **Request key** | A unique key from the sender, one per action, unique per actor; when the same key comes again the write gate returns the first result, so retrying is always safe | [Smaller boundary decisions](#smaller-boundary-decisions) |
| **Waiting room** | Where a file uploaded before its action waits, in the kernel's attachment store, not yet testimony; removed after 24 hours unless attached, only by its uploader | [C6 writing in](3-components/c6-doors-in.md#writing-in); [Main paths](#main-paths) |
| **Bulk mode** | The evaluator's mode for migration: values read by constraints are still updated per action; the others are built at the end | [C3 the evaluator's doors](3-components/c3-evaluator.md#the-evaluators-doors) |

**Reading**

| Term | Meaning | Defined in |
|---|---|---|
| **Readable; a readable thing** | What a read rule applies to — a concept, all its properties at once, or one property or computed value — is readable when some rule opens it and no rule of the organisation closes it | [C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 3 |
| **There for the reader** | Existence follows the read rule of the concept: an entity whose concept is closed to a reader appears in no list, and is answered as "no such entity" | [C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 6; [C12 what is released](3-components/c12-read-gate.md#what-is-released-and-how) |
| **Layers** | Four meanings: read rules **combined in three layers** — the owner opens, other modules add openings, the organisation's own modules add openings and may close; the read gate **judging in two layers** — before computing, on what a formula may read, and after, per cell, on what it really read; the birth package's **configuration and capability layers**; and **views in layers** — the generated base, the community's view modules, the organisation's own, preferences | [C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 3; [C12 how it judges](3-components/c12-read-gate.md#how-it-judges); [C2 base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package); [Presentation](#presentation) |
| **Free question** | A formula in the standard's language composed for a question over the installed model, with no formula in any module; only an answer — never used by a constraint, a reaction, or a read rule, and never recorded as a fact | [C3 concept](3-components/c3-evaluator.md#concept-and-boundaries) |
| **Frozen rule** | What judges or acts — constraints, conditions of reactions, read rules — comes only from frozen rules, proved by examples, never cut by a limit on cost | [C3 concept](3-components/c3-evaluator.md#concept-and-boundaries), discipline 8 |
| **Record of releases** | Every release of a personal value — the reader, the readable thing, the entity it belongs to, and the time; kept by the read gate, not facts | [C12 concept](3-components/c12-read-gate.md#concept-and-boundaries) |

**Approval and agents**

| Term | Meaning | Defined in |
|---|---|---|
| **Proposal** | A fact the actor records for an approver; once approved, the write gate records the action automatically, exactly as proposed | [Approval](#approval); [path 4](#main-paths) |
| **Approval at once, later, in advance** | At once — a proposal approved at once, from the approver's own login; later — the approver approves a recorded proposal; in advance — an approval with limits from one fixed list, which the gate checks the action stays within | [Approval](#approval) |
| **A person's own door** | "A door a person uses directly", at two levels: **a confirmation of will**, on the system's own confirmation page with a passkey, bound to what was shown; and **a door for persons only**, such as "check only", proving only that the client is not an agent platform | [C7 a person's own door](3-components/c7-identity.md#a-persons-own-door) |
| **Confirmation page** | A small page served by identity, apart from the shell and from every client, on which a person confirms an act of will with a passkey | [C7 a person's own door](3-components/c7-identity.md#a-persons-own-door); [§1 the shell](1-scope.md#the-shell) |
| **Check only** | A door of the write gate — "would this be accepted now?" — the same stages, nothing recorded; only through doors a person uses directly | [C4 rejections, answers, and doors](3-components/c4-write-gate.md#rejections-answers-and-doors), point 5 |
| **Task** | What an agent works under: one per wake-up by a reaction, or one per allowing by a person in a chat; every action of the agent names it, and its limits are counted per task | [Agents](#agents); [C7 agents and outside systems](3-components/c7-identity.md#agents-and-outside-systems) |
| **One-time permission** | The permission of one task, limited to that task, expiring | [Agents](#agents) |
| **Workflow** | A fence plus a brief: what an agent may see, may do, how much, who answers for it, and instructions for the language model, which are not guaranteed | [C2 agent workflows](3-components/c2-model-store/10-agent-workflows.md#agent-workflows) |
| **Way a, way b** | The two ways a woken agent's permission travels: **a**, a token per task in the call; **b**, a key per workflow, issued by an administrator, holding only for the open tasks of that workflow — way a if the workflow's wake mapping has a field `task_token` | [C11 waking agents](3-components/c11-doors-out.md#waking-agents), point 2 |
| **Responsible person** | The person told what a module's reactions or a workflow could not do; by default the installer, another may be named in the installation action | [C10 installing](3-components/c10-module-lifecycle.md#installing); [Agents](#agents) |
| **The system** (as actor) | One entity per kernel, recorded by the birth action: the actor of every action a reaction records itself, the installer of the version its approver | [C4 who acts](3-components/c4-write-gate.md#who-acts-and-approval) |

**Outgoing**

| Term | Meaning | Defined in |
|---|---|---|
| **Decision to send; result of sending** | The two facts of every outgoing effect: the decision, recorded with the reaction that fired or as an approved proposal; and the final result — sent, failed, outcome unknown, closed, or not sent | [Outgoing effects](#outgoing-effects-and-outside-systems); [path 6](#main-paths) |
| **Channel; mapping** | A channel is how to talk — HTTP in both directions, e-mail — a mechanism; a mapping is which data goes to which field, and back — content in a module | [Outgoing effects](#outgoing-effects-and-outside-systems) |
| **Destination** | Where and to whom a mapping sends — accounts and base addresses as settings, a secret only by name; each destination has its own queue and limit, and an address inside the server's own network is refused unless the operator opens it | [C2 mappings](3-components/c2-model-store/08-mappings.md#mappings); [C11 channels](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call), point 4; [C11 limits](3-components/c11-doors-out.md#limits-and-kinds-of-kernel) |
| **Held messages** | Messages over a mapping's ceiling per day, held until an administrator releases or cancels them, each an action recorded through the write gate | [C11 limits](3-components/c11-doors-out.md#limits-and-kinds-of-kernel), point 2 |

**Testing and building**

| Term | Meaning | Defined in |
|---|---|---|
| **Runner of examples** | The module lifecycle's runner of a module's examples — compute, accept, and reject through the evaluator, `react` through reactions and clock, `shows` through presentation, `sees` through the read gate — at freezing, and in stage 1 under the harness of conformance | [C10 freezing](3-components/c10-module-lifecycle.md#freezing) |
| **Harness of conformance** | Drives conformance in stage 1, in CI: for each example, the module lifecycle makes a bare example kernel and the evaluator's door 6 runs it | [§6 what stage 1 takes](6-implementation.md#what-stage-1-takes-from-later-stages) |
| **Independent session** | A session that confirms an expected result of an example without seeing the rule, as the PoC's "accountant"; the freeze record notes whether a person or such a session confirmed | [C10 quality](3-components/c10-module-lifecycle.md#quality), point 3 |
| **Preview; production** | The two environments: the preview, live during the staged implementation, may be reset until the format of the data is frozen; production, the kernel of Uniti, is never reset | [§6 the frame of implementation](6-implementation.md#the-frame-of-implementation) |
| **The system's owner** | The one who answers for Uniti OS as a whole: approves the expected results of tests in the words of the business, judges the visual design by looking, approves each merge from its report, signs each release with the key of releases, receives the alarms, and supervises the coding agents through tests and results; also the operator of Uniti's own installation. Today one person. **Always written in full** — not the owner of a module, a concept, or a property (D-357) | [§6 handing over](6-implementation.md#handing-over-to-implementation) |

**The shell**

| Term | Meaning | Defined in |
|---|---|---|
| **The shell** | v1's own web client, through which people do the organisation's work; it goes through the same doors as every other client, and a view holds no logic | [§1 the shell](1-scope.md#the-shell); I-B5 |
| **The envelope** | The parts of a request around the call it carries — the door, the request key, the kernel, the points of asking — read by the doors in, which check no content; it only grows (D-194, D-234, D-356) | [C6](3-components/c6-doors-in.md#the-shape-of-the-doors) |
| **Protocol sessions** | The state that HTTP or MCP keeps between the requests of one client, held by the doors in as state of a mechanism, never business data (D-194, D-356) | [C6](3-components/c6-doors-in.md#concept-and-boundaries) |
| **View module** | A module at a level of its own, apart from logic modules, that only points to addresses in logic modules | [Presentation](#presentation) |
| **Generated base** | What makes every module usable with no view — a list and a detail for every concept, a form for every kind of action, a list for every named reading — computed by the system's own rules, never stored | [C13 the generated base](3-components/c13-presentation/04-generated-base.md#the-generated-base) |
| **Locked signals** | Signals of the system's own, from a closed list, that no view may hide — "closed to you", "not computable", and the rest | [Presentation](#presentation); [C13](3-components/c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals) |
| **"My list"** | A person's list of things to handle: the one place for what asks a person to act | [§4 what the organisation sees](4-cross-cutting.md#what-the-organisation-sees) |

### Principles and invariants

*(D-18)* Every component keeps all of these. A design that breaks one of them is wrong.

**A. From the standard** — restated as duties of the system; not decided here.

| ID | Invariant | Source |
|---|---|---|
| I-A1 | **Keep, extend, propose** — for the whole system (D-59, D-74). **Keep:** every result the standard defines stays identical. **Extend:** where the standard is silent, has a hole, or limits what the system needs, the system adds its own forms and operations — versioned, proved by examples, **tested to the same bar as the standard's forms** (D-132), within the system's principles (no code, as little reliance on outside systems as possible). **Propose:** what proves itself goes to the standard's v0.2. Outside the standard's scope, the choice is the system's ([CLAUDE.md](../CLAUDE.md) §2) | [decision 0001](../../uniti-standard/decisions/0001-standard-first.md), [0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md), [0059](../../uniti-standard/decisions/0059-compatibility-promise.md) |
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
| I-B5 | **The shell is a client**: it goes through the same doors as every other. **A view holds no logic**, and showing is never security — who may see what stays with the read gate, writing with the write gate | D-246, D-249 |

**S. System choices**

| ID | Invariant | Source |
|---|---|---|
| I-S1 | The approver is always a person. For work done with no person present (for example at capability level 6), a person may give the approval in advance, within limits; the gate checks that this approval exists. This is stricter than the standard, which does not require the approver to be a person. How it is recorded and checked: [Approval](#approval) (D-21) | D-19 |
| I-S2 | Every component declares what it offers and what it uses. The form of the declaration: a manifest per component, checked in CI ([§6](6-implementation.md#component-manifests)) | D-10, D-324 |
| I-S3 | The actor is always taken from the login, never from the content of a request. *Only exception:* an example kernel takes the actor, the approver, and the recorded time as an example states them, since it holds no testimony ([C1](3-components/c1-kernel/03-content.md#action-and-fact), D-88) | D-21, D-88 |
| I-S4 | **Mechanisms now; procedures as content later.** The system provides the mechanisms likely to be needed; procedures and policies (migration steps, recovery steps, retention, governance, the law) are content in modules, adjusted when the need is known | D-53 |

### Places of content and mechanisms

*(D-06)*

**The graph and the kernel are the only places for content:** data, logic, rules, constraints, reactions, permissions, approval rules, agent workflows (the Studio among them), and proposals. *D-285:* **so in v1; after v1, a third place — the space of work —** for work that is neither meaning nor testimony, **bound to the same meaning**, only its keeping different; guarded by v1 now ([C13](3-components/c13-presentation/11-after-v1.md#after-v1--the-sketch-and-what-v1-guards-now)).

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
| Presentation | Gives meaning a form for people: a view composed for one reader, a document issued ([Presentation](#presentation), D-249) |

The components that carry these mechanisms are listed in [Components](#components) (D-20), with one more that this table does not name: the **model store** with its one compiler (C2, D-60). Presentation is carried by two components, C13 and C14 (D-250). Knowing what changed is the evaluator's (C3, D-109).

Plus one **build tool**, not part of the running system: a checker that compares component declarations with the code (see [Component declarations](#component-declarations); [§6](6-implementation.md#component-manifests), D-325).

### Kernels, modules, and projections

*(D-09)*

- **Every organisation has its own kernel.** Community OS / the MVP is itself an organisation, with its own kernel. An organisation is one account in Community OS, with one main kernel ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#what-one-organisation-is), D-38).
- **Example, scenario, and test data** live in kernels of their own kind, never in the main kernel (PROOF-8; [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel), D-40).
- **Derived tables, operational data, and clusters of data** are projections: derived from the kernel by the shape of the installed modules, bound to the module versions, and disposable and rebuildable. The facts are never touched (CALC-45..47). **Facts rearranged** by the kernel — an index per entity, cards with two ranges — are derived too, but are not projections: they need no module and outlive module versions (D-118; [C3, what is kept ready](3-components/c3-evaluator.md#what-is-kept-ready), point 5).
- **Modules live in Community OS** / the collaboration platform. People install or download them from there into their own Uniti OS.
- **v1 defines the form of a module package and a door to install it.** A package may come from any source; Community OS will be one of them, and v1 does not depend on it *(D-13)*.
- *(D-247)* **Community OS is an organisation running on v1, not part of v1.** Its content — modules, views, onboarding, the community's rules — is **the first modules built through the Studio once v1 is mature**; "a super module" is **a set of modules** installed in the kernel of the organisation Uniti, with no new mechanism. v1 gives the mechanism it runs on, as for any organisation: joining by invitation, logging in, agents by MCP, drafting, freezing, and signing modules at their home. Another organisation **fetches a module package from its home** by the module lifecycle's door "bring in a package", from an address ([C10](3-components/c10-module-lifecycle.md#modules-in-and-out); [Widening to come](#widening-to-come)).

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
- **An agent acts only through kinds of action** (D-71) at the outside doors: one MCP tool per kind while a reader's list is under a threshold (D-200, [C6](3-components/c6-doors-in.md#mcp-tools)), and its fences stated by kind. The general door "add facts" stays for imports, migration, and authorised people.
- **With no person present, an agent may do only what its workflow module states explicitly:** what it may read, what it may write, and its limits on value, number of actions, and time — the cost of the AI is the outside platform's (D-83). **The form of a workflow is decided in [C2](3-components/c2-model-store/10-agent-workflows.md#agent-workflows)** (D-83): authority = the rights of the party represented ∩ the workflow; limits as settings; a summary computed from the actions recorded; one allowing by the person opens one task, and connecting again uses it (D-175, [C7](3-components/c7-identity.md#agents-and-outside-systems)).
- **Every wake-up by a reaction is one task with a one-time permission** that is limited to that task and expires. Every action of the agent in that task names the task as its source. **The call carries only the task and the permission, no business data** (D-110); the agent reads what it needs through the read gate, like any reader ([main path 4](#main-paths)). A platform that can carry the permission into the agent's session gets **a token per task**; one that cannot — Claude Managed Agents cannot in one call — uses **a key per workflow**, issued by an administrator, holding only for the open tasks of that workflow, with more risk (D-212, [C11](3-components/c11-doors-out.md#waking-agents)).
- **An approval is never recorded through an agent's door**, not even when the agent uses the person's token. Identity tells the client apart from the person (D-12); approvals are accepted only from a door a person uses directly: **the system's confirmation page, with a passkey** (D-173, [C7](3-components/c7-identity.md#a-persons-own-door)). **Nor a freezing** (D-165): an agent may only ask for it.

### Presentation

*(D-249)* **One layer of presentation, with two outputs:** a **live screen** — in the shell ([§1](1-scope.md#the-shell), D-246) or in an agent's session through MCP Apps — or a **document issued**, produced at (*T*, *R*) and frozen ([§1](1-scope.md#documents), D-248). One form, one life cycle, one rule "no logic", one vocabulary.

**Views in modules of their own, over a generated base:**

- **A view module is a module at a level of its own**, apart from logic modules: logic changes rarely, views far more often, and a view may join several modules. A logic module works with no view at all, through **the base generated from the model**. The community may still ship both together, without binding them into one.
- **Layers, each over the one below:** generated from the model → the community's view modules → the organisation's own → preferences.
- **No logic in a view** (I-B5). A view only points to addresses in logic modules; a new number is a computed property in a logic module. **A condition for showing** is written in the standard's formula language and **judged as a free question for the viewer**: every value it reads must be readable by them (D-101, D-195). **Showing is never security.**
- **Page patterns from a closed list locked by the shell** — a list, a detail, a board, **a composed page** (D-254), a flow of steps, **a document** among them; **inside their regions, the arrangement is free**: what is shown, its order, its groups, its tiles.
- **Styling locked** — colours, fonts, borders, spacing, the shape of components, motion. Two exceptions: **a narrow parameter of brand** — a logo, one accent colour — checked for contrast; **a person's preferences of accessibility** — dark mode, density, size of text.
- **A closed vocabulary of components that grows centrally**, in new versions of the shell, contributed through Community OS — as the operations of formulas grow with versions of the standard. An organisation cannot write a component of its own.

**Composition and life cycle:**

| Question | Direction |
|---|---|
| The life cycle of a view module | **The same as a logic module's** — drafted, frozen at its home, installed through the application at one confirmation, judged by the checks of the form of a view. No second path. *D-268:* **a view records the versions it was written against and is checked at installation** — not exact versions, as logic modules have ([C13](3-components/c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)) |
| Navigation per role | Set by **the organisation's application**, which assembles with no effect on any computed result (D-87); what it does not choose follows the generated base, then the community's views |
| Changing another owner's view | **Extend** it in one's own view module, pointing to **the addresses of the view's parts** — never to a place in its structure — or **copy** it (ADDRESS-6). *D-256:* five closed operations; published parts a promise of stability ([C13](3-components/c13-presentation/02-form-of-a-view.md#addresses-of-parts-and-extending)) |
| Removing a logic module a view uses | The list of effects names the view; refused unless the view is removed or updated in the same change. A view module can always be removed: it holds no facts |
| Preferences | **Facts in the kernel**, pointing to addresses, at two levels: **a person** for themselves, **the organisation** by a holder of a right for a team — *D-291:* for every member, or for a role it names. Only **hiding, ordering, and pinning** inside views that exist. *D-270:* a person's over the organisation's — a default, never enforcement; *D-271:* preferences of accessibility marked personal, readable only by the person ([C13](3-components/c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)) |

**Locked signals**, which no view may hide — a closed list of the system's own, kept whole in [C13](3-components/c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals) (D-270); among them: "closed to you"; "not computable"; "computed as of position *X*"; "would be rejected now"; the difference between a proposal and a fact; an approval that needs a confirmation; "the numbers have changed since this text was written".

**Documents issued:** a document is the page pattern **"a document"** — a flowing page of sections, formatted text, and slots by address; **prose for one issue is a field of the action "issue"**, so it is a fact with an author and a time; **"issue" is a channel**, beside the shell and MCP Apps. **What is produced again exactly is the content** — data, text, the template's version — not the pixels; **the legal copy is the file frozen at issue**, named by its fingerprint. Data leaving to an outside party at issue is written in the record of releases (D-228).

**Toward the standard:** first a form of the system's own — versioned, proved by examples, tested to the bar of the system's forms (D-132) — then proposed as a separate companion part, a display profile, once it proves itself; the standard leaves display out on purpose (`00-principles.md` §2).

### Identity across organisations

*(D-17)*

- **Every organisation keeps its own record of a person.** A person recorded in two organisations has two entities with two identifiers, as the standard states today (`form/01` §8, question 2). This causes no conflict: each organisation is responsible only for its own records, as in ordinary systems.
- **Within one organisation**, one person is one entity, whatever their roles; roles are references from other entities, each with its own start and end time (`form/04` §2.5, CONCEPT-13).
- **Linking the same person across organisations** (a "same as" fact, and who may state it) is **left out of v1 as a choice of scope**, not because the standard lacks it (D-74, D-75): ordinary systems do not link them either. The standard plans it for v0.2 ([ROADMAP](../../uniti-standard/ROADMAP.md) §2), and the system may extend here later. A digital identity shared across organisations is far off and not part of v1.

### Reactions

*(D-16)* Reactions are designed and proven in v1 first; their details are in the reaction component ([C5](3-components/c5-reactions-and-clock.md)). Only after they are proven is their form proposed to the standard, for v0.2.

### Component declarations

*(D-10)*

- Every component of v1 and its code is declared, so that a graph of the system can be derived from the declarations.
- **Every component also declares the content addresses it relies on** (D-84), so that the code's dependence on content is visible, as small as possible, and checked when a base module is frozen ([C2](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)).
- The interface that shows and works with that graph (combining code hosting, boards, discussion) belongs to Community OS.
- *D-323 – D-325:* **one component is one folder of crates with one door crate; one manifest per component; a checker in CI from stage 1.** Community OS derives its map from the sources, not from v1's kernel or doors — the repository (manifests and code), Git hosting, CI, and its own workspaces. See [§6, component manifests](6-implementation.md#component-manifests).

### Components

*(D-20)* The full map. Checked in a [paper test](../appendix/component-map-paper-test.md) of eight cases: no component is missing, none is unused. *Not chosen:* a lean map with the read gate inside the read path — the read gate's rules have no form in the standard. The change tracker (C9) is withdrawn and its duty joined C3: it owned nothing of its own, and a count of users is not a duty (D-109, [C3](3-components/c3-evaluator.md#knowing-what-changed)).

| ID | Component | Responsibility | Also owns |
|---|---|---|---|
| C1 | Kernel | The record of an organisation's testimony: facts and actions with two times, only ever added (D-32) | Its rejection records, kept apart from the facts; the attachment store (D-34); the kinds of kernel and their life cycle (D-40, D-41) |
| C2 | Model store | Holds the graph — the model of how the organisation works (D-50): the store of frozen module versions, the one compiler, the compiled models in memory, and the doors (D-60) | Compiles any module set, a draft included, but never stores a draft (D-60) |
| C3 | Evaluator | Computes values and constraints at (*T*, *R*), with traces; **the one place where formulas run**, for reading, judging, reacting, and anticipating (D-100); **knows when results change**, as time passes and as knowledge grows — following the order of actions, keeping the conditions of reactions as timelines (D-109) | Projections: builds, stores, refreshes, and drops them, including a bulk mode |
| C4 | Write gate | The one path for facts: checks every action in order and records it, or its rejection | The proof of approval (D-21); repeated request keys (D-28); checking that an action's attachments exist (D-34); filling in identifiers, order number, recorded time, and version used, and every rule of fact form (D-43, D-44); checks references from other entities when a type is corrected (D-56) |
| C5 | Reactions and clock | Holds the clock and decides what fires, from the changes of conditions that C3 reports (D-109) — **decides that something must happen; the write gate decides whether it may** (D-187) | Remembers how far it has run, moved forward only past what is decided and recorded (D-187); a simulated clock per scenario |
| C6 | Doors in (API and MCP) | Generated from the graph: input, import, reads; **the one way in for every message from outside**, answers to our own calls included (D-110) | Serving the model to agents; the whole schema of the API and MCP per module set, while which part each reader sees is C12's (D-110); no display or visualisation (D-07) — the display is C13's and C14's (D-250) |
| C7 | Identity | Authentication; maps a session to the client and the person (D-12); **keeps the credentials between the organisation and every party outside it, both ways** (D-172) | The list of organisations and routing to the right kernel; the vault for secrets (D-27); secrets kept per kind of kernel (D-57); the vault and the login map move with a relocation and go with a destruction (D-58) |
| C8 | *Withdrawn* | No agent runtime in v1 (D-08). The ID is not reused | |
| C9 | *Withdrawn* | The change tracker: its duty is C3's (D-109). The ID is not reused | |
| C10 | Module lifecycle | Draft → freezing → installation (D-23); owns the draft workspace and the freeze gate, the one judge (D-60) | The install plan for chained versions; the behaviour-change report and the list of outgoing effects shown before installing; writing the kernel's register of the number of values (D-46); judging packages from any source before they enter a local store, and planning the birth's installation (D-163) |
| C11 | Doors out | Delivers outgoing effects: calls to outside systems, waking an agent, e-mail — **only delivers** content released by C12 (D-110) | Fills the fields of the mapping (D-27); retries; never sends twice: the same decision is never delivered twice where its recipient cannot tell, an outcome not known recorded as "outcome unknown" unless the mapping is marked safe to send again (D-208); **every call the system makes to the outside** (D-208); refuses every effect from a scenario; uses only secrets registered for its kernel's kind (D-57) |
| C12 | Read gate | Enforces who may read what, at every door — **decides every release of meaning out, to any reader** (D-110) | Filters traces; the narrowest rights for agents (D-25); alone calls the evaluator for meaning out (D-107); the content of outgoing messages, with the recipient as reader; which part of the schema each reader sees; files and rejection records; an export, with the organisation as reader (D-110); the record of releases of personal values (D-179) |
| C13 | Presentation | *(D-250)* **Gives meaning its form for people:** composes a view for one reader at (*T*, *R*) from the generated base, view modules, and preferences, and produces documents issued and views for MCP Apps (D-249) | The generated base; the rules of page patterns and locked signals; the file of a document issued, frozen with its fingerprint. Its content comes released by C12, never from C3 directly (D-107) |
| C14 | Web shell | *(D-250)* **Shows pages to people in the browser**, through the doors only (I-B5) | The vocabulary of components and the locked style — the design system; a person's preferences of accessibility applied. Served by the core (D-246) |

**Boundary review.** Every component passes three tests: (1) it owns something no other component owns — data, knowledge, or a decision; (2) its role can be said in one sentence without "and"; (3) if it were removed, another component would be forced outside its role. **C13 and C14 pass the same tests** (D-250): each owns something — C13 the generated base and the file of a document issued, C14 the design system; each role is one sentence; without C13 the doors would have to compose pages, outside their role (D-110), and **the server part is needed with no browser at all** — documents issued and MCP Apps are made on the server, where the fingerprint is computed; without C14 no client would carry the locked style. **Documents add no component** (D-248); their place on the main paths is paths 7 and 8.

| Group | Component | Its role in one sentence |
|---|---|---|
| Two places of content | C1 Kernel | Records what happened |
| | C2 Model store | Holds what it means |
| Three judges | C4 Write gate | The one way in for facts |
| | C10 Module lifecycle | The one way in for changes to the model |
| | C12 Read gate | The one way out for meaning |
| One thinker | C3 Evaluator | The one place where meaning is computed from facts |
| Time and action | C5 Reactions and clock | Decides what happens, and when |
| | C11 Doors out | Delivers decisions outside, never twice where the recipient cannot tell (D-208) |
| The edge | C6 Doors in | Opens the system to outside parties |
| | C7 Identity | Keeps the credentials between the organisation and every party outside it — recognising who comes (D-172) |
| Presentation (D-250) | C13 Presentation | Gives meaning its form for people |
| | C14 Web shell | Shows it to people in the browser |

- **Settled by the review:** outgoing messages pass the read gate, and "does the condition still hold" is meaning out — the paths restated as crossings and triggers (D-110); "now" is read from one clock per kernel, held by C5 (D-188, [C5](3-components/c5-reactions-and-clock.md#the-clock-and-now)); the vault stays in C7, since checking incoming signatures needs it too (D-172, [C7](3-components/c7-identity.md#the-vault)).
- **Kept:** C6 and C11 as two components — a request waited for, and sending once with retries, fail in different ways (D-208); the set resolver in C10, which installs versions; the evaluator, the largest, one role with three parts inside (D-109). Between C10 and C2: C2 stores and compiles; C10 judges the model coming in (D-110).
- **One module traced end to end** (a billing module: drafting, freezing, installing, the doors formed, daily use, late knowledge, an agent woken): every step has one owner, and the graph runs deterministically. The gaps it found are decided in the components — [C5](3-components/c5-reactions-and-clock.md), [C10](3-components/c10-module-lifecycle.md); the stability of the API across versions in [C6](3-components/c6-doors-in.md#the-shape-of-the-doors) (D-195); making sure a message comes from its sender in [C7](3-components/c7-identity.md#agents-and-outside-systems), point 4.

### Approval

*(D-21)*

- **Who may approve what is content**, written as constraints in modules (`form/06` §2.12).
- **Whether the person really approved is a system mechanism in the write gate.** A named approver is accepted only if an approval **recorded by that person, from their own login**, covers the action.
- Three forms, one mechanism:

| Form | How |
|---|---|
| At once | The approver confirms from their own login: **a proposal approved at once**, the same path as "later" (D-94) |
| Later | The actor records a **proposal** (a fact). The approver approves it. The action is then recorded **exactly as proposed**; it cannot be changed after approval |
| In advance | The approver records an approval with limits, for example an amount, a list of suppliers, an end date. The gate checks that it exists, was recorded by that person, and that the action stays within its limits — kinds of limit from **one fixed list, shared with workflows**, since a rule cannot read which approval an action uses (D-94) |

- **An advance approval covers the change of a setting only if it names that setting explicitly** — closed unless opened (D-79, [C2](3-components/c2-model-store/06-settings.md#the-marker-for-settings)).
- Approvals and proposals live in **one shared base module** that every organisation uses; the gate depends on its form. It is one of the base modules installed by the birth action ([C1](3-components/c1-kernel/03-content.md#relation-to-the-model), D-46).
- Candidate for the standard: approval as a recorded act, not only a name (CF-07).

### Outgoing effects and outside systems

*(D-22)* **Every outgoing effect is recorded as facts:**

- Two facts per effect: (1) the decision to send, recorded together with the reaction that fired; (2) the final result — sent, failed after giving up, the answer from outside, or **outcome unknown**, when a call may or may not have arrived and the mapping is not marked safe to send again (D-208, [C11](3-components/c11-doors-out.md#concept-and-boundaries)). Retries are not facts; they stay in a technical log.
- Only effects that really leave the system. A notice inside an application is a computed value, not an effect.
- **The identity of the decision fact is the unique key for sending**, so an effect is never sent twice where its recipient cannot tell (D-208).
- **The message body is not stored.** It can be produced again from the facts, the module version, and the times. Therefore templates must be content in modules. *D-211:* the result carries **a fingerprint of the message as it left**, made with a key of the kernel's own, so that a body produced again can be proved the same ([C11](3-components/c11-doors-out.md#delivering-once)).
- Answers from outside become ordinary facts.

*(D-27)* **Channels and mappings:**

| | What | Where |
|---|---|---|
| Channel | How to talk: HTTP in both directions, e-mail | Mechanism (C6, C11) |
| Mapping | Which data goes to which field, and back | Content in a module |

- **Outgoing:** a message is a computed value, written with ordinary computed properties. No new transformation language. Its content is released by C12 with the recipient as reader; C11 only delivers (D-110, [main path 6](#main-paths)).
- **Incoming:** a mapping names which field of an incoming message becomes which property of an action. Every incoming message, an answer to our own call included, comes in through C6 (D-110). The action goes through the write gate as usual; a message no mapping fits is answered "received" and records nothing; an action the write gate rejects is answered "received" too, and the rejection is told to the module's responsible person (D-197, [C6](3-components/c6-doors-in.md#messages-from-outside)). The source of the action names the outside system and its message number.
- The only new form is the mapping itself: field ↔ property. **Its form is decided in [C2](3-components/c2-model-store/08-mappings.md#mappings)** (D-81): outgoing and incoming mappings, six fixed changes on the way in, "find or create" among them (D-89), repeating parts in kinds of action, the outside system as actor with the installer's advance approval.
- **Secrets** (passwords, API keys for outside systems) are kept in a vault held by C7, used by C11. Content names a secret, never holds it. *D-177:* entered only on the confirmation page and never shown again; also used by C7 to check incoming signatures ([C7](3-components/c7-identity.md#the-vault)).
- **v1 core:** HTTP both ways and e-mail; the mapping form; the vault. *D-209:* e-mail through SMTP to a sending service the organisation chooses; ways of proving who calls from a closed list; addresses inside the server's own network refused unless the operator opens them ([C11](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call)). First uses: waking an agent, and Uniti to Uniti. *D-177:* only secrets that are entered; connections by OAuth outward come with the showcase modules.
- **Showcase modules after the core is stable,** for a global audience of enterprises and developers: payments (Stripe), spreadsheets (Google Sheets), chat notices (Slack). Built as modules on the general channels, ideally by a non-programmer with an agent in Community OS. If one needs code beyond the channels, the channels or the mapping form are not enough. Availability of test modes is checked when they are chosen.
- Routine messages are sent by the system. Messages that need judgement may be drafted by an agent as a proposal, and after approval are still sent through C11.

### Module lifecycle

*(D-23)*

| Stage | Owner | Rule |
|---|---|---|
| **Draft** | C10 (C2 compiles it, D-60) | Freely editable; not a fact; not referred to by other content (CHANGE-4); several at once, each naming its base; owned by the module's owner account; its authors recorded at freezing ([C10](3-components/c10-module-lifecycle.md#the-draft-workspace), D-164) |
| **Freezing** | C10 | Needs proof (examples pass) and a person; the result never changes (CHANGE-1) and records who froze it (CHANGE-3). A matter for the module's **owner** (ADDRESS-6, D-164, D-169) |
| **Installation** | C10, C4 | An event of the organisation that uses the module, recorded as a **fact in its kernel**, in the same order as all other actions; the actor is the person who installs |

Installation in three phases:

| Phase | What happens | Holds up other actions? |
|---|---|---|
| Preparation | New projections and kept values, the compiled model with its dependency index, and API built beside the old ones (D-109) | No |
| Cut | One fact "version 4 installed" enters the order. Actions before it use the old version, after it the new | A moment |
| Clean-up | Old projections dropped; reactions take a baseline | No |

- **The person who installs a version gives the advance approval for every effect of the reactions in that version**, while it is installed. *(D-167)* Per module version: a module not changed by an installation keeps the approval of the person who installed its version; installing only from a door a person uses directly, freezing the application and installing it one confirmation ([C10](3-components/c10-module-lifecycle.md#installing)). Before installing, the system **must** show the behaviour-change report and the list of all outgoing effects the version can send, with reactions that record facts automatically and incoming mappings shown apart (D-80, D-81) (the standard only says SHOULD, PROOF-23).
- **Freezing refuses a module whose properties do not each state whether their value is personal data** (CONCEPT-20), so that personal values can be protected later ([C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), D-42). A package frozen at another home is not judged again; a property with no mark in it is treated as personal ([C10](3-components/c10-module-lifecycle.md#freezing), D-165).
- **Chained installs:** C10 computes the install plan — every version that must change with it. If a module of another author has no matching version yet, the install is refused, naming that module (`form/07` §2.5, CHANGE-16), and the plan shows the newest set that can be installed now (D-167).
- Recording installations as facts with two times answers which rules applied at a past time, as known then: an open question of the standard (`form/06` §8, question 8). The PoC did the same (`PoC/README.md` §1.4). Candidate: CF-08.

*(D-24)* **Mechanism now, governance later.**

- Decided now: the three stages; drafts are not facts; frozen versions never change; installation is a fact; freezing and installing by a person, with proof of approval; one version per module per organisation (CHANGE-16); **the lifecycle works the same wherever it runs** — in Community OS or in an organisation's own environment.
- Postponed until the system runs: where a module or an application should be made; who may publish to the community and how it is reviewed (the mechanism: D-168); who keeps the shared vocabulary; mentors' holds, stakes, and revenue sharing; privacy of an organisation's applications. These rules can later be written as modules, for example in Community OS's own kernel.
- Conditions that keep the postponement safe: (1) no single place of authoring is assumed; (2) owner names are registered, so that two organisations cannot clash when they share modules — by a signed certificate of name, checked at founding (D-39, D-312; ADDRESS-5 leaves registration to the standard's v0.2); (3) a complete record from day one of who drafted, froze, installed, and derived what.

*(D-39)* **Community OS and organisations around modules.**

| What | Happens in | Recorded in |
|---|---|---|
| Owning a module | Community OS. The owner is **who made it and uploaded it** — mostly community members and contributors | Community OS's kernel |
| Downloading or updating a module | Community OS, with the **organisation account** | Community OS's kernel; actor: the organisation account |
| **Installing** a version | Inside the organisation | The organisation's kernel; actor: the person (D-23) |
| What Community OS knows about an organisation | Only what the account does in Community OS | Community OS's kernel |

- **Downloading is not installing.** Community OS does not learn whether or when a module is installed.
- **Owner names are registered:** members for the modules they make, an organisation account for its private modules. So owner names are unique across the ecosystem (ADDRESS-5). **A name is registered by a signed certificate of name**, checked at founding (D-312) — see [Community OS's place and owner names](#community-oss-place-and-owner-names) below. In v1 an organisation is founded by v1's own door, run by the operator (D-295).
- **Organisations are mainly users of finished modules.** Adjusting a module, from most to least recommended:

| Level | Example | Own module needed? |
|---|---|---|
| **Settings as facts** | "Approval limit 100 million", "main warehouse Surabaya" | No: the module offers properties for its settings; the organisation records their values as facts, with history and two times |
| An added choice | "VIP" in an open choice list | Yes, a small one |
| An added rule | A constraint of the organisation | Yes, a small one |
| A whole module of its own | A process that does not exist | Yes — not recommended: isolated, may not fit community modules, and must be frozen again whenever the modules it uses move on |

- **A guideline for contributors:** a community module should be adjustable through settings as facts, so that organisations rarely need private modules.
- **The application** — which modules and which versions are used together — is the one private module every organisation normally has. It only assembles and adds no meaning: it holds only what changes no computed result — its modules and versions, examples as acceptance tests, read rules (D-87) —, so it carries no risk of not fitting; the birth package is the first application, and every application installed holds every module of the configuration layer. It is owned by the organisation account and may be assembled in Community OS or in the organisation's environment.
- For a need that is not met, the recommended path is to ask for or fund a community module, or to contribute a private one; the detail is governance (D-24).

- **Changing someone else's module** is not possible: only the owner creates addresses under its name (ADDRESS-6). An organisation either **extends** it in its own module (constraints, open choices, contributions, bridges) and keeps receiving new versions, or **copies** it under its own name and no longer receives them.

#### Community OS's place and owner names

*(D-311)* **Community OS is a registry and a home, not a parent.**

| | |
|---|---|
| **What Community OS is to organisations** | **The registry of owner names** and **the home of community modules**. It is not a parent with authority over organisations: it sees only the account (D-38), never enters a kernel, and an organisation runs without it |
| **Where an organisation is born** | By v1's door "found an organisation", in its own installation (D-295). In the installation hosted by Uniti, Community OS may be the front door of signing up — *D-318:* **not in v1**, open sign-up coming after the milestone, so the bridge from it to the operator's door is not designed now ([§6](6-implementation.md#the-frame-of-implementation)) |
| **The organisation Uniti** | Born first — Community OS is a set of modules in its kernel (D-247), so it cannot be the place of Uniti's own birth. **It differs only in trust:** its owner name `uniti` is reserved by the standard (ADDRESS-7), and the keys of [§5](5-technology.md#specification). **No path of code of its own**; its work runs on the mechanisms of any organisation |
| *Not chosen* | Community OS as a parent: every organisation born and registered through it, an installation of its own included — every installation then depends on Community OS at birth, and no organisation could be born before it, Uniti included (D-38, D-295) |

*(D-312)* **An owner name is unique by a signed certificate of name.** *Why:* an owner name enters every address of its modules, and an address once frozen never changes (ADDRESS-8); every organisation normally has its own application, a private module under its name (D-39, D-87), and installing it is a fact (D-24) — so **a name is fixed from the first private module**, long before any module leaves, and a clash found then could never be mended. The standard asks names to be unique and leaves their registration to its v0.2 (ADDRESS-5; [decision 0048](../../uniti-standard/decisions/0048-ownership-to-v02.md)): the system fills the hole.

| # | Rule |
|---|---|
| 1 | **The door "found an organisation" asks for a certificate of name** from the registry, **signed, and checked offline** by the keys every installation already trusts (D-303, D-307). One rule for every installation. Afterwards the kernel never needs the registry while it runs (D-38) |
| 2 | **One namespace** for organisations and for members who make modules |
| 3 | **The registry by phase.** The preview: none needed, its data may be reset. Production before Community OS is live: the installation hosted by Uniti, the only one founding real organisations — its list of organisations is the registry. Once Community OS is live: Community OS, **the list carried over** as its first entries |
| 4 | **An organisation founded unregistered**, for trying v1 on a laptop or a server of one's own with no connection: marked "unregistered"; **its modules never leave its installation** — no publishing, no package out, no draft sent home — and **it cannot relocate to another installation**. So a clash stays impossible |
| 5 | *D-313:* **the certificate of name also names the organisation's public key**, so its private modules are checked offline through the chain root → key of names → the organisation's key ([§4](4-cross-cutting.md#the-authenticity-of-module-packages)); *D-314:* who holds the key of names ([§5](5-technology.md#specification)) |
| *Not chosen* | A name local first, registered only when a module leaves — simplest now, but a clash found then could never be mended; a name carrying its installation — against the form of an address (`form/02` §2.4), long, and changed by a relocation |

*(D-316)* Following from D-311, D-312, D-303, and D-307:

1. **The kernel of Uniti is founded with its certificate already in the preview**, since it moves to production by relocation ([explore: running](../explore/running.md#the-plan)), which an unregistered organisation cannot do. So the key that signs names exists from its birth.
2. **An unregistered organisation becomes registered** when a certificate is issued for its own name, if the name is still free; otherwise it stays unregistered.
3. **The key that signs names is a working key with a purpose of its own, "owner names"**, certified by the root ([§5](5-technology.md#specification)).

*Left to governance* ([`ecosystem.md`](../ecosystem.md)), not decided here: disputes over a name — someone registering the name of another's brand.

*(D-66)* **The Studio as a meta module.** The rules and procedures for making, fixing, and evaluating modules are **content in a module** — a base module of the birth package's capability layer (D-54) — used mainly by agents through MCP and the API, and by people through the shell (D-246). *D-204:* the Studio's agent is an ordinary agent workflow of the Studio module, building only through draft operations ([C6](3-components/c6-doors-in.md#building-through-the-studio)). **The lifecycle does not change:** the Studio only uses it. Fewer components follow, since more of the system's own logic lives in the graph (I-B1, I-S4).

- **A floor that never depends on content.** The mechanism of the lifecycle — the closed steps and the one judge — is code and always works without the Studio module, so a broken Studio version can always be replaced through the floor (as "always at least one administrator" guards against lock-out, D-54).
- **Rules that refuse freezing** live in the configuration layer (mandatory quality rules), so that removing the Studio never removes them; the Studio keeps advice, its workflow, and health measures (D-86). *(D-166)* Health is read against one installed set and never refuses; the correctness of numbers comes only from examples; an expected result written by an agent alone refuses freezing ([C10 Quality](3-components/c10-module-lifecycle.md#quality)).
- **One judge still.** Checks the Studio adds are run by the same judge, never by a second checker (D-52). How such checks are written: the meta view (D-73).
- **Kept tightly:** controlled mainly by Fareza; standard in character, needing few changes. If it cannot be made to fit the rules of other modules, it may be treated differently — every such difference named openly as an exception (D-356).
- **Read rules** likewise live in modules; the read and write gates enforce them (D-25).

### Read permissions

*(D-25)*

- **Everything readable has its own read rule.** A computed value has a rule apart from its inputs, so a summary can be open while its details are closed.
- **Traces are shown only as far as the reader may read.** A hidden part is marked "exists, but closed to you", never silently dropped.
- History, rejection records, and scenarios follow the rules of the facts inside them. **A scenario inherits its creator's read permissions.**
- The system enforces the rules exactly; it does **not** promise to prevent every inference. Module authors design what is readable by whom.
- **A read rule is a new form of content:** a yes/no rule in the standard's rule language that can refer to the reader. Proven in v1 first, then proposed to the standard, like reactions (CF-06). **Its form is decided in [C2](3-components/c2-model-store/09-read-rules.md#read-rules)** (D-82): the reader and the time of the question; one rule per concept, personal properties named; three layers, only the organisation may close; rights judged when reading.
- **Closed unless opened.** Every module brings its own default read rules, so that installing it gives a sensible division of access. Properties marked as personal data (CONCEPT-20) stay closed unless opened explicitly.
- **An agent reads with the narrowest rights** of the party it acts for and the limits of its workflow module: with no workflow, never the values of personal properties; a woken agent by its workflow alone (D-180, [C12](3-components/c12-read-gate.md#who-reads)).
- **Every reader, every way out** (D-110): the read gate judges meaning going out to people, agents, outside systems, the recipients of messages, and the organisation itself for an export (I-B4, [main paths](#main-paths)).
- C12 never reuses a result filtered for one reader for another reader.
- **The model itself** is read under the same rules, through the meta view (D-82): by default community modules are open to everyone, private modules open to the organisation's members and closed to outside parties; the organisation may close parts, such as a price formula.
- *Assumption:* row-level rules over large reports may be slow; measured at implementation. *D-185:* how it is kept fast, and where it is measured — [C12](3-components/c12-read-gate.md#speed).

### Smaller boundary decisions

*(D-28)*

- **Repeated requests in:** every write request carries a unique key from the sender — one key per action, unique per actor, the same key with other content an error at the door (D-97, [C4](3-components/c4-write-gate.md#order-and-actions-at-the-same-time)). When the same key comes again, the write gate returns the first result instead of an error, so retrying is always safe. The key is kept with the action. Between organisations the key is the identity of the decision fact (D-22).
- **Rejection records** are kept by every kernel apart from its facts (D-40), only ever added to, never read with the facts (CALC-43). Their personal data can be redacted in v1 (D-55); their personal values are destroyed by the system after a setting of the organisation, default 1 year, the frame kept (D-229, [§4](4-cross-cutting.md#how-long-things-are-kept)) — the standard leaves how long they are kept open (`form/06` §8, question 9).
- **Projections** are owned by C3, which also knows what to refresh (D-109). Each projection names its *R* (CALC-45, CALC-47) and can be dropped at any time. Read permissions are applied when reading. C3 chooses between a projection and the facts; the reader never does, and nothing reads the kernel directly (D-118).
- **Chained installs** are planned by C10 (D-23).
- **Simulated clock:** C5 keeps a clock of its own for every scenario. Every "now" in a kernel, the recorded time included, is read from its one clock; a scenario's clock is the real clock plus a shift that only grows (D-188, [C5](3-components/c5-reactions-and-clock.md#the-clock-and-now)).

### Migration

*(D-29)*

- **The steps of a migration are an assumption, not a decision** (D-53): rehearse in a test kernel; migrate before real use; if real use must go on, import in time-ordered batches while real writing pauses for each batch ([paper test](../appendix/kernel-graph-paper-test.md) case 9). *Hypothesis, to be measured* (D-117): **imports and real writing run together** — for a large insurer a pause would stop claims for a weekend at every wave; collisions are handled by "still valid?" and checking again; kept values not read by rules, and the cards, are built at the end ([C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), path 5). Tested in implementation (D-155, [§6](6-implementation.md#testing), stage 3).
- **Migration is a procedure, not a component.** It uses what exists: incoming mappings (D-27), request keys (D-28), bulk mode for projections (D-20), installing a loose version of the rules before a strict one (`form/06` §2.12 step 4), and installing modules with reactions after the import. The procedure can be written as a workflow module run by an agent with a person's approval.
- **Imports are ordered by valid time.** An action into the past re-checks all later times (`form/06` §2.12 step 2).
- **A limit explained openly to users:** what was known before the migration cannot be read at its original times; everything is recorded on the import date. The old system's recorded time may be kept as an ordinary property.
- **Speed is a measurable target**, not a guess: the targets of [§6](6-implementation.md#targets-and-failure-criteria) (D-115, D-155). The standard asks for the result of checking actions one at a time, in order; an implementation may check unrelated actions in parallel if the result is exactly the same (`form/06` §2.12; CALC-19).

### Main paths

*(D-30, D-110)* **Every activity of the system is one trigger followed by one or more crossings of its boundary.** The paths are derived from them; a module only fills them with content. *Why:* paths described one by one, each patched by later decisions, forbid no side way — such as the doors out calling the evaluator and judging read rules on their own.

**The boundary.** Inside: the kernel, the graph, and the mechanisms. Outside: people, agents, outside systems, operators.

**Three crossings, each with one judge** — a closed list:

| Crossing | Judge | Covers |
|---|---|---|
| **Facts in** | Write gate (C4) | Actions of people, agents, and outside systems; imports; a reaction's own actions; the cut of an installation (I-B2) |
| **The model in** | Module lifecycle (C10) | Drafts, freezing, installing — the birth's included; packages from any source entering a local store (I-B2, D-163) |
| **Meaning out** | Read gate (C12) | Values and traces; reasons of rejection and error messages; the model read through the meta view; the schema of the doors per reader; files; rejection records; the content of outgoing messages; an export (I-B4); *D-186:* the confirmation page, the impact report, "does the condition still hold", "valid until …", examples run — the closed list in [C12](3-components/c12-read-gate.md#concept-and-boundaries) |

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
| 3 | **Doors carry; they never judge meaning.** C6 and C11 carry and change shape — protocols, mappings, delivery never twice where the recipient cannot tell (D-208). A door may refuse for a **mechanism** — no login, a rate limit, a size, an effect from a scenario — **never for meaning** |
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
| A file uploaded before its action | A waiting room, not yet testimony; an orphan file is removed ([C1](3-components/c1-kernel/01-concept.md), D-34) — *D-196:* after 24 hours, attached only by its uploader ([C6](3-components/c6-doors-in.md#writing-in)); limits of size and rate at the door |
| Technical logs for operators | *D-238:* one structured line per event, faults of the system among them ([§4](4-cross-cutting.md#what-the-operator-sees)). Not meaning; they hold no personal values — *D-230:* except the address of origin, removed after 30 days ([§4](4-cross-cutting.md#the-address-of-origin)). *D-229:* removed whole after a setting of the installation, default 90 days ([§4](4-cross-cutting.md#how-long-things-are-kept)). *D-220:* administrators see their summaries, recorded as facts over a threshold — not the logs ([§4](4-cross-cutting.md#watching-attacks)) |
| The record of releases of personal values | Kept by the read gate, not testimony: who was given which personal value, and when; *D-228:* kept at the person's erasure, holding no value ([§4](4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)) ([C12](3-components/c12-read-gate.md#concept-and-boundaries), D-179) |
| Relocation and backups | Move records that exist; no new content |
| Publishing a module to Community OS | **Not a crossing of its own** — a person's decision on the sending side, and the model in at Community OS, judged by its C10 (D-168, [C10](3-components/c10-module-lifecycle.md#modules-in-and-out)) |

**The paths, derived:**

| # | Path | Trigger → crossings |
|---|---|---|
| 1 | Write | A request from outside → facts in |
| 2 | Read | A request from outside → meaning out |
| 3 | Reaction | Knowledge grows or time passes → facts in (the decision, or facts recorded automatically) |
| 4 | An agent's request | **Not a path of its own:** paths 1 and 2 with the agent's identity; waking an agent is path 6 |
| 5 | Installing a version | A request from outside → the model in → facts in (the cut) |
| 6 | **Effect out** (D-110) | Goes on from path 3, or from the approval of a proposal (a request from outside): a fact of decision → meaning out to its recipient, released by C12 → C11 delivers → an answer comes back through C6 as facts in |
| 7 | **Show a page** (D-252) | A request from outside → meaning out, composed by C13 as the reader |
| 8 | **Issue a document** (D-252) | A request from outside, or path 3 → facts in (the decision "issue") → meaning out at its position, released by C12 → facts in (the file attached) |

Every step names its component. *(D-157)* The paths are tested on paper across the components: [the paper test across the main paths](../appendix/main-paths-paper-test.md).

**1. Write**

| # | Component | What happens |
|---|---|---|
| 1 | C6 | A request comes in with a unique key |
| 2 | C7 | The actor is taken from the login; the client and the person are recognised |
| 3 | C4 | A key seen before returns the first result |
| 4 | C4 | Takes the frame; checks the form of the facts, the fences, and the structure against the model (D-93) |
| 5 | C3 | Decides which constraints, entities, and times the action touches (D-109) |
| 6 | C3 | Evaluates every constraint before and after the action |
| 7 | C4 | Checks the proof of approval (D-21) |
| 8 | C4, C1 | The action takes its place in the order and **its recorded time**; checked again if an action before it touched what it read (D-97), asked of C3 (D-109); C1 stores all facts at once, or the rejection record |
| 9 | C3 | Follows the kernel's stream: updates kept values and the timelines of the conditions of reactions (D-109) |
| 10 | C6 | Answers: accepted, or rejected with its reasons, filtered by C12 (D-98) — its door 4 ([C12](3-components/c12-read-gate.md#its-doors)) |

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

- **The read gate filters the output.** A summary may be open while its details are closed (D-25), so the evaluator reads everything and is fully trusted. *Except free questions* (D-100): C12 judges a free question before it is computed, and it reads only details the asker may read. C12 alone calls the evaluator for every reader outside (D-107, D-110), and judges in two layers, before computing and, before anything is released, on what was really read. The filter also covers error messages and the reasons of results that are not computable, because both may name a closed value.
- **The schema of the API and MCP is meaning out too** (D-110): C6 builds the whole schema per module set (I-B3); C12 decides which part each reader sees, so that an agent sees only the tools and fields it may read (D-82).
- **Files and rejection records** are fetched from the kernel by C12 and released by it (D-110): a file whole, by the read rules of the facts that refer to it (D-34); a rejection record filtered, as the answer to a writer (D-98).

**3. Reaction**

| # | Component | What happens |
|---|---|---|
| 1 | C3 | Keeps every condition as a timeline: an action changes it; time only reaches its points (D-109) |
| 2 | C5 | Asks C3 for the changes of conditions since the position and tick it reached — in order, with their cause — and decides what fires: from anything not yes to yes, armed again only when no (D-109, D-189; [C5](3-components/c5-reactions-and-clock.md)) |
| 3 | C4 | The reaction records **its own action**: the decision to send, or facts recorded automatically. Actor: **the system**, one entity per kernel, with the reaction named as basis of authority (D-94); approver: the installer of the version (D-23) |

A decision to send goes on as path 6 (D-110).

- **Reactions run after the action that set them off is stored, and the writer does not wait for them.** State (stock, balances, status) is a computed value and is right at once; reactions are only for what must happen.
- **If a reaction's own action is rejected**, the rejection is recorded as usual and the responsible person is told (D-26). The reaction does not retry, because the result would be the same. *D-190:* the responsible person is the module's for its reactions, or the workflow's; told on their list of things to handle; the action's valid time is when the condition became yes ([C5](3-components/c5-reactions-and-clock.md#a-reactions-own-action)).

**4. An agent's request** — not a path of its own (D-110): an agent uses paths 1 and 2 with its own identity.

- *Used by a person:* the agent comes in through MCP (C6); C7 recognises the agent and the person; it reads with the narrowest rights (C12); it writes through C4 as actor, on behalf of that person. An approval is given by the person from a door they use directly, never through the agent (D-26).
- *Woken by a reaction:* the reaction records the decision (one task); by path 6, C11 calls the agent platform carrying **only the task and the one-time permission, no business data** (D-110); the agent comes in through MCP with it and may do only what its workflow module states; every action names the task.
- **An approved proposal is recorded by the write gate automatically when the approval comes in**, with the proposer as actor and the approver as approver. All constraints are checked at that moment. If it is rejected (for example the stock is gone), the proposer and the approver are told; the proposal is then ended, and trying again is a new proposal (D-94).
- **"Does the condition still hold"**, shown when a proposal is read (D-85), is meaning out: C12 asks C3 for it on path 2 (D-110).

**5. Installing a version**

Preparation (C10, C3, C6) → the cut, one fact in the order of C4 → clean-up (C3, C5). See [Module lifecycle](#module-lifecycle) (D-23).

**6. Effect out** *(D-110)*

| # | Component | What happens |
|---|---|---|
| 1 | C4 | A decision to send is recorded — by a reaction (path 3), or as an approved proposal for a message that needs judgement (D-27) |
| 2 | C11, C12 | For the decision, C11 asks C12 twice — *D-354:* the recipient and address (door 10), then the content (door 11) ([C12](3-components/c12-read-gate.md#its-doors)). C12 asks C3 for the content and the recipient, **computed at the position of the decision** as a frozen rule — never cut (D-102, D-107) — and judges it **with the recipient as reader** ([C2 read rules](3-components/c2-model-store/09-read-rules.md#read-rules), point 5). A part closed to the recipient: **nothing is released** |
| 3 | C11 | Fills the fields of the mapping; sends never twice where the recipient cannot tell (D-208), the identity of the decision fact as key (D-22); retries; refuses an effect from a scenario; uses only secrets registered for its kernel's kind (D-57) |
| 4 | C4 | The result is recorded: **sent**; **failed after giving up**; **failed, a destination refused** (D-215); **outcome unknown** (D-208); **closed, since a part is closed to its recipient** (D-226); or **not sent** — since a field is not computable, or there is no address (D-210), cancelled at the ceiling, or a test kernel's address not on its list (D-213), the first reason met, in a fixed order (D-215, [C11, the outgoing mapping](3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)) — and then the responsible person is told (D-26) |
| 5 | C6 | An answer from outside comes in as every message from outside does, through an incoming mapping, and goes to C4 as facts in (D-27, D-81) |

- **The content of a message has two natures:** it is computed as a frozen rule that acts — never cut, at the position of the decision, so that it can be produced again exactly (D-107) — and released by the read gate like any meaning out. C12 calls the evaluator for it; C11 never does.
- *D-298:* **an approved proposal of a business action** — a purchase order — **is sent by a reaction on the fact recorded** (path 3); a decision to send is itself proposed only for a message that needs judgement.
- **An answer to our own call is a message from outside.** Between two Unitis, the effect out of one side is a request from outside on the other: the same path on both sides.

**7. Show a page** *(D-252; widening, rule 5 — the form of a view, D-249)* — the path of reading, in the shape of a page

| # | Component | What happens |
|---|---|---|
| 1 | C6 | A request for a page — the view's address, parameters, (*T*, *R*) — from the web shell or through MCP Apps, to C13's door 1 ([C13](3-components/c13-presentation/01-concept.md#its-doors)) |
| 2 | C7 | The reader is recognised |
| 3 | C13 | Chooses the view — the application's navigation, view modules, the reader's preferences — reading the structure of views from C2 |
| 4 | C12, C3 | Every content is asked **as the reader** — the read gate's door 1 ([C12](3-components/c12-read-gate.md#its-doors)); **a condition for showing is judged as a free question**; closed parts come back "closed to you" |
| 5 | C13 | Composes the page description, the locked signals always in it |
| 6 | C6, C14 | Answers; the channel renders |

**8. Issue a document** *(D-252; widening, rule 5)* — **the decision first, the result after**, as path 6

| # | Component | What happens |
|---|---|---|
| 1 | C4 | The action "issue" is recorded — the view and its version, parameters, the position (*T*, *R*), fields of prose — by a person after a preview (path 7), or by a reaction (path 3) |
| 2 | C13, C12, C3 | *D-354:* C13 reads the action through C3's door 13, as the doors out read a decision to send, and asks C12's door 12 for the content ([C13](3-components/c13-presentation/01-concept.md#its-doors), door 2; [C12](3-components/c12-read-gate.md#its-doors)). The content is computed **at the position of the decision**, as a frozen rule, never cut (D-102, D-107), and released by C12 — *D-273:* **as the recipient**, as for a message out; with none, the issuer; for a reaction with none, its responsible person; a part closed, not issued ([C13](3-components/c13-presentation/07-documents-issued.md#the-action-issue-and-its-reader)) |
| 3 | C13 | Renders the file and computes its fingerprint |
| 4 | C13, C1, C4 | *D-354:* C13 stores the file through C1's door 7 and submits **a fact of result** through C4, which attaches the file to the decision; **the legal copy is the file whose fingerprint is recorded** (D-249). *D-298:* or the result **"not issued"**, naming the parts closed, never their values — as a message out not sent (path 6) |

Writing from the shell is path 1; an approval leads to identity's confirmation page (D-173).

## Open

No open question. The questions of the architecture that belong to components are in their files.

## Notes

### Widening to come

*(D-250)* What the shell, presentation, and documents ask of the components — designed in [C13](3-components/c13-presentation/README.md) (D-252 – D-287); each component's text notes what it took:

| Component | Widening |
|---|---|
| C2 Model store | The forms of a view, of a clause, of formatted text, and a rule's pointer to its clause; the page pattern "a document"; examples and the compiler's checks |
| C1 Kernel | Formatted text as a value kept and redacted |
| C4 Write gate | A refusal pointing to the part of the action at fault; the action "issue" with its frozen file; a pointer to a place in a file on facts extracted — *D-274:* an optional part of a fact — *D-290:* naming the document, checked to exist and be open to the actor ([C13](3-components/c13-presentation/07-documents-issued.md#evidence)) |
| C10 Module lifecycle | View modules — using logic modules, extending and copying, judged at installation, orphaned preferences never lost in silence, removal, draft operations, the preview in the Studio; the clauses changed shown before installing; *D-263:* the review of rules pointing to a changed clause, a stage of freezing; **a door to fetch a module package from its home** (D-247) |
| C7 Identity | Approving several with one confirmation; the official shell a person's own application from birth |
| C6 Doors in | A door that pushes changes to the shell; views delivered through MCP Apps |
| C12 Read gate | A condition for showing judged as a free question; the record of releases at issue |

### The picture — direction stated by Fareza

At the centre is the **graph**: the place where all of an organisation's logic, flows, rules, and permission rules are written. Beneath it is the **kernel**: the memory that records every event and never erases anything. **Agents** reason on top of the graph. People, agents, and other systems come in and go out through **doors (an API and MCP) generated from the graph**. People decide when the graph is built, and the graph decides what needs approval while the system runs.

Six beliefs behind this picture:

1. The standard lets the graph hold the scale and complexity of a real organisation. In the PoC, the graph broke when modules were combined; the form of the standard fixes the causes. → C2
2. The graph is the centre of agent reasoning, and agents must be able to navigate it easily, quickly, and efficiently. → C2, [Agents](#agents)
3. The graph is also the system's logic, packaged as an API and MCP generated from the graph — not the PoC's raw generator and compiler. → C6
4. The kernel keeps its principles; its scale and performance are solved with technology. → C1
5. The graph can state reactions ("when X happens, do Y"), and the system can run them without the kernel knowing what is in the graph. → C5
6. *(D-286)* **One language binds everything: meaning, from the standard.** "Sales" means one thing to people, agents, views, data, and the store. **The graph is the picture of the system**, a network of meaning; **the kernel a store bound by meaning**, its form and technology free; **the core is cold code — it knows the grammar of the standard, never its vocabulary**: what a property or a calculation rule is, never what "sales" is. **Forms and technology may change; meaning stays — the conformance tests are its guard**: the code may be rewritten whole, and while every test passes, meaning has not changed. **The standard is the backbone**, maturing as the system's extensions — made in its style, proved by examples — flow back to it. People and agents see almost the same: **the same meaning; access and form differ on purpose**. → all

### Anatomy map

From the deck *Anatomy of an Intelligent System*:

| Part | In the new system | Components |
|---|---|---|
| **Memory** | The kernel: facts with two times, only ever added | C1 |
| **Reasoning** | The graph: concepts, calculation rules, constraints, reactions | C2, C3, C5 |
| **Nerves** | Language models connecting people and the system; the agent runs outside v1 (D-08) | C6 |
| **Senses** | Doors in: forms, API, MCP, import and migration | C6 |
| **Hands & feet** | Doors out and actions: API, MCP, reactions, agent proposals | C11, C5 |

### Component boundaries and the map of the system

Background to [component declarations](#component-declarations) (D-10, D-323 – D-325), where it is decided:

- The system is made of clear components: one job, one owner, a declared boundary.
- The structure of the code should be turnable into a graph shown in Community OS, so that the map of the system is **derived from the system itself**, not drawn by hand. One practical coding standard for all contributors.
- From *Community OS MVP: Direction and Plan*: the map must be derived from its sources, never drawn by hand. An experiment on the PoC code showed that reading the code alone gives a wrong map; components must **declare** their connections (*component manifest*, *declared doors*), and those declarations must be checked automatically.
