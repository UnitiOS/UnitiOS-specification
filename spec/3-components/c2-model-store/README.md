# C2 — Model store (the graph)

*Component file, started 29 Oct 2026. Its place in the system: [§2 Components](../../2-architecture.md#components) (D-20). Its relation to the kernel: [C1 Relation to the model](../c1-kernel/03-content.md#relation-to-the-model) (D-46).*

## Contents

The specification of the component, one file per part, in reading order. *Split from one file on 3 Nov 2026; the text was moved unchanged.*

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Definition and terms](01-concept.md#definition-and-terms); [The boundary with the kernel](01-concept.md#the-boundary-with-the-kernel); [Disciplines](01-concept.md#disciplines) |
| [`02-shape.md`](02-shape.md) | [Layers and boundaries](02-shape.md#layers-and-boundaries); [Module text](02-shape.md#module-text); [Module store](02-shape.md#module-store); [Compiled model](02-shape.md#compiled-model); [Compiler](02-shape.md#compiler) |
| [`03-doors.md`](03-doors.md) | [Doors](03-doors.md#doors) |
| [`04-vocabulary.md`](04-vocabulary.md) | [Inventory of the graph](04-vocabulary.md#inventory-of-the-graph); [Values](04-vocabulary.md#values); [Concepts and properties](04-vocabulary.md#concepts-and-properties); [Kinds of action](04-vocabulary.md#kinds-of-action); [Relations and bridges](04-vocabulary.md#relations-and-bridges) |
| [`05-rules-and-examples.md`](05-rules-and-examples.md) | [Calculation rules and constraints](05-rules-and-examples.md#calculation-rules-and-constraints); [The module as a whole, and its examples](05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| [`06-settings.md`](06-settings.md) | [The marker for settings](06-settings.md#the-marker-for-settings) |
| [`07-reactions.md`](07-reactions.md) | [Reactions](07-reactions.md#reactions) |
| [`08-mappings.md`](08-mappings.md) | [Mappings](08-mappings.md#mappings) |
| [`09-read-rules.md`](09-read-rules.md) | [Read rules](09-read-rules.md#read-rules) |
| [`10-agent-workflows.md`](10-agent-workflows.md) | [Agent workflows](10-agent-workflows.md#agent-workflows) |
| [`11-base-modules.md`](11-base-modules.md) | [Base modules, the application, and the birth package](11-base-modules.md#base-modules-the-application-and-the-birth-package) |
| [`12-module-text-format.md`](12-module-text-format.md) | [The format of the module text](12-module-text-format.md#specification), the base: principles, the document, values, cards, formulas, examples, one writing and the fingerprint *(D-152)* |

## Open

### Q-03 — Which form of the model is given to agents

Moved from [§2](../../2-architecture.md#open) by D-90. Narrowed by D-61: no separate format; a view generated from the stored structure; which view suits a language model best is **tested** in part D, not assumed. Also concerns C6.

### Q-26 — The learning loop of agents

How does an agent understand the organisation's logic as a whole and propose improvements — capability level 6, "Act & Learn": X3 and L1 – L4 in the [catalogue of §1](../../1-scope.md#purpose), all as proposals a person approves? None of the main paths (D-30; restated by D-110) traces it, so it must be traced end to end, or it falls between components. Four steps, each in a different component: (1) **understand** — read the graph (C2 doors); (2) **see evidence** — facts, rejections, corrections, traces (C1, C3, C12); (3) **propose and test** — a draft tested in a scenario kernel over real data, with the behaviour-change report (C10, C2's compiler, D-40); (4) **a person decides** — approve, freeze, install (C10, C4). Three kinds of proposal take different paths: a **setting** is an ordinary fact with approval, not through C10; a rule or choice in **the organisation's own module** goes draft → scenario → frozen → installed; a fix to **another owner's module** can only be proposed to its owner or patched in one's own module (ADDRESS-6, D-24).

Where: inputs to the shape now (B2 readable by a language model, B5 doors for agents); reading and building in part D, with C6 (D-91); the draft side in C10; then **one paper test of the whole loop** — *moved by D-170:* with part D (agents), where reading and building are discussed — to show it is assembled from the mechanisms with no special one (D-05).


### Q-35 — Whether an ended task still reads

Found by the blind check of step 3 of the joint session (D-137). When an agent's task has ended or expired, may the agent still read what its workflow's "may see" opens? Two readings: **closed** — the task is over, nothing more is possible; **open** — the life of a task is a limit on actions, judged at stage 3 of the write gate, and reading follows "may see" only. D-83 says only that later actions are refused (case 1); the draft's rule that a task is alive up to its end, not at it, stands with the limits. Two examples of the draft (`demo.purchasing`, `demo.tuning`) expect *closed*, and the blind reader chose the same, unsure. Where: [the agent workflow](10-agent-workflows.md); it touches C12, which enforces what is read, and C7, which knows tasks.

### Discussion plan

First agreed by Fareza on 29 Oct 2026; **revised on 30 Oct 2026**: the **shape of the component** is settled before the forms of its content, so that every later decision has a place to land, as the kernel's did. Order: concept → shape → content → agents → quality → closing. **Boundary with C10:** C2 holds and serves the graph; C10 changes it (drafting, freezing, installing).

**The shape, as a working picture (30 Oct 2026; settled in part B, D-60 – D-65).** The graph is not an AI model and need not be a graph database; "model" means a formal model, like a database schema or an ontology file. Four layers:

| Layer | What it is | Like | In the PoC |
|---|---|---|---|
| 1. Module text | Structured documents with cards, rules, and examples (D-61); a draft can change, a frozen version never does | Source code; an ontology file | YAML per version (LinkML) |
| 2. Module store | Frozen versions with a catalog: owner, number, modules used, who froze it, fingerprint | A package registry | The store of files with a seal |
| 3. Compiled model | For the module set installed in one kernel: the text read once and built into ready structures in memory (concepts with inherited properties, required sets, parsed rules, an index of which rule reads which property, the API schema) | A compiler and a database's schema catalog | The compiler and the computed catalog |
| 4. Doors | The questions other components may ask the compiled model | The kernel's doors | — |

Precedents (checked 30 Oct 2026): Salesforce's metadata-driven kernel and its metadata cache (layers 3–4); semantic layers such as dbt MetricFlow, LookML, and Cube (text → compiled → served, also to agents through MCP; layers 1–3); Palantir's Ontology (object, link, and action types, exposed to agents through MCP). What is new in Uniti is the combination: the model as the only place of business logic, many authors under an open standard, proof by examples, model versions read at two times with the facts, one model driving every component.

**Every form in part C closes with four boxes:** (a) **text** — how it is written in a module; (b) **check** — what is checked at freezing; (c) **structure** — what it becomes in the compiled model; (d) **doors** — which questions other components ask of it, and who.

**A. Concept** — decided (D-50 – D-52); see Specification.

**B. Shape of the component** — outside the standard's scope (software and storage), so the system's choice; the meaning of the module text stays the standard's (D-61). No technology yet. **Decided:** B1 – B5 (D-60 – D-65); B6 answered by D-63 and D-23.

| Topic | Main question |
|---|---|
| B1. The four layers and their boundaries | **Decided (D-60)**; see Specification |
| B2. Layer 1: module text | **Decided (D-61)**; see Specification |
| B3. Layer 2: module store | **Decided (D-62)**; see Specification |
| B4. Layer 3: compiled model | **Decided (D-63)**; the compiler's character **decided (D-64)**; see Specification |
| B5. Layer 4: doors | **Decided at the level of the shape (D-65)**; the concrete doors collected when part C closed (D-90) |
| B6. Many versions at once | **Answered without a new decision:** one version per module per kernel is CHANGE-16, planned by C10 (D-23); a new set is built beside the old and the cut moves a pointer, the old set staying as a past set in the cache (D-63) |

**C. Content of the graph** — each topic closed with the four boxes. **Order of discussion** (D-67), by part: C0 → C2 values → C1 concepts and properties → C3 → C4 → C5 → C6 → C7 → C8 — labels of parts, not component codes, since property cards use value types, choice lists, and units.

**Three goal questions** (D-69), asked with the four boxes at the end of every topic, so that part C weighs the foundation more than the detail of cases: (1) **held?** — is the mechanism there; what cannot be written, and its way out (assembly, outside calculation, or a finding for the standard); (2) **easy?** — how agents and people do it naturally (readable cards, labels in their language, holes reported with repairs, closed steps derived from the forms, generated views); (3) **impact?** — what intelligence and robustness the form makes possible. Coverage and cases are the work of module authors; **the test of the foundation is whether every need has a way**: a form, assembly, or outside calculation. "Mechanisms present" does not mean every imaginable mechanism (D-52, discipline 1).

**Checks** (D-67): (1) every topic closes with a small test on situations from several domains and the four boxes filled — no separate document; (2) **two paper tests**, time-boxed, in an appendix: **A** ([done 31 Oct 2026](../../../appendix/graph-paper-test-a.md)) after C5, on about eight examples taken from the standard's own conformance cases across domains (rental, payroll, inventory, clinic, school, finance, organisation, change), proving each can be written in the stored form, compiled, and given its four boxes — **and also a source of ideas** for the extensions left open (packaging units, ordered choices; D-75); **B** ([done 2 Nov 2026](../../../appendix/graph-paper-test-b.md); findings decided by D-89) after C8, on end-to-end scenarios (a reaction waking an agent; an agent building a module through the Studio; an agent changing a setting with no person present; a read rule on the model; part of the learning loop — the whole loop after C10, Q-26); (3) a consistency check at the end of each part. **Rules:** cases chosen before a test starts and not added during it; every finding ends in one of four places — a decision now, a question under **Open** where it will be answered, a candidate finding for the standard, or parked; a test never starts work outside the graph.

| Topic | Contents |
|---|---|
| C0. Inventory | **Decided (D-67)**; see Specification |
| C1. Concepts and properties | **Decided (D-70)**; kinds of action **decided as a new form (D-71)**; see Specification |
| C2. Values | **Decided (D-68)**; see Specification |
| C3. Relations and bridges | **Decided (D-72)**; see Specification |
| C4. Calculation rules and constraints | **Decided (D-73)**, Q-29 answered by the meta view; see Specification |
| C5. The module as a whole, and its examples | **Decided (D-77)**; see Specification |
| C6. The marker for settings | **Decided (D-79)**; see Specification |
| C7. The four new forms | **Reactions decided (D-80)**; **mappings decided (D-81)**; **read rules decided (D-82)**; **agent workflows decided (D-83)** — C7 closed — order changed on 1 Nov 2026: mappings follow reactions, whose outgoing side they carry. Each form goes through seven steps: root question; keep; holes; the form with its fences; four boxes; kind of example; a small test (at most five cases, chosen before) with the three goal questions. Decided at the level of form and principle; the runners belong to their components. |
| C8. Base modules, the application, the birth package | **Decided (D-84 – D-88)**: principles, the configuration layer, the capability layer, the application (Q-31 answered), the birth package as a whole. Paper test B done (D-89) |

**Part C closed (D-90)**, 2 Nov 2026: the concrete doors collected in [Doors](03-doors.md#doors), and a consistency check across part C made. **Paused after part C** (D-91, 3 Nov 2026): the order of work was reviewed for the whole system; parts D, E, and F move to the places below.

**D. Agents** — *with C6 doors in, after C10, C7, C12, and C5 (D-91).* Reading (a compact slice; which form suits a language model, Q-03); building (closed steps, proposals, a person freezes); fences (workflow modules); the learning loop (Q-26); building through the Studio module (D-66).

**E. Quality** — **done (D-166)**, as part D of [C10's discussion plan](../c10-module-lifecycle.md#discussion-plan): [Quality](../c10-module-lifecycle.md#quality). *Before: with C10 module lifecycle (D-91).* Examples as contracts (`form/08`); health of the graph (the PoC's six diagnoses, P2 §2.7, and what else is needed); where the one judge sits, and the boundary with C10.

**F. Load and closing** — *load and technology in the joint session on storage and speed with C1 and C3, by its [plan](../c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111), parts S2, S3, and S8; closing after part E (D-91); *D-170:* next, right after C10's closing.* Load map (D-49); **technology** (graph database or structures in memory — *since D-121:* structures in memory, no graph database, in [part S3](../c1-kernel/README.md#result-of-part-s3--two-stacks-to-measure); *since D-127:* the module text in JSON and the compiler in the language of the core, in [02 shape](02-shape.md#module-text), with a small compiler tested in the session's prototype, in [part S4](../c1-kernel/README.md#result-of-part-s4--the-test-bench); where the store lives; measured where needed); what the PoC leaves (the file store, the seal, the transcript, the computed catalog); minimal mechanical tests; recording. *D-155:* load and technology **done** in the joint session ([C1 closing](../c1-kernel/06-closing.md#closing)); the closing after part E stays.

**Not graph topics** — parked when they come up: the procedures of drafting, freezing, and installing (C10); running rules (C3); tracking changes at run time (C3, D-109; C9 withdrawn); enforcing read rules (C12); the detail of generating the API and MCP (C6); governance of the community (D-24).

**Rules of the discussion:** as for the kernel — one part at a time, closed with clear decisions; every proposal checked against the standard and the PoC without trusting either fully; **from first principles** (agreed 30 Oct 2026): derive each form from the root question it answers, test it against cases from several domains (the standard's conformance cases first), and use a story only to explain; recorded at the end of each part when Fareza asks.

## Notes

### The module text — what is left (D-152)

- **Open points of the format** (from the draft): (1) units are spelled as the notation spells them (`day`), not by their code in the list of units (`d`); (2) lists whose order means nothing — the bridges of a card, the facts a call records — are kept as written, so two orders give two fingerprints; a rule of one order would close it; (3) the view for agents belongs to part D ([Q-03](#q-03--which-form-of-the-model-is-given-to-agents)).
- **The holes of the system's forms stay in the draft**, not copied (*changes D-135*, which moved them to the components that own them); each owner has one line pointing to its own. For the graph: [the mark for settings and the kind of action](../../../test/Q-15-module-format/format.md#holes-of-the-systems-forms) and [the extensions of the rule language](../../../test/Q-15-module-format/format.md#holes-of-the-extensions), taken up at the paper test across the main paths — decided by D-159 and D-160, or pointed to their owners, and the two forms entered the specification (D-161); [the agent workflow](../../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow), with part D.

### Root questions — starting point for part B (30 Oct 2026)

Proposed by Claude and agreed by Fareza as the starting point, not as a decision. The minimum a model of an organisation must be able to state, and the form that answers each question:

| Root question | Form | In the standard? |
|---|---|---|
| What kinds of things exist? | Concept | Yes |
| What can be said about them? | Property and value | Yes |
| How are they connected? | Reference; relations between concepts | Yes |
| What can be derived from facts? | Calculation rule | Yes |
| What must not happen, including who may do what? | Constraint | Yes |
| What must happen when something happens? | Reaction | No — new (D-16) |
| Who may see what? | Read rule | No — new (D-25) |
| How do we talk with outside systems? | Mapping | No — new (D-27) |
| How far does authority given to an agent reach? | Agent workflow | No — new (D-26) |
| How does meaning change without breaking the past? | Address and version | Yes |
| How do we know a rule is right? | Examples as proof | Yes |
| How is meaning from many authors joined? | Bridge | Yes |

*Answered:* every root question has a part of the graph that answers it ([inventory](04-vocabulary.md#inventory-of-the-graph), D-67; part C, D-68 – D-90).


### From the architecture discussion

- **What the standard improves over the PoC graph:** addresses that carry their owner, so many authors do not collide (`form/02`); concept cards with a definition, includes, and excludes (CONCEPT-1); bridges `same_as` / `broader` / `narrower` / `similar` between modules (RELATION-8..12); open computed properties and contributions, so a number can receive parts from many modules (`form/06` §2.11); a closed set of core operations plus a calculation library (`form/06` §2.5); versions that never change (CHANGE-1) and examples as proof (`form/08`).
- **For machines and AI:** content must be readable and checkable by humans and machines, including AI (`00-principles.md` P10).
- **Limits of v0.1:** the standard does not govern software, storage, display, security, or access rights (`00-principles.md` §2).
- **Model graph vs. fact data:**

| | Model graph (concepts, properties, relations, rules) | Fact data (what happened) |
|---|---|---|
| Size | hundreds to thousands of nodes | millions of rows, always growing |
| What agents do | read and navigate it to understand | ask through rules, never read it raw |
| Challenge | choosing the relevant slice compactly | answer speed at (*T*, *R*) — C1, C3 |

  Agents reason on the model graph, then ask the system to compute an answer from the facts, with its trace (CALC-44).
- Standard: `form/02`, `form/04`, `form/05`, `form/07`, `appendix/A-notation.md`.

### From the kernel–graph paper test

- **Identifiers of entities moved to another kernel** (selling a subsidiary, D-38): may they stay the same? Touches the standard's open question on entities across organisations (CF-16).

### From the write gate (3 Nov 2026)

- **Approvals and proposals (D-98, case 6):** a proposal keeps its proposed facts in a form that keeps the marks of their properties (personal data among them), so that redaction reaches them — never as one block of text.

### Understanding the graph (29 Oct 2026)

- **Why the graph exists:** the first principle of the first design — *the ontology is the source, the schema is derived*: meaning is defined first, and storage is produced from it, so it cannot drift. Paired with the kernel's *mechanism, not policy*. Without the graph, business rules return into code, as in an ordinary ERP: they cannot be shared, read by AI, proved by examples, or changed without programmers. The graph gives: facts readable forever (addresses never change meaning); logic as content; assembly by many authors; one source for everything generated (API, MCP, checks, computations, reactions, read rules); a map of the organisation for agents.
- **Four consequences of its place in the system:** (1) **the quality of the graph is the quality of the system** — in the PoC's words, a flawed graph cannot be saved by the compiler; (2) it is read constantly (by the write gate on every action), so it must be ready in memory per module set; (3) **many versions live at once** (main kernel, test kernel, a scenario's draft, old facts read with their versions); (4) its size is the opposite of the kernel's — small per organisation, very large across Community OS, so the challenge is **choosing the right slice**, not volume.
- **Three relations with agents:** a **map for reasoning** (the agent reads the graph and asks the system to compute from facts, with their trace; the open question is which form suits a language model, Q-03); **material it builds** (Studio, workflows — through closed steps, since agents writing raw files failed in the PoC; a person freezes); **a fence** (workflow modules set what an agent may read, write, and spend). Concept definitions, with what they include and exclude, are what lets an agent tell a goods receipt from a customer return.

| What happened in the PoC | Lesson |
|---|---|
| P1: the graph was hand-written and shaped to fit the compiler | The wrong way round; P2 turned it: the compiler follows the graph |
| P2: the graph broke when modules were combined (names clashed, no owners) | The standard fixes it: addresses carry owners, bridges, values that take contributions |
| Agents wrote raw files | Failed; replaced by closed steps |
| Two gates and a parallel linter | Failed; one judge (D-52) |
| A hand-written catalog | Failed; a catalog must be computed |
| — | Keep: no construct in the graph before a mechanism that runs it (D-52) |

- **Self-critique at the start:** four new forms beyond the standard (reactions, read rules, mappings, agent workflows) each add complexity and must come with their mechanism; the standard's part on the graph also has open questions (facts about facts, relations across organisations), so the graph cannot rest on the standard fully either.
