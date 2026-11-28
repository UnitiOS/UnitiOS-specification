# System Design — The First System Built on the Uniti Standard

This directory produces one thing: **the specification and implementation guide** for the first system built on the [Uniti Standard](../uniti-standard/README.md) ([D-01](log.md)). Working rules are in [`CLAUDE.md`](CLAUDE.md).

*Status on 28 Nov 2026: §1 and §2 done. Kernel (C1): parts A–D decided (D-32 – D-48); parts E–F wait for a joint session on storage and speed with the evaluator (D-47, D-49). Graph (C2): part A, the concept (D-50 – D-52); part B, the shape — four layers, compiler, doors (D-60 – D-66); part C, the content, C0–C5 (D-67 – D-77), with paper test A passed (D-78), C6, the marker for settings (D-79), C7, the four new forms (D-80 – D-83), and C8, base modules, the application, and the birth package (D-84 – D-88). Across the system: keep, extend, propose (D-59, D-74, D-75). Paper test B passed (D-89); part C closed with the concrete doors (D-90). The order of work reviewed for the whole system (D-91): the graph paused after part C. Write gate (C4): parts A–G decided (D-92 – D-98) and closed after a blind paper test (D-99). Evaluator (C3): discussion plan agreed; part A, concept, role, and boundaries, decided (D-100); part B, the questions that can be asked, decided (D-101); part C, honest answers, decided (D-102); part D, traces and explanations, decided (D-103); part E, yes/no questions, decided (D-104); part F, anticipating and testing, decided (D-105); part G, what is kept ready, decided (D-106); part H, the evaluator's doors, decided (D-107); closed after a blind paper test (D-108). Change tracker (C9): withdrawn when its discussion started — it owned nothing of its own; its duty, and detecting when the conditions of reactions change, joined the evaluator as part I, knowing what changed (D-109). Review of the boundaries of all components, closed: all ten components pass three tests, none added or removed; three crossings with three judges and three triggers, the main paths derived from them, with a new path for effects out; the read gate the judge of meaning out to any reader, the doors out only delivering (D-110); what is left noted with the components not designed yet. The joint session on storage and speed: its plan agreed (D-111) — nine parts, three layers (logical, the storage of truth, derived storage) and three needs of access; looser rules of testing for that session only (D-112); most of §5 decided in it, after measuring (D-113). Part S1 done: the reference loads, calibrated against public data from outside Indonesia — the insurer as life and health, a base and a stress load, reads by three kinds of reader, many organisations on one infrastructure (D-114); targets per path, three outcomes, what is reopened from the shallowest with the meaning never reopened, growth, ten failure criteria, and reliability (D-115). Part S2 restructured by the paths of the targets, the session a test of feasibility, S3 narrowed to products (D-116); S2 done as hypotheses accepted to be tested — among them a single writer storing in groups, kept values in memory, two-range cards for reports, imports beside real writing, one file per organisation, rebuilding in bulk, and the truth as a journal per action with a value store for redaction (D-117); what projections are for, facts rearranged kept apart from projections, the evaluator choosing the source (D-118); four reading needs added — work lists with ready lists, reading one's own writes, a search index, indexes by action (D-119). Part S3 done: two filters for every choice of technology — permissive open source, and running both in the cloud and on an organisation's own servers (D-120); two whole stacks to measure — PostgreSQL at the centre, and a journal of our own with embedded engines — a fully custom database out of v1, the graph as structures in memory (D-121); search in v1 (D-122); the language narrowed to Rust and Go, chosen between by a small check before the thin slice (D-123). Part S4 done, and the session narrowed: one machine and three hours per process, the insurer's scale an estimate with its full test due before v1 is offered to a large organisation (D-124); three questions, one prototype in one flow, stack B measured and stack A the written fallback, six steps of about 11 working days (D-125); Rust tried directly, without Go (D-126); the module text in JSON with five guards, the compiler in Rust, tested in three tiers (D-127); the bench — synthetic data, the judge as a ladder, tools (D-128). Step 1 of the six done the same day: the gate for Rust passed ([`test/Q-15-rust-gate/README.md`](test/Q-15-rust-gate/README.md), D-129), and on the session's machine a longest time is not judged, only shares set against a control (D-130). Step 2 of the six, the module format, passed ([`test/Q-15-module-format/README.md`](test/Q-15-module-format/README.md), D-131): the standard's forms hold in JSON with no difference over every module of the standard's cases, and all seven of the system's forms are drafted and proved; the draft is the input of step 3, and what enters the specification is decided in step 6. The system's own forms are tested to the same bar as the standard's (D-132): mappings, read rules, and agent workflows run in full in the prototype, reactions as far as their meaning is decided (D-133); the speed of read rules waits for the read gate's design (D-134); the results of the checks are kept, as the system's conformance suite and a reference judge (D-135). Step 3, the small compiler, specified with a larger budget — the session now about 13.5 working days — and a blind check of the expected results of the system's forms (D-136, [`test/Q-15-compiler/README.md`](test/Q-15-compiler/README.md)). Step 3 run the same day: no failure criterion met; the draft format corrected by what the compiler and the blind check found, and the standard's reader made part of the measure (D-137). Step 3 passed (D-138). Step 4, the core, specified in six stages — meaning first, then storage, then the fast paths (D-139, [`test/Q-15-core/README.md`](test/Q-15-core/README.md)). Step 4 run in its six stages and passed: no failure criterion met; what the check does not cover stays noted (D-140). Step 5, measuring, specified in six stages with a budget of 4 days; it fails by the targets' own criteria, and a target met with less than twice the room is marked thin (D-141, [`test/Q-15-measure/README.md`](test/Q-15-measure/README.md)). Step 5 run in its six stages and closed: only the values and the journal wait for the disk (D-142); Nusantara's heavy report failed after tuning (D-143); the curve measured at 15 million only (D-144); correctness run again from the start, all green, and the numbers of 15 million found measured with a warm cache — the insurer's valuation an open risk as a range, about 68 – 80 minutes to about 31 – 40 hours; the heavy report, writing one after another in little memory, and the insurer's valuation go to step 6 (D-145). Step 6 begun with an analysis of the session; the heavy report found read through the per-entity index, not the analytical copy designed for it, and step 6 widened by a short try of the heavy report through the cards — 1.5 days, the session about 17 working days (D-146). The try closed: the same answers through the cards, the cache no longer deciding; Nusantara's report 66 – 74 s, failed by computing, so who computes is reopened; the insurer's valuation about 1.4 – 5.8 hours, an open risk (D-147). Who computes: the evaluator in memory, alone, rules never translated; its speed work for implementation, summaries kept ready for reports asked again and again; Nusantara's report an open risk, measured again in the load test of the whole system (D-148). The session closed without new code: the rest of step 6 and parts S7 – S9 decided on paper, about 3 days, the brake at 4.5 — the session about 20 working days (D-149). Writing one after another in little memory: kept values limited in memory, kept on disk past the limit; an open risk at the insurer's scale (D-150). The stack of v1: Rust confirmed, stack B, stack A the written fallback with a trigger in implementation (D-151). The format of the module text: its base entered the specification, the system's seven forms stay a draft until their components are designed (D-152). Part S7 done on paper: the kernel's physical form — one folder per organisation, the truth backed up and the rest rebuilt, a chained journal, every value in the value store, backups keeping redacted values at most 30 days (D-153); the copy to the standby synchronous, switching by a person (D-154). The joint session closed: the three questions answered — the language and technology usable, the core correct, speed reasonable except where the evaluator computes; the hypotheses of S2 settled; kernel doors 1 and 3 changed; Q-05 and Q-25 answered; the open risks with their triggers (D-155). No code of the PoC in v1 (D-156). The paper test across the main paths planned: write, read, reaction, and effect out up to the hand-over to doors out; it proves the seams of the components designed and lists what those not designed must deliver; the mark for settings, the kind of action, and the extensions of the rule language enter the specification with it; a blind trace by a fresh agent; about 2 working days (D-157, [its plan](appendix/main-paths-paper-test.md)). Run the same day: every outcome the inputs allowed as expected, three differences from faults of the samples, 46 findings sorted (D-158); the write path and the rule language decided as cards (D-159, D-160); three of the system's forms entered the specification, the promises of the components not designed noted (D-161); the held card decided — no defaults of settings in an example kernel (D-162); the test closed; the small compiler and the core run again after its fixes, no difference. The module lifecycle started: its discussion plan agreed, the graph's part E taken up as its part D ([its file](spec/3-components/c10-module-lifecycle.md)). Part A of the module lifecycle decided: the one way in for changes to the model, seven disciplines; it judges packages from any source and plans the birth's installation (D-163). Part B decided: several drafts at once, each naming its base; drafts owned by the module's owner account; a draft of another owner's module only offered to it; the authors recorded at freezing; draft operations derived from the forms (D-164). Part C decided: the freeze gate in seven stages, every finding gathered; freezing only from a person's own door; the personal mark always required here, a package's unmarked property treated as personal (D-165). Part D decided, the graph's part E with it: three layers of quality — mandatory, advice, health read against one installed set; the correctness of numbers only from examples; ten health measures; expected results confirmed by a person or an independent session; the mark "at most one contribution" (D-166). Part E decided: installing through three closed steps on the application, one confirmation from a person's own door; a chain not ready refused with the newest set that fits; the advance approval per module version; an overtaken cut asked again (D-167). Part F decided: a package of frozen versions, never drafts or facts, one form for every way; a draft sent to its home, or an offer to the owner; publishing as sending a package, the home staying (D-168). **The module lifecycle closed:** a blind paper test of eight cases, every outcome as expected; four gaps decided — a withdrawn version already installed may be kept, C10 guards agents' draft operations, drafts and offers made precise (D-169). The paper test of agents' learning loop moved to the graph's part D (D-170). **The graph closed, except part D:** a light closing — the local module store in the organisation's folder as truth, backed up and copied to the standby; the graph's load map; the spelling of units confirmed and two lists kept as written; a proposal keeps its facts as facts; seven texts aligned (D-171). Identity (C7) started: its discussion plan agreed — parts A–F and a closing, a person's own door as part B ([its file](spec/3-components/c7-identity.md)). Part A of identity decided: who comes and on whose behalf; it knows who, never what they may do; the vault stays in it, as credentials both ways; personal data in it minimal, a person's erasure removing their login (D-172). Part B decided: two levels — a confirmation of will, and a door for persons only; a confirmation made on a small page served by the system, with a passkey only, bound to what was shown, a narrow exception to "people never interact with v1 directly"; the link handed over by the client that asks (D-173). Part C decided: OAuth, as MCP requires, with v1 its own authorisation server per organisation; persons by a passkey only, no password, no SSO in v1; one login per organisation, kept in its folder; every organisation at its own address, a token bound to one; a client not known treated as an agent platform (D-174). Part D decided: a chat task is one allowing by the person, the token living as long as the task, so that an agent cannot reset its limits by connecting again; one agent entity per client per organisation; a woken agent's token for its one task; outside systems by a signature from a closed list of schemes, or a key issued by an administrator (D-175). Part E decided: joining by an invitation, the founder's first from Community OS; several passkeys per login; leaving as an administrator's explicit act showing the handover list, not automatic; erasure ending the login; operators with no login, reading only through a login the organisation grants (D-176). Next: part F, the vault.*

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
| 2 | Architecture — places of content, mechanisms, principles, components and their boundaries, main paths | [`spec/2-architecture.md`](spec/2-architecture.md) | Done; its component questions move to the component files; main paths restated by the review of boundaries (D-110) | Q-06, Q-13, Q-19, Q-27, Q-35, by component |
| 3 | Components — one file or folder per component | `spec/3-components/` — [C1 kernel](spec/3-components/c1-kernel/README.md), [C2 model store](spec/3-components/c2-model-store/README.md), [C3 evaluator](spec/3-components/c3-evaluator.md), [C4 write gate](spec/3-components/c4-write-gate.md), [C7 identity](spec/3-components/c7-identity.md), [C10 module lifecycle](spec/3-components/c10-module-lifecycle.md) | C1 kernel: parts A–F decided; E–F in the joint session on storage and speed, closed (D-153 – D-155). C2 model store (the graph): parts A–C, E, and F decided and closed — E with the module lifecycle (D-166), F's load and technology in the joint session (D-155), its closing (D-171); part D waits, with doors in. C3 evaluator: parts A–H decided and closed (D-108); part I, knowing what changed, added (D-109). C4 write gate: parts A–G decided and closed (D-99). C10 module lifecycle: discussion plan agreed, with the graph's part E as its part D; parts A–F decided and closed (D-163 – D-169). C7 identity: discussion plan agreed, parts A–F and a closing; parts A–E decided (D-172 – D-176) | Q-03, Q-26 |
| 4 | Cross-cutting — refusals and errors, versions, observability, performance targets, personal data (CONCEPT-20) | `spec/4-cross-cutting.md` | Not started; created when discussed | — |
| 5 | Technology | [`spec/5-technology.md`](spec/5-technology.md) | In discussion (the two filters decided, D-120; the module text in JSON, D-127; the stack of v1 — Rust, stack B, stack A the written fallback, D-151; what the PoC leaves, D-156) | Q-33, Q-36 |
| 6 | Implementation — stages, testing, change control | [`spec/6-implementation.md`](spec/6-implementation.md) | In discussion (testing decided, D-03, D-14; the system's forms tested to the same bar, D-132; results of checks kept, D-135; reference loads and targets, D-114, D-115; where the joint session measures, D-124) | Q-23 |

**Order of work:** §1 → §2 → components, most impact first *(D-91, which replaced D-47 and D-31)*: (1) C1 kernel parts A–D, then C2 model store (the graph) parts A–C — done; (2) C4 write gate, C3 evaluator (C9 change tracker withdrawn, its duty in C3, D-109); a review of the boundaries of all components (agreed by Fareza, 6 Nov 2026) — done (D-110); then C1 parts E–F together with C3 and C2 part F (load, technology) as one session on storage and speed, by [its plan](spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111), which also decides most of §5 (D-113) — done (D-155); then **a paper test across the main paths** (write, read, reaction, and effect out to its hand-over; [its plan](appendix/main-paths-paper-test.md), D-157); (3) C10 module lifecycle with C2 part E (quality) — done (D-169); then the graph's closing (D-170) — done (D-171); **next:** C7 identity — in discussion — then C12 read gate; (4) C5 reactions and clock, C2 part D (agents) with C6 doors in, C11 doors out → §4 → §5 → §6.

## Map of topics

Where each topic is decided: **one main place** per topic. Search [`log.md`](log.md) for the decisions behind it. When a section or a part file is added, it is added here ([`CLAUDE.md`](CLAUDE.md) §5).

**The whole system**

| Topic | Main place |
|---|---|
| Purpose, scope, users, when v1 is done | [§1 Scope](spec/1-scope.md) |
| What content can and cannot express in the standard's v0.1 | [§1](spec/1-scope.md#what-content-can-express-in-standard-v01) |
| Principles and invariants — keep, extend, propose; no logic in code | [§2](spec/2-architecture.md#principles-and-invariants) |
| The components and their duties; the boundary review — three tests, each component's role in one sentence | [§2](spec/2-architecture.md#components) |
| Crossings and triggers: three crossings with one judge each, three triggers, seven rules, determinism; the main paths derived — write, read, reaction, an agent's request (not a path of its own), installing, effect out | [§2](spec/2-architecture.md#main-paths) |
| Agents: one universal agent outside v1, its four roles | [§2](spec/2-architecture.md#agents) |
| Approval: at once, later by proposal, in advance | [§2](spec/2-architecture.md#approval) |
| Module lifecycle; Community OS and organisations; the Studio as a meta module | [§2](spec/2-architecture.md#module-lifecycle) |
| Outgoing effects as facts; channels | [§2](spec/2-architecture.md#outgoing-effects-and-outside-systems) |
| Identity across organisations | [§2](spec/2-architecture.md#identity-across-organisations) |
| Migration | [§2](spec/2-architecture.md#migration) |
| Request keys, rejection records, projections, the simulated clock | [§2](spec/2-architecture.md#smaller-boundary-decisions) |
| Component declarations (manifests) | [§2](spec/2-architecture.md#component-declarations) |
| Testing; the system's conformance suite — its forms tested to the same bar as the standard's; speed and load; looser rules for the joint session; the checks made, kept as a reference | [§6](spec/6-implementation.md#testing); [`test/`](test/README.md) |
| The four reference loads; targets and failure criteria | [§6](spec/6-implementation.md#reference-loads) |
| The paper test across the main paths: goals, paths, method, cases, the holes handed to it | [appendix](appendix/main-paths-paper-test.md) |
| Technology: where each item is decided; the two filters for every choice — licence, and where v1 runs | [§5](spec/5-technology.md#specification) |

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
| Physical form and reliability: the layout per organisation, the journal, the value store, redaction, backup, upgrades, encryption, export, attachments, indexes; replication and the standby | [05 physical form](spec/3-components/c1-kernel/05-physical-form.md) |
| The joint session on storage and speed: principles (three layers, three needs of access, a test of feasibility), parts S1 – S9, looser rules of testing | [README open](spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) |
| The hypotheses of part S2, path by path; the unit of the storage of truth (a journal per action, a value store) — settled at the closing (D-155) | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure) |
| Reading needs added after S2: work lists, reading one's own writes, search (how far it goes in v1), indexes by action — tested in implementation (D-155) | [README open](spec/3-components/c1-kernel/README.md#reading-needs-added-after-s2) |
| The result of part S3: how deep "custom" goes; the two stacks and their weak points; the graph in memory; the language finalists and the small check; narrowed in part S4 (one stack measured, Rust tried directly) | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s3--two-stacks-to-measure) |
| The result of part S4: the three questions of the session; one prototype, one stack measured; the limits of the bench; the six steps and their budget; Rust tried directly; the three tiers of testing the compiler; synthetic data, the judge, tools | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) |
| Product facts checked for part S3, with their sources | [README notes](spec/3-components/c1-kernel/README.md#product-facts-checked-for-part-s3-13-nov-2026) |
| The closing of the joint session: the three questions answered, the hypotheses settled, the doors changed, the open risks and their triggers, the numbers left to implementation | [06 closing](spec/3-components/c1-kernel/06-closing.md) |

**The graph** — [folder](spec/3-components/c2-model-store/README.md)

| Topic | Main place |
|---|---|
| What the graph is; the boundary with the kernel; its disciplines | [01 concept](spec/3-components/c2-model-store/01-concept.md) |
| Module text — JSON, and the five guards of the format; module store; compiled model; compiler and its language | [02 shape](spec/3-components/c2-model-store/02-shape.md) |
| The format of the module text: its base (D-152); the mark for settings, the kind of action, and the extensions of the rule language (D-161); the four other forms still a draft | [12 format](spec/3-components/c2-model-store/12-module-text-format.md) |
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
| The graph's closing: part F item by item; where the module store lives (in [02 shape](spec/3-components/c2-model-store/02-shape.md#module-store)); the load map | [13 closing](spec/3-components/c2-model-store/13-closing.md) |
| Agents reading and building the graph; the learning loop — **part D, with doors in (D-91)** | [README open](spec/3-components/c2-model-store/README.md#open) |

**The write gate** — [file](spec/3-components/c4-write-gate.md)

| Topic | Main place |
|---|---|
| Discussion plan, parts A–G; duties already decided elsewhere; speed target — **closed** | [C4](spec/3-components/c4-write-gate.md#open) |
| What the write gate is and is not; its six disciplines; where an attempt starts | [C4](spec/3-components/c4-write-gate.md#concept-and-boundaries) |
| The seven stages of checking one action; what stops and what is gathered; several actions in one request | [C4](spec/3-components/c4-write-gate.md#checking-one-action) |
| Four kinds of actor, the system among them; agents acting for a person; the proof of approval; one fixed list of limits; a proposal that fails to record | [C4](spec/3-components/c4-write-gate.md#who-acts-and-approval) |
| What the gate checks of agents: tasks, limits as fences, the limit per period, approved proposals and their task | [C4](spec/3-components/c4-write-gate.md#agents-and-workflows-at-the-gate) |
| The closed list of special actions; retracting a type; "find or create" in the gate; merging duplicate entities | [C4](spec/3-components/c4-write-gate.md#special-actions) |
| Order and parallel checking; read sets; hot items; request keys | [C4](spec/3-components/c4-write-gate.md#order-and-actions-at-the-same-time) |
| Rejection records and the three sources of a reason; answers and warnings; "check only"; the gate's doors | [C4](spec/3-components/c4-write-gate.md#rejections-answers-and-doors) |
| The blind test of closing and its eleven fixes | [C4](spec/3-components/c4-write-gate.md#closing) |

**The evaluator** — [file](spec/3-components/c3-evaluator.md)

| Topic | Main place |
|---|---|
| Discussion plan, parts A–I; what goes to the joint session on storage and speed | [C3](spec/3-components/c3-evaluator.md#open) |
| What the evaluator is; what counts as a formula; its eight disciplines; the direction of speed | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| Free questions in v1: five kinds of question, only as answers | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| Its role per capability level, for people, and for agents; its boundaries with other components | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| One form of question; lists and reports as tables; comparison at several points; the module set for a past question; what a question may read; the five conditions of free questions | [C3](spec/3-components/c3-evaluator.md#the-questions-that-can-be-asked) |
| The parts of an answer; four outcomes, with "not answered"; new reason kinds; limits on cost, frozen rules never cut; how fresh an answer is | [C3](spec/3-components/c3-evaluator.md#honest-answers) |
| What a trace holds, rebuilt not stored; depth in levels; the formula always visible; five kinds of explanation; from a trace to words; filtering | [C3](spec/3-components/c3-evaluator.md#traces-and-explanations) |
| Yes/no questions: the mapping per user; "plus this action being checked"; "when may this change"; late knowledge | [C3](spec/3-components/c3-evaluator.md#yesno-questions) |
| Anticipating: a future *T*, what-if, a preview with a chosen module set, the impact in numbers; running examples; agents testing their proposals | [C3](spec/3-components/c3-evaluator.md#anticipating-and-testing) |
| What is kept ready: values and timelines for the latest *R*, who chooses, updates per action, four layers of proof; what projections are for, facts rearranged apart from projections, choosing the source; ready lists and "at least as of position *N*" | [C3](spec/3-components/c3-evaluator.md#what-is-kept-ready) |
| The evaluator's doors: two groups of callers, the read gate wrapping the evaluator, reading rights in two layers, the ten doors and their load | [C3](spec/3-components/c3-evaluator.md#the-evaluators-doors) |
| The blind test of closing and its nine fixes; the proof of "when may this change" and the tick of the clock — **closed** | [C3](spec/3-components/c3-evaluator.md#closing) |
| Knowing what changed: why the change tracker was withdrawn; two axes of change; following the order of actions; dependencies in two layers; "still valid?" for the write gate; conditions of reactions as timelines; changes of conditions for C5; three parts inside | [C3](spec/3-components/c3-evaluator.md#knowing-what-changed) |

**The module lifecycle** — [file](spec/3-components/c10-module-lifecycle.md)

| Topic | Main place |
|---|---|
| What the module lifecycle is and is not; its seven disciplines; packages from any source and the birth's installation judged here | [C10](spec/3-components/c10-module-lifecycle.md#concept-and-boundaries) |
| The draft workspace: several drafts and their base; who may start, read, change, and freeze; drafts of another owner's module; the authors recorded; the closed list of draft operations | [C10](spec/3-components/c10-module-lifecycle.md#the-draft-workspace) |
| Freezing: the seven stages of the freeze gate; freezing only from a person's own door; when the personal mark is required | [C10](spec/3-components/c10-module-lifecycle.md#freezing) |
| Quality — the graph's part E: three layers; the health measures; who confirms an expected result; the mark "at most one contribution" | [C10](spec/3-components/c10-module-lifecycle.md#quality) |
| Installing: the three closed steps and one confirmation; what is seen before deciding; the advance approval per module version; an overtaken cut | [C10](spec/3-components/c10-module-lifecycle.md#installing) |
| Modules in and out: the module package and its door; a draft sent home, offers; publishing to Community OS | [C10](spec/3-components/c10-module-lifecycle.md#modules-in-and-out) |
| The closing of the module lifecycle: the blind paper test, the gaps decided, the comparison with the plan | [C10](spec/3-components/c10-module-lifecycle.md#closing) |
| Discussion plan, parts A–F and the closing; the graph's part E (quality) as part D; what is touched only at the boundary | [C10](spec/3-components/c10-module-lifecycle.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C10 notes](spec/3-components/c10-module-lifecycle.md#notes) |

**Identity** — [file](spec/3-components/c7-identity.md)

| Topic | Main place |
|---|---|
| What identity is and is not; its five disciplines; the vault as credentials both ways; personal data in it minimal | [C7](spec/3-components/c7-identity.md#concept-and-boundaries) |
| A person's own door: two levels; the confirmation page and the passkey; bound to what was shown; what v1 builds for it | [C7](spec/3-components/c7-identity.md#a-persons-own-door) |
| Who comes: OAuth as MCP requires; the passkey as the only login; logins per organisation; addresses and routing; kinds of client; the actor by kind of client — answers Q-07 | [C7](spec/3-components/c7-identity.md#who-comes) |
| Agents and outside systems: a chat task as one allowing; one agent entity per client; a woken agent's token; signatures and keys of outside systems | [C7](spec/3-components/c7-identity.md#agents-and-outside-systems) |
| The life of an identity: invitations, several passkeys, lost devices and recovery, leaving and the handover list, erasure, relocation, operator access | [C7](spec/3-components/c7-identity.md#the-life-of-an-identity) |
| Discussion plan, parts A–F and the closing; what is touched only at the boundary | [C7](spec/3-components/c7-identity.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C7 notes](spec/3-components/c7-identity.md#notes) |

**Components not designed yet** — what has been gathered for them, waiting until their discussion starts

| Component | Gathered in |
|---|---|
| C5 Reactions and clock | [§2 notes](spec/2-architecture.md#c5-reaction-engine-and-scheduler) |
| C6 Doors in (API and MCP) | [§2 notes](spec/2-architecture.md#c6-doors-api-and-mcp); [agents notes](spec/2-architecture.md#agents-notes) |
| C11 Doors out | [§2 notes](spec/2-architecture.md#c11-doors-out) |
| C12 Read gate | [§2 Read permissions](spec/2-architecture.md#read-permissions); what read rules defer to it in [graph 09](spec/3-components/c2-model-store/09-read-rules.md) |
| Open questions by component | [§2 Open](spec/2-architecture.md#open) |

**Outside the specification:** candidate findings for the standard — [`standard-findings.md`](standard-findings.md); ownership and value — [`ecosystem.md`](ecosystem.md); paper tests — [`appendix/`](appendix/).

## Related directories

- [`uniti-standard/`](../uniti-standard/README.md) — the standard this system is built on. Where it defines a result, the system follows it; where it is silent or has holes, the system decides and records a candidate finding ([`CLAUDE.md`](CLAUDE.md) §2).
- [`PoC/`](../PoC/README.md) — the closed prototypes: a source of lessons, not a code base.
- [`doc/`](../doc/) — vision documents (PDF).
