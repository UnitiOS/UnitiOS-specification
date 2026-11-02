# C2 — Model store (the graph)

*Component file, started 29 Oct 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20). Its relation to the kernel: [C1 Relation to the model](c1-kernel.md#relation-to-the-model) (D-46).*

## Specification

### Definition and terms

*(D-50)*

- **The graph is the model of how an organisation works:** its understanding and its rules — concepts with their definitions, properties, relations, calculation rules, constraints, reactions, read rules, mappings, and agent workflows — written as versioned modules by many authors, readable by people and machines, and proved by examples. It is called a graph because everything in it points to something else: concepts to concepts, properties to concepts, rules to properties, modules to modules.
- **The graph is not the data.** Data in the kernel also points to other data (an order refers to a customer), but in these documents "graph" means the model only: **the graph is what things mean and the rules; the kernel is what was stated to have happened.**
- **The graph does not think.** It is the content that thinking uses; the evaluator computes and agents reason with it.
- **Terms to use:**

| Context | Term |
|---|---|
| Technical documents | **"Graph"**, as in all documents, the PoC, and the decisions |
| Explaining the graph's role | **"The model of how the organisation works"**: its understanding and its rules |
| Vision and market, for the whole system | **"A digital twin of the organisation"**: the graph (model) + the kernel (state and history) + the evaluator (computing any state) + scenario kernels (what if). Palantir uses the same term for its Ontology, a semantic and kinetic layer over an organisation's data; Uniti differs by its memory of testimony at two times, simulation built in, and a model that is open and assembled from community modules under an open standard |
| The brain as a metaphor, following the anatomy map ([§2](../2-architecture.md#anatomy-map)) | Graph = **understanding and rules**; kernel = **memory**; evaluator = **thinking and computing**; agents = **language and nerves**; doors = **senses and hands** |

### The boundary with the kernel

*(D-51)*

| | **Graph** | **Kernel** |
|---|---|---|
| Speaks about | **Kinds** of things and **ways** of doing them — in general | **Particular** things, at particular times, stated by someone |
| Example | "Every order above the approval limit needs the credit manager" | "Nusantara's approval limit is 100 million from 1 November, set by Andi" |
| Changes by | A new version, proved by examples, frozen by a person | A new everyday action, with history and two times |

**The structure of a rule is in the graph; the organisation's own values are in the kernel.**

Three test questions, in order:

1. **General or particular?** About a kind of thing or a way of working → graph. About a particular thing → kernel.
2. **How should it change?** If a change **must be proved and frozen** (it changes how things work) → graph. If it is **everyday operation** by an authorised person, with history → kernel.
3. **Whose is it?** This only decides **which module**: a shared rule in a community module, a rule of one organisation in that organisation's own module — still the graph, because it is still a rule.

| Case (Nusantara) | Graph | Kernel |
|---|---|---|
| Approval limit for orders | The rule "above the limit, the credit manager" | The value 100 million, as a setting |
| Maju Jaya's credit limit | — | A fact about that customer |
| Warehouses | The concept Warehouse; the list of **kinds** of warehouse | Surabaya and Medan, as entities |
| Chart of accounts | Categories of accounts; rules of bookkeeping | The accounts "Cash" and "Bank BCA", as entities |
| Payment methods | The choice list | — |
| Selling price of soap | — | Facts, changing over time |
| Stock | Its formula | — (computed, not stored) |
| Roles | "A credit manager may approve" | "Budi is credit manager from March" |
| Minimum stock | The reaction "below the minimum, wake the agent" | The minimum **per item**; and each decision to send when the reaction fires |
| The purchasing agent | Its workflow and the kinds of its limits | The values of its limits, as settings, and the installer's advance approval (D-83); or a specific advance approval "below 50 million, until December" |
| Stripe | The mapping of fields | Nusantara's Stripe account identifier, as a setting. The API key → the vault, neither |
| Next month's sales forecast | — | A **fact**: a decision or estimate of a person (or an agent, with an approver) (decision 0025 of the standard) |
| Installing a version | — | A fact |
| A module draft | Neither — the draft space | — |
| Examples of proof | Part of the module, with no real personal data (PROOF-9) | — |

- **Tax rates set by law** are a dated rule in a community tax module (the rule picks the rate by date; a new law → a new version). A tax facility that only one organisation has is a fact. This case is the main test of the parked question of the module set for a past question (D-46).
- **Rules disguised as settings** — a setting can change behaviour without proof or freezing (for example an approval limit set to 1 trillion). Four guards:
  1. A module **declares its settings** with a mark on the property card and an optional default; **who may change them** and their **sensible bounds** are ordinary constraints, required by a rule of the mandatory quality rules in the configuration layer (changed by D-79 and D-86; see [the marker for settings](#the-marker-for-settings)).
  2. **Every change of a setting is a fact**, with history, actor, reason, and two times — through the base kind of action "change a setting", which requires the reason (D-79).
  3. A module's **examples cover the range** of its settings.
  4. **The value of a fact never holds logic.** Storing "price × 1.1" as a setting for the system to run would smuggle a rule into the kernel past proof and freezing.
- **And the reverse: the graph holds no particular data** of an organisation — a module does not plant Nusantara's warehouses as a choice list.
- **Guidelines for module authors** (from the [kernel–graph paper test](../../appendix/kernel-graph-paper-test.md); moved from the notes by D-90): values agreed with or sent to outside parties are stated as facts in the transaction itself, not computed again from lists that change; **a change for everyone is a rule**, not a mass of facts (it also saves load).

### Disciplines

*(D-52)*

| Discipline | Meaning | From |
|---|---|---|
| **1. No construct without its runner** | Every form enters the graph together with the mechanism that runs it. Each of the four new forms (reactions, read rules, mappings, agent workflows) **comes with its mechanism in v1**, or is not in the graph | PoC P2 |
| **2. One judge** | The check at freezing is the only judge. Studio, agents, and editors that want to "check first" **call the same judge**; no second checker can disagree | PoC P2: a second gate and a parallel linter failed |
| **3. Declarative, no code** | The graph holds no code that runs. **No form — the standard's or the system's — may run a text value as a formula or a command** (the standard's operations are closed; the four new forms must not open that door; added after case 10 of the [paper test](../../appendix/kernel-graph-paper-test.md)). Computation beyond the standard goes through **outside calculation**: the result enters as a fact with actor and approver (`conformance/13-outside-calculation.md`) | I-B1; the standard |
| **4. Readable by people and machines** | Every concept has a definition, with what it includes and excludes; nothing only a machine understands | The standard (CONCEPT-1, P10) |
| **5. A boundary both ways** | No logic in the kernel; no particular data in the graph | D-51 |

### Layers and boundaries

*(D-60)* Derived from three questions for each thing: is it a **source of truth** or **derived**; does it **change** or **never change**; **who** changes it.

| Thing | Truth or derived | Changes? | Changed by |
|---|---|---|---|
| A module draft | Neither: work in progress | Yes, often | Its author, with an agent |
| A frozen version (text and record) | **Truth** about a module's content | **Never** | No one; only new versions are added |
| The module set installed in a kernel | **Truth**: installation facts in the kernel (D-23, D-46) | Only added to | The person who installs, through C4 |
| The compiled model | **Derived** from frozen versions and installation facts | Rebuilt; may be dropped | The machine |
| Doors | Interface | — | — |

1. **Source and derived kept apart.** The graph has two sources only: **frozen versions** and **installation facts in the kernel**. The compiled model is derived: it may be dropped and rebuilt at any time and is never treated as truth, like a projection (I-A3).
2. **C2 holds and serves; C10 changes.** C2 owns the **store of frozen versions**, **the compiler**, the compiled models, and the **doors**. C10 owns the **draft workspace** and every move: draft → frozen → installed. The kernel records which set is installed from when.
3. **Drafts live in C10's workspace, not in C2's store** (option (a), chosen by Fareza). The store holds only what never changes, so fingerprints, copies, caches, and export stay simple. C2 can still **compile a draft** — for examples before freezing, for finding holes, for a scenario using a draft (D-40, D-57), and for agents reading a draft — but never stores it as a version. *Cost:* one more move at freezing, where the PoC kept drafts and versions in one folder.
4. **A double guard at freezing**, as in the kernel (D-44). **The one judge** is C10's freeze gate: completeness, examples, a person freezing. **C2's store re-checks integrity only**: the version did not exist before, its number follows the previous version, its fingerprint matches, its owner is right. A failure in the store is an **error** (a bug), never a rejection.
5. **One compiler** for drafts, frozen versions, examples, the freeze gate, and the running system, so that no second checker can disagree (D-52; the PoC's lesson).

```
draft (C10 workspace)
   │  frozen — the judge: C10
   ▼
frozen version (C2 store) ──┐
                            ├──► compiler (C2) ──► compiled model (in memory) ──► doors
installation facts (C1) ────┘
```

Tested on five situations (30–31 Oct 2026): authoring and freezing in Community OS; installing on an organisation's own servers with no connection (needs a **local store**, B3); a scenario with a draft over real data; a question about the past with past rules (a past set compiled again, B4); exporting a kernel (versions travel from the store; compiled models are rebuilt). Displays built by others and agents reach the compiled model only through the doors (B5; D-07).

### Module text

*(D-61)* Designed for **three readers only**: the compiler, people, and agents (Fareza: only this system exists, and the conformance tests check meaning, not format). The **meaning** stays exactly the standard's; the **format** is the system's choice (I-A1, D-59).

| Reader | What it really does | Needs |
|---|---|---|
| **Compiler** | Reads every module, all the time | An exact structure, easy to parse, with one meaning |
| **People** | Almost never read raw text: most authors are not programmers and work through an agent or the Studio; the person who freezes must see the content and the differences between versions | **Views**: readable cards and clear differences |
| **Agents** | **Read** to understand the logic; **write** through closed steps (writing raw files failed in the PoC) | To read, a compact text; to write, structured commands (tool calls) |

1. **The stored form is a structured document** (such as JSON or YAML; which one is decided in part F). Rule expressions were first stored as text in the standard's expression language; **changed by D-73: formulas are stored as a structured tree**, with the standard's notation as the default view.
2. **Views are generated from the structure, never stored as a source**: cards and differences for people (shown by the Studio or applications through the doors); a compact text for agents, perhaps close to the standard's notation. **Which view suits a language model best is tested in part D**, not assumed (Q-03).
3. **Writing goes through closed steps** (agents, the Studio); a developer may edit the document directly, since the judge is the same (D-60). A **translator from the standard's notation** is a tool, not the main path: for importing the standard's content (vocabulary, calculation library) and for running the conformance tests.
4. **One version = content + freeze record** (meaning + provenance, as an action carries the provenance of its facts). The freeze record is kept by the store (D-62).
5. **Every module states the versions of the forms it uses**, for permanence: the system's new forms will change over time, and a module frozen with version 1 of the reaction form must stay readable forever, as old facts do.
6. **The fingerprint is computed over the canonical form of the document** (fixed order and spacing), so the same document always gives the same fingerprint.

*Costs:* the source moves away from the standard's notation (meaning kept equal, proved mechanically by the translator and the conformance tests); developers may find a structured document less pleasant than the notation (a notation could later be offered as a way in, translated into the document); the view for agents is not yet proven. Answers Q-14.

### Module store

*(D-62)*

1. **The store is only ever added to**, like the kernel. It holds **versions** — content plus freeze record: number, when, who, previous version (CHANGE-3), fingerprint, modules used with their exact versions (CHANGE-14), versions of the forms used (D-61), the implementation that ran the examples (`form/08` §2.6); the transcript of steps and a conversation may be attached as evidence, not required (as D-35) — and **statements by the owner**: deprecated (with its replacement) and withdrawn (with its reason) (CHANGE-8 – CHANGE-12). Nothing is ever edited.
2. **Every module has one home, which gives its version numbers.** Numbers run in sequence without gaps (CHANGE-2); if one module could be frozen in two places, both could make "version 4". The home of a **community module** is the Community OS store; the home of an organisation's **private module**, its application included, is **that organisation's store**. **Freezing needs the home; reading and installing do not**, so a kernel never waits for Community OS in daily work (D-38). Freezing a community module needs a connection; freezing is rare.
3. **Two places, one mechanism.** The **Community OS store**: home of every community module and the catalog of the ecosystem. **The local store of every organisation**: copies of every version the organisation has used, and the home of its private modules; shared by its main, test, scenario, and example kernels. A version is kept **as long as something refers to it** (facts, installations, other modules) — for a version used to record facts, **forever**, since old facts must stay readable and an export carries it (D-41).
4. **From any source** (D-24), a package enters a local store after three checks: its fingerprint matches its content; its freeze record is complete; every module it uses is present or fetched with it. **A hole:** a fingerprint proves the content is **whole**, not that **its owner froze it**. In v1 the freeze record keeps the home and the fingerprint; signatures are decided with security in §4 (Q-27), a seam prepared now as for personal data (D-42).
5. **Deprecated and withdrawn** are recorded at the module's home — for a community module in Community OS's kernel (D-39) — and copied to local stores when connected. Installation refuses a withdrawn version (CHANGE-11). *Accepted:* an organisation long without a connection may install a version already withdrawn without knowing; the system warns when it connects again. Answers for the system the standard's open question on where these markers are recorded (`form/07` §8, question 1; CF-17).
6. **Private modules** use the same root; their owner is the organisation account, unique in the ecosystem (D-39); their home is **always the organisation's store**, even when drafted in Community OS, since drafts live in C10's workspace (D-60) (answers for the system `form/02` §8, question 2).

Tested on six situations (31 Oct 2026): a member freezes a community module; an organisation installs it a month later with no connection; an organisation freezes its application; a package shared through GitHub (whole, but not yet proved authentic); an owner withdraws a version many have installed; exporting a kernel. *For part F:* frozen versions named by fingerprint resemble the kernel's attachment store (D-34); one physical store may serve both.

### Compiled model

*(D-63)* Findings from first principles:

- **The unit must be a module set, not a module.** The meaning of a module depends on what is installed with it: "applies to" holds only where its module is installed (CONCEPT-7); an open computed property receives contributions from other installed modules (`form/06` §2.11); the standard's module set of a result includes the installed contributor modules (`form/06` §2.14).
- **A compiled model holds no organisation's data** — settings are facts in the kernel, secrets are in the vault, and the graph holds no particular data (D-51) — so organisations with the same set can share one model.
- **Many kinds of set live at once:**

| Kind of set | When it exists |
|---|---|
| The **current** set of a main kernel | Always |
| The **next** set | During the preparation phase of an installation (D-23) |
| The set of a **test kernel** | While the test kernel exists (D-40) |
| A **scenario's set with a draft** | While the draft is edited; each change makes a new set |
| **One module's own set** | When its examples run: examples run with the module set of that version, not the organisation's (`form/08` §2.6) |
| A **past** set | When a question is asked about a past *R* |

Decisions:

1. **The unit is one module set:** the installed versions and everything they use, named by a **set fingerprint** made from the fingerprints of its versions, a draft included.
2. **Compiling in two stages.** **Per version** — parse, check, index within the module — kept **forever** by the version's fingerprint, since a version never changes. **Per set (linking)** — "applies to" across modules, contributions, inheritance, the dependency index (which rule reads which property), the API schema — kept by the set fingerprint. Changing a draft compiles only the draft again and links again (speed measured later).
3. **A compiled model is a cache, not a store.** Models used by active kernels are kept in memory; others are built on demand and may be dropped; a model may also be cached on disk for a fast restart, still derived (D-60).
4. **Shared:** organisations with the same set use one model.
5. **Built** in the **preparation phase of an installation**, before the cut, so the cut only moves a pointer (D-23); **at start-up** for current sets; **on demand** for scenarios, examples, and the past.
6. **Which set is used.** **Writing** always uses the **current** set at the action's place in the order, backdated actions included (D-46; `form/04` §2.7). **Reading**, as a proposal for C3: by default **the set installed as known at *R*** (for *R* = now, the current set); **"with today's rules"** as an explicit choice, for restatements, always marked. The standard depends on the default: a projection for a past *R* "is never stale" (`form/06` §2.15) only if the module set is fixed at *R* too; the paper test's cases 3 and 11 (a message body produced again exactly; a regulator's report at the 30 Sep close that never changes) point the same way. **C2 decides only the mechanism:** any set can be compiled and served; the default belongs to C3 (CF-05, CF-08).
7. **The compiler must not change meaning.** A compiled model is a result of the module set **and** of the compiler's program, so fixing the compiler could change past answers with no module or fact touched. The meaning of every form version is frozen like an address; a change of meaning needs a new form version (D-61). **Mechanical test:** compiling every set ever used again with a new compiler must give an identical model, proved by the model's fingerprint. If the old compiler was wrong against the standard, the fix is a **visible event**, never silent.

Compared with other systems (31 Oct 2026): Salesforce keeps metadata per tenant in memory caches, current version only; Odoo builds a registry per database from all installed modules, rebuilt on upgrade; build systems (Rust, Bazel, Nix) compile units by fingerprint and then link; the Kafka schema registry keeps immutable schema versions cached by identity, old messages read with their writer's schema; **Datomic** keeps its schema in the log, so a database as of a past time carries the schema of that time — the direct precedent for decision 6; dbt and LookML compile per revision, with a separate compilation per developer. What none of them except Datomic does is answer a question about the past with the rules of the past: a mark of Uniti, to be designed with care. Much of this is proved only later (D-49).

### Compiler

*(D-64)* **A stable core, flexible edges.** Almost every change happens at the edges; the meaning hardly changes and may only grow.

| Source of change | How often | Touches meaning? |
|---|---|---|
| A new index or view for a caller (reactions, read rules, API, agents) | Often, always | No |
| Error messages and holes for authors and agents | Very often | No |
| Speed and memory | Sometimes | No |
| New forms of the system, new form versions | Very often while v1 is built, then rare | Yes, **only by adding** |
| The standard changes | Rare | Yes, only by adding (decision 0059) |
| The calculation library grows | — | **Does not touch the compiler:** the library is module content written only with the core operations, which are fixed and closed (`form/06` §2.5; `content/calc.md`) |
| A fix of a wrong meaning | Rare | **Yes — the dangerous one** |

**Five stages around one heart**, the pattern of modern compilers (LLVM, TypeScript, rust-analyzer):

| Stage | Task | Rule of change |
|---|---|---|
| 1. **Form readers** | One reader per form version; each translates its version into the current intermediate representation ("upgraded when read") | New readers are added; **old readers are never edited** |
| 2. **Intermediate representation** | The meaning, in one canonical structure; **the only thing fingerprinted** | **Only grows.** The one part that is hard to change later, like the kernel's log format |
| 3. **Checks** | Small checks, one per rule of the standard, each with its rule ID and a structured finding; **never stop at the first** — every hole is reported at once, as data (the PoC had 121 refusal codes) | Added often |
| 4. **Linker** | Per set: "applies to" across modules, contributions, inheritance, dependencies | Follows the standard's rules on module sets |
| 5. **Emitters** | One per caller: C4, C3, C9, C5, C6 (API and MCP), C7, C10, C11, C12, agents, views for people, the behaviour-change report (C7, C10, C11 added by D-90) | **Free**: they only read the intermediate representation and never change meaning |

**Robust:** never stuck on bad input (a half-done draft is compiled as far as possible, its holes reported as data); **deterministic** (no clock, no randomness, a fixed order); **incremental** (only what changed is computed again, as with stored queries in rust-analyzer); **tested in layers** — the conformance tests, the **fingerprint test** (every set ever used compiled again, identical), random input.

**Three kinds of change, three rules:**

| Kind | Rule | Mechanical proof |
|---|---|---|
| **Edge**: emitters, messages, speed | Free | The fingerprints of all old sets do not change |
| **Addition**: a new form or form version | A new reader; the intermediate representation extended without changing what exists | As above, plus examples for the new form |
| **Core meaning**: fixing a wrong meaning | **Never silent**: a visible event naming the sets affected and the results that differ | A report of the difference before and after |

**Pace:** while v1 is built, the core and the edges change daily; once v1 runs, the core is almost frozen and grows only with versions of the standard, while the edges keep following the components and agents.

- **The largest risk is the intermediate representation, not the compiler.** Box (c), "structure", for each form in part C **is the design of the intermediate representation**, one form at a time — where the care goes.
- **C3 reads the same intermediate representation** and must never interpret rules on its own (one judge, D-52); "meaning never changes silently" holds for the evaluator too.

### Doors

*(D-65)* Decided at the level of the shape only: the callers are not designed yet and the forms of content come in part C, so the concrete doors are **collected from box (d) of every form in part C**, closed at the end of part C, and refined when each caller is discussed — as the kernel's doors came after its content. **Collected by D-90**; see the table below.

1. **Nature:** **read only** — the model never changes through a door; every change goes through C10 (D-60). **Logical** — "the rules that read this property", not a query to run — so the inside may change without disturbing callers. **Deterministic.** **Every answer names the fingerprint of its module set**, since every computed value names its module set (`form/06` §2.14).
2. **Every question names its module set.** C2 **never reads the kernel**. "Which set does kernel *K* use at *R* (or at order number *N*)?" is answered by a **set resolver owned by C10**, which installs versions and so owns what "installed" means. It reads installation facts **directly from the kernel, with no model** — the mechanism code knows the addresses of the base module "System" (D-46), so finding the set needs no set first. For the **current** set it keeps a **pointer**, moved at the cut (D-63). *This adds C10 as a caller of the kernel's door 2* (D-48).
3. **Six kinds of door** (kinds, not the list):

| Kind | What | Main callers |
|---|---|---|
| a. Resolving a set | Kernel *K* at *R* or at order number *N* → a set fingerprint. *Offered by C10* | All |
| b. Asking by address | The card of a concept or property, a rule, a choice list, a module's record, the number of values of a property | All |
| c. An index per caller | Checks for C4; computing plans for C3; dependencies for C9; conditions for C5; the schema of the API and MCP for C6; read rules for C12; mappings for C11 | One each — the compiler's emitters (D-64); adding one is free |
| d. Comparing two sets | What changed, and the kind of change — computed, not stated by the author (CHANGE-5) | C10, for the behaviour-change report |
| e. Compiling on demand | A draft or a set → the model and all its holes, as data | C10, the Studio, agents |
| f. Views for agents | The whole map and a compact slice | Agents (part D) |

4. **Who may call directly.** **Components inside** — C4, C3, C9, C5, C6, C7, C12, C11, C10 — call directly (C7 added by D-90, since D-81, D-83, D-85). **Outside parties** — agents, displays, applications built by others — **only through C6 (API and MCP), and always through the read gate** (D-30). The kernel never calls the graph: the register of the number of values is written by C10 at installation (D-46).
5. **Reading the model itself.** The read decisions so far concern facts (D-25), but the graph is not all public: community modules are open in Community OS's catalog, while an organisation's private modules may hold a price formula or a credit rule that some employees, or an outside party's agent, should not read. **The seam now:** every reading of the model by an outside party already passes the read gate (point 4). **The rules** — which part of the model whom may read — were Q-28, answered by D-82: read rules over the meta view. Computing a result for someone without showing the formula stays possible.

**The concrete doors** *(D-90)*, collected when part C closed (2 Nov 2026) from box (d) of every topic and from [paper test B](../../appendix/graph-paper-test-b.md). Every one is read only, logical, and names its module set; all fall into the six kinds above, and no seventh kind was needed. They are refined when each caller is designed.

| # | Caller | Question | Kind | From |
|---|---|---|---|---|
| 1 | All | Which set does kernel *K* use at *R* or at order number *N*; the pointer to the current set | a (C10's resolver) | D-63, D-65 |
| 2 | All | The card of a concept, property, choice list, rule, kind of action, reaction, mapping, read rule, or workflow, with its labels by language | b | D-61, D-70 |
| 3 | All | A module's record: freeze record, modules used, form versions, deprecated or withdrawn | b | D-62, D-77 |
| 4 | All | The effective choice list of a list | b | D-68 |
| 5 | All | Unit → quantity, with the algebra of quantities | b | D-68, D-78 |
| 6 | C4 | For an action: which properties apply and are required; is *A* a descendant of *B* | c | D-70 |
| 7 | C4 | Does a value fit: the choice in the effective list, the unit, the direction | c | D-68 |
| 8 | C4 | The declaration of a kind of action — generic kinds and repeating parts included — and does an action fit it | c | D-71, D-81, D-85 |
| 9 | C4 | Which constraints must be checked for an action, which may be skipped, which read the action (its kind, task, and on behalf of included) | c | D-73, D-89 |
| 10 | C4 | Is a fact a change of a setting; which settings belong to the workflow running | c | D-79, D-83 |
| 11 | C4 | A workflow's fences: kinds of action and draft operations allowed, direct or proposal, limits and their settings, settings named | c | D-83, D-89 |
| 12 | C4 | The kind of action of an incoming mapping; the properties for "find (or create) the entity" | c | D-81, D-89 |
| 13 | C4 | The kind of an actor: *Person*, agent, or outside system | c | D-85 |
| 14 | C3 | Computing plans: typed formula trees, contributions per open property, levels | c | D-73 |
| 15 | C3 | Which part of a trace belongs to which readable thing | c | D-82 |
| 16 | C3 | A module's examples, with the module's own set | c | D-77 |
| 17 | C9 | Which rules, constraints, and projections read property *X* (both shapes of path) | c | D-73, D-78 |
| 18 | C9 | Which reaction conditions read *X* | c | D-80 |
| 19 | C9 | What read rules read, for changes of position | c | D-82 |
| 20 | C5 | A reaction: condition, time plan (a moment that can be computed, or periodic), once per, late, gather, consequence | c | D-80 |
| 21 | C5 | The condition behind a proposal, to compute whether it still holds | c | D-85 |
| 22 | C6 | The schema per concept and per reader | c | D-70, D-82 |
| 23 | C6 | One tool and endpoint per kind of action; the tools of a workflow | c | D-71, D-83 |
| 24 | C6 | Points of entry and their mappings; documentation for outside developers | c | D-81 |
| 25 | C6 | Hints of requirements from constraints | c | D-70, D-73 |
| 26 | C6 | The settings and the tool "change a setting" | c | D-79 |
| 27 | C6 | Web vocabulary through bridges (JSON-LD) | c | D-72 |
| 28 | C7 | The outside systems and names of secrets a set needs | c | D-81 |
| 29 | C7 | The workflow of a task or permission | c | D-83 |
| 30 | C7 | The concepts of actors, for mapping logins | c | D-85 |
| 31 | C11 | Outgoing mappings and their content plans | c | D-81 |
| 32 | C11 | Read rules for recipients | c | D-82 |
| 33 | C12 | The effective read rules per readable thing, parts of the model included through the meta view | c | D-82 |
| 34 | C12 | A workflow's read limits | c | D-83 |
| 35 | C12 | Personal data marks; the properties that refer to files | c | D-70, D-85 |
| 36 | C10 | The number of values per property, for the kernel's register | b | D-46, D-70 |
| 37 | C10 | The plan of chained installs; one version per module | c | D-77 |
| 38 | C10 | The effects shown apart before installing: reactions recording automatically, incoming mappings, workflows and their widening, openings on others' content and on personal data | c | D-80 – D-83 |
| 39 | C10 | The cycle check of reactions per set | c | D-80 |
| 40 | C10 | The defaults of settings to record at installing and at birth | c | D-79, D-88 |
| 41 | C10 | Mandatory checks: configuration modules only grow; an application holds every configuration module and changes no result | c | D-84, D-87 |
| 42 | C10 | The freeze gate: running examples, the map of coverage | c | D-77 |
| 43 | C10, agents | **Comparing two sets** — the behaviour-change report: reactions, mappings, openings, workflows widened, defaults | d | D-65, D-79 – D-83 |
| 44 | C10, Studio, agents | **Compiling on demand** — a draft or a set → the model and all its holes, mandatory quality rules and the Studio's warnings included | e | D-65, D-73, D-86 |
| 45 | Agents (through C6 and C12) | The whole map and a compact slice; cards; examples as teaching material; a workflow's letter of assignment — the form tested in part D (Q-03) | f | D-65, D-77, D-83 |
| 46 | Agents and people (through C6 and C12) | "What happens automatically?", "Which outside systems do we talk to?", "Who may see this?", "What may this agent do?" | c, f | D-80 – D-83 |

*Load:* called very often (C4 on every action), but answered from memory over a small model; in the load map of part F.

### Inventory of the graph

*(D-67)* The map for part C, checked against part B.

**Parts inside the content of a module**

| Group | Part | In short | From | Part C |
|---|---|---|---|---|
| Module | **Module header** | Module address; modules used with exact versions (CHANGE-14); versions of the forms used (D-61) | Standard, plus the form versions | C5 |
| | Examples as proof | Three kinds: compute, accept, reject (`form/08`) | Standard | C5 |
| Vocabulary | Concept card | Label, definition, includes, excludes, one parent (`form/04`) | Standard | C1 |
| | Property card | Value type, number of values, quantity and direction for numbers, personal data mark | Standard | C1 |
| | "Applies to", and required | | Standard | C1 |
| | Choice lists and choices | Open, closed, or code; a choice may be added to another owner's open list | Standard | C2 |
| | Bridges | Same as, broader, narrower, similar (`form/05`) | Standard | C3 |
| Rules | Computed property | Open or closed, with parameters (`form/06`) | Standard | C4 |
| | Contribution | To an open computed property of another module | Standard | C4 |
| | Helper | Including the calculation library | Standard | C4 |
| | Constraint | Yes/no rule with a rejection message | Standard | C4 |
| New forms of the system | **Reaction** (D-80), **mapping** (D-81), **read rule** (D-82), **agent workflow** (D-83) — all decided | Each with its runner in v1 | System | C7 |
| Candidate forms | **A marker for settings** — decided as a part of the property card, not a new form (D-79) | A mark and a default value | System | C6 |
| | **Kinds of action** — decided as a form (D-71) | Agents' fences, MCP tools | System | C1 |
| | Rules about the content of modules | Answered without a new form: the meta view (D-73) | System | C4 |

**Not new parts** — they use the forms above, discussed in part C8: message templates (computed properties); the calculation library (a module of helpers); units, currencies, languages (modules of code lists); the base modules; the Studio, the application, the birth package, the default vocabulary.

**Outside the content of a module** — never put into a module: the freeze record and the owner's statements, deprecated, withdrawn, and **"replaced by"** (the store, D-62); installation facts and the values of settings (the kernel; a setting's default is a part of its card, recorded as a fact at installation, D-79); secrets (the vault); drafts (C10's workspace). The standard lists "replaced by" among its relations (`form/05` §2.2), but also requires the deprecation marker to be an owner's statement, not an edit of the version (CHANGE-8), so in v1 it lives in the store with the marker. For **examples**, by contrast, the status "replaced" and its replacement are part of the module text of the new version (`form/08` §2.7; D-78).

Every root question of the [notes](#root-questions--starting-point-for-part-b-30-oct-2026) now has a part that answers it. Of the three candidate forms, kinds of action became a form (D-71); rules about the content of modules (D-73) and the marker for settings (D-79) needed none.

### Values

*(D-68)* Of the whole form of values (`form/03`), only two things are **content of the graph**: **choice lists** and **the list of units**. The seven value types are form, held by the compiler; quantity and direction are parts of the property card (C1); time and references are decided in the kernel (D-43 – D-45).

1. **Values follow the standard fully** — a zone where the standard defines the result (I-A1, D-59).
2. **Four boxes for choice lists.** (a) **Text:** a list card — address, kind (open, closed, code), label, definition, choices; an added choice to another owner's open list, addressed in the adding module; the lists of units and currencies imported from the standard's content through the translator (D-61). (b) **Check at freezing:** a complete card (VALUE-19); a kind stated (VALUE-12); no choice added to another owner's closed list (VALUE-13); code-list names exactly the outside codes (ADDRESS-2); against the previous version: closed may become open, open may not become closed, a code list may not be opened (VALUE-15). (c) **Structure:** **the effective choice list is computed at linking, per set** — the list's own choices plus the choices added by installed modules, since an added choice applies only where its module is installed (`form/03` §2.6); the unit list becomes a map from unit to quantity, **with compound units and the algebra of quantities** — IDR/day, IDR/USD, money/money, a duration divided by `1 day` (D-78, from paper test A). (d) **Doors:** C4 — is the choice in the effective list (VALUE-14), does the unit fit the quantity (VALUE-5), is a value with no direction not negative (VALUE-18); C6 — choices and units for the schema; C3 — the unit of a number; agents and people — cards with labels.
3. **Units and quantities are a content module** (`uniti/unit`), imported from the standard's content — in the **configuration layer**, since the compiler reads it (D-85).
4. **Guidelines for module authors** on three common needs, all writable today: **packaging units** ("2 cartons", 24 bottles per carton, differing per item) — a pure number, a "packaging" choice from an open list, and "units per carton" as a **fact per item** in the kernel, with the base quantity computed by a rule; the cost is losing the automatic unit check for that number; **ordered choices** (low, medium, high) — a helper turning a choice into a rank; **text length limits** — not writable (no core operation), and really needed at integrations, so handled by the mapping form (part C7). *Changed by D-73: writable with text operations; the mapping form does not handle them (D-81).*
5. **Candidate findings:** packaging units (CF-18), ordered choices (CF-19), a text length operation (CF-20). Packaging units and ordered choices were revisited in [paper test A](../../appendix/graph-paper-test-a.md) and **extended** (D-78), replacing the first two guidelines of point 4:
   - **Packaging units, by analogy with currency.** Currencies already work so: units differ, adding them is a mismatch, converting needs a **fact** (the exchange rate). A quantity **"count"** has units from an **open list** (carton, box, bottle — annotations, like UCUM's `{carton}`), so adding cartons to bottles is a unit mismatch the compiler catches; conversion reads **a fact per item** ("24 bottles per carton") through a library helper like `convert_money`. The unit check is restored; the standard's closed code lists are untouched.
   - **Ordered choices.** A card part **"ordered"** on **closed** lists only, the order as listed, allowing `<`, `≤`, `>`, `≥` between choices of the same list. Open lists stay unordered: a choice added by another owner has no place in the list owner's order. Status transitions need no order — they are kinds of action plus a constraint (D-71).

Three goal questions: **held?** yes — the three gaps each have a way; **easy?** agents and people choose from labelled effective lists, and units are checked automatically; **impact?** direction and units prevent the most invisible mistake, a reversed sign, which is the basis for trusting numbers the system computes.

### Concepts and properties

*(D-70)* The root questions *what kinds of things exist* and *what can be said about them* are answered by a small, complete set of primitives: concept cards; **standalone** property cards; "applies to" (and required), which assembles properties onto concepts, **other owners' included**; type and role; the check per action (`form/04`). A strong foundation, tested in thirteen domains, and a zone where the standard defines the result: **followed fully** (I-A1).

**Four boxes.** (a) **Text:** concept cards, property cards, and "applies to" statements with required or not, written in any module. (b) **Check at freezing:** complete cards (CONCEPT-1, CONCEPT-3 – CONCEPT-5, CONCEPT-17, CONCEPT-20); one parent with no loop (CONCEPT-9, CONCEPT-10); required only by the concept's owner (CONCEPT-8); two domains for the vocabulary (CONCEPT-2); against the previous version, a change of meaning needs a new address (CONCEPT-21) and "made required" is reported apart (CONCEPT-22). (c) **Structure, per set:** the concept tree with all ancestors; **the effective properties per concept** — its own, inherited, and added by installed modules; **the effective required list**; for every reference, the concept referred to with all its descendants (VALUE-16); the personal data mark; labels by language; the number of values per property. (d) **Doors:** C4 — which properties apply, which are required, is *A* a descendant of *B* (CONCEPT-6, CONCEPT-18, CONCEPT-19); C10 — the register of the number of values for the kernel (D-46); C6 — a schema per concept; redaction and C12 — the personal data mark; **agents — the concept cards, their main material for understanding the organisation**.

1. **The personal data mark belongs to a property, not to whose value it is**: the tax number of a sole trader is personal, that of a company is not; the standard's own example marks "name" as personal, though company names are not. **Guideline:** mark "yes" when **any** possible owner of the value can be a person — more protective; the cost is small (kept out of technical logs, redactable with reason and approval, D-42, D-55). Candidate finding: a mark that depends on the owner's type (CF-21). **The system extends here when a real need appears** (D-75, under D-74); not urgent.
2. **A requirement tied to a role** ("a customer must have a tax number") is a **constraint**, since a customer is a role (CONCEPT-13). For ease, the compiler knows which properties each constraint reads, so C6 can give agents and applications a hint — "the tax number is needed when this party is used as a customer" — with no new form.
3. **A more specific entity found later** (recorded as Organization, always a hospital): a correction of its type to the child concept; the child inherits every property and references asking for the parent still hold, so the safe rule for type corrections (D-44) passes. A guideline, no new mechanism. Becoming more specific over time is a role or a status, not a type.

### Kinds of action

*(D-71)* **A new form: the kind of action**, a minimal declaration. Judged by the three goal questions: **held?** yes without it — acts are event concepts, status changes are facts with constraints; **easy?** weak without it — MCP could offer only a general "add facts" or "create X" per concept, with no natural tool for "approve an order" or "cancel an order", for agents or buttons (Palantir makes each action type one MCP tool); **impact?** weak without it — an agent's fence is far clearer as "may *receive goods*, may not *approve orders*" than as a list of properties, and testimony keeps only a free-text action name, so patterns of work cannot be analysed, though they feed the learning loop (Q-26). The need lies in ease and impact, two of the three goals, so it belongs to the foundation. Not in the standard (searched 30 Oct 2026: the action name is free text, FACT-22).

| Part of the declaration | Example "approve an order" |
|---|---|
| Address, label, definition | `nusantara/sales/approve_order`, "Approve an order" |
| Entities created or touched | One sales order |
| Parts given by the caller | The order; a note (may be empty) |
| Fixed facts stated | Status = approved |

**Generic kinds of action** (added by D-85): a part of the type "which property", limited to settings or to any property — only in the configuration layer ("change a setting", "restore the previous value").

**Repeating parts** (added by D-81): a part given by the caller may be a **repeating group** with parts of its own — the lines of an order — for incoming mappings and MCP tools alike.

Constraints that read the action may read its kind (D-89), so a status can be allowed to change only through a given kind of action.

**Three fences:** (1) **it judges nothing** — constraints remain the judge; C4 only checks that an action fits its declaration; (2) **no steps and no order** — it states only *what* is recorded together; flows stay computed status plus constraints; (3) an action **carries the address of its kind**, an opaque label to the kernel, as a request key is.

**Four boxes.** (a) **Text:** the declaration above. (b) **Check at freezing:** its concepts and properties exist in the module set and apply; its fixed facts fit their properties; the caller's parts are properties that apply. (c) **Structure:** an index per kind of action — concepts, parts, fixed facts — and the constraints that read what it touches. (d) **Doors:** C4 (does the action fit its kind); **C6 — one MCP tool and one API endpoint per kind**; C5 — reactions "when *goods are received*"; C12 and workflows — **agents' fences by kind**; the action name in testimony, structured.

**Agents act only through kinds of action** at the outside doors; the general door "add facts" stays for imports, migration, and authorised people (D-26). Candidate finding: CF-22.

### Relations and bridges

*(D-72)* Two kinds of connection: **between entities** — facts with references in the kernel (decided); **between content** — structural relations are card parts (C1, C2), "replaced by" lives in the store (D-67), and **bridges** (same as, broader, narrower, similar) are content of the graph (`form/05`).

1. **Kept as the standard defines them** (D-74). Connections between entities need no new part of the graph: one to many (references, read backward through door 10, D-56); many to many and relations with their own data (references with many values, or a linking entity); trees and hierarchies (references to the same concept plus bounded recursion, level 3); roles that come and go.
2. **Four boxes for bridges.** (a) **Text:** on the card — kind, the target's address or IRI, a note on the difference. (b) **Check:** a permanent address or IRI (RELATION-8); the same kind of content when the target is in the store, a warning otherwise (RELATION-12); a warning for similar, broader, or narrower with no note (RELATION-10), and for vocabulary content with no bridge to an outside standard (RELATION-11). (c) **Structure, per set:** the graph of bridges **from installed modules only** (RELATION-5), indexed both ways for searching while its meaning stays one way, each bridge with its author. (d) **Doors:** agents (finding equal or related content; importing); people (cards); C6 (an emitter for web vocabulary). **C4 and C3 never use bridges**, since a bridge never affects a result (RELATION-9).
3. **Importing outside ontologies always leaves a bridge to the source** (for example "same as schema.org/Person"), so the origin is traceable and its author recorded; the import tool belongs to part D and C10.
4. **An opportunity for C6:** through bridges to schema.org, the doors can emit data in **common web vocabulary (JSON-LD)**, readable by search engines, other agents, and other systems — one more emitter (D-64).
5. **Duplicate entities** (one customer recorded twice) have no form: bridges join content, not entities (CF-15). Merging belongs to the facts — correcting references, helped by door 10 — so it is a question for C4 (Q-30).
6. **Guideline:** "same as" between two number properties only when their unit conventions are the same; otherwise "similar" and a rule that converts (answers for the system `form/05` §8, question 2).

Three goal questions: **held?** every shape of connection between entities has a way; **easy?** imports keep their origin, and agents find equal content across authors and propose joining it; **impact?** no silent merging — a joint report is an explicit rule — and data readable by the wider web.

### Calculation rules and constraints

*(D-73)* **Three kinds of number** (`form/06` §2.1) are the boundary of the foundation: **derived** (a rule in the graph; the result is not a fact), **decided** (a fact, with its actor), **estimated** (a fact, with a machine or AI as actor and an approver). This boundary keeps the promise that **AI never owns a number** (D-32).

1. **Keep, extend, propose** (D-74): every result the standard defines stays identical — its conformance cases are a free test suite — and the language is extended where it has holes.
2. **v1 supports all three levels and goes beyond.** Only conformance level 1 was asked when this was decided (D-13; raised to all three levels by D-75), but the standard refuses to install a module whose rules are above an implementation's level (ROADMAP §3), so FIFO, bills of materials, and medians would not install. The official conformance claim stays at what has been passed. **Extensions:**

| Extension | Opens | Note |
|---|---|---|
| **Level 4: bounded iteration** — repeat a step until a condition holds, with a written limit of steps | IRR, solving an instalment, goal seek, Newton's method | Deterministic, and certain to finish |
| **Text operations** — length, cut, join, contains | Format checks, document numbers, length limits (changes D-68, guideline 3: text limits become writable) | |
| **Roots, exponent, logarithm, trigonometry, with a written precision** | Geographic distance, continuous compounding, statistics | The precision must be written, since the result is not an exact decimal |
| **Descending order; a filter over an intermediate collection** | | Named in the standard's open questions (`form/06` §8, question 3) |

**Entry conditions for every new operation:** (1) **deterministic**; (2) **certain to finish** — every repetition has a limit; (3) **no hidden choice of method** — choices of method go into a library as content; (4) **never runs text and never reads the outside world** (D-52); (5) **no AI inside a rule** — an AI result is an estimated fact. Each new operation has a form version (D-61), examples, and is proposed for v0.2 when proven.
3. **The boundary for leaving the system** (Fareza: as little reliance on outside systems as possible): a result that is **single and exact** (IRR, distance, tax, cost of goods) **must be inside**, as a rule — if the language cannot yet write it, **the language is extended**; a **judgement, estimate, or search** (forecast, risk score, best schedule) is a fact with actor and approver; what **comes from the outside world** (a bank's exchange rate, a tax office's validation, a sensor) is a fact through the doors. Outside calculation is no longer an escape for what can be computed; every exact need not yet writable joins a **backlog of the language**, the material for extensions and for v0.2.
4. **Formulas are stored as a structured tree** — the exact meaning, fingerprinted — **changing D-61, decision 1**, which stored expressions as text. **The default view is the standard's notation** (its meaning is defined and it matches the conformance tests); other views can be added later without touching meaning, such as a spreadsheet-like view for business people or an explanation in Indonesian. Agents write through tools, in structured form. *Weighed and not chosen as the stored form:* the standard's notation as text (needs its own parser, no gain); a spreadsheet style (familiar syntax brings wrong expectations of meaning — empty is 0 in Excel, while here empty and "not computable" differ); CEL or FEEL (no two times, units, direction, or "not computable"; the functions must be built anyway).
5. **Four boxes.** (a) **Text:** a card plus the formula tree; for a computed property, parameters and open or closed; for a constraint, the rejection message. (b) **Check:** value types, quantities, and directions make sense (`form/06` §2.10); **a warning on comparisons with an optional property not guarded by `exists`**, which make a whole result not computable (D-78; the standard's finding A32); every name refers to a module with its exact version (CALC-17); contributions match type, quantity, and direction; contributions are combined independently of order; the level of every rule computed; a complete constraint card with its message; the required examples present. (c) **Structure:** typed formula trees; **the dependency index** (which rule reads which property), recognising **two shapes of path** (D-78): a **forward path** (`this.contract.monthly_salary` — a change on the contract affects every employee that refers to it, found through kernel door 10) and a **reverse selection** (`all(JournalLine, b: b.journal = this)` — a change on a line affects the journal it names); without both, C4 would re-check every entity of a concept at every time touched (`form/06` §2.12 step 2); the level per rule; **the contributions per open property, per set**; the constraints per concept; a mark for constraints that read the action. (d) **Doors:** C3 — computing plans; C4 — which constraints must be checked for an action and which may be skipped (decision 0047 of the standard); C9 and C5 — dependencies; C6 — hints of requirements from constraints; agents — formulas with their definitions.
6. **Rules about the content of modules (answers Q-29) — a meta view, no new form.** The compiler emits the intermediate representation as entities and facts of a fixed **meta vocabulary** (the property `price` is an entity of type *Property* with facts *value type = number*, *quantity = money*). The Studio's rules ("every number property has a direction", "every concept has examples from two domains") are **ordinary constraints and computed properties** in the Studio module (those that refuse freezing in the mandatory quality rules of the configuration layer, D-86), run by the one judge over the meta view of a draft (D-52, D-66). Precedents: SQL's `information_schema`; Datomic's schema as data. **Impact:** the PoC's diagnoses of graph health become content, and agents analyse the organisation's logic with the same tools. *Limits:* read only, not testimony, one per set or draft; the meta vocabulary must be very stable — a module of the configuration layer (D-85), its detail with the intermediate representation. A rule such as "a discount formula is reviewed by finance before freezing" is about **who may freeze**: C10's permissions.
7. **Rejections that say where** (D-78, an extension): a rejection names the action's time (`form/06` §2.12), not the day that failed inside the rule (paper test A: rejected at 15 Oct, short on 21 Oct; the standard's finding A30). The rejection also carries **the place it failed, from the trace**, and a constraint's message may hold **values** from it ("short on 21 Oct").
8. **Guidelines from the standard:** a result reported outside is recorded as a fact about the report (`form/06` §2.16); one event is not recorded in two modules, or contributions count it twice (ROADMAP §5).
9. **Reading the action, extended** (D-89, from [paper test B](../../appendix/graph-paper-test-b.md), F7): a constraint that reads the action may also read **the kind of action**, **the task**, and **on behalf of** — the system's parts of an action (D-43, D-71) — beside the actor and the approver (`form/06` §2.12). The workflow and the subject of a task are read as ordinary facts of the task, an entity in System. Only in constraints that read the action, so they are checked only for the entities it touches; labels and references, never text that runs; an example states them as it states the actor (D-88); a form version of its own, and proposed to the standard with CF-10. It opens permissions for agents per workflow, status changes only through a kind of action, and rules per party represented.

Three goal questions: **held?** every need has a way — inside as a rule, extending the language when needed, or as a fact when it is a judgement or comes from outside; **easy?** a rule is read like a property, every rejection names its rule, module, version, entity, time, and message, and permissions and status changes are ordinary constraints; **impact?** assembly by many authors through contributions; the dependency index is one investment for four uses (speed, C9, reactions for *Notice*, the behaviour-change report for *Anticipate*); rejection records feed agents' learning. *Costs:* level 4 and precision make C3 much harder; a stored tree needs good generated views for review.

### The module as a whole, and its examples

*(D-77)*

**The module header** answers "who is this module, and what does it depend on?" (a) **Text:** the module's address (which names its owner); the modules used, each with its exact version (CHANGE-14); the versions of the forms used (D-61); a mark **"application"**, since its rules differ — private, it only assembles and adds no meaning, and no module may use it (D-39). (b) **Check:** every version used is exact; no draft referred to (CHANGE-4); no withdrawn version used (CHANGE-11), a deprecated one warned (CHANGE-10); **the module's own chain of dependencies holds no two versions of one module** — "one version per module" applies at freezing too, not only at installation; the owner matches whoever freezes (D-62). (c) **Structure:** **the module's own set**, with its fingerprint, since its examples run with it (`form/08` §2.2, D-63). (d) **Doors:** C10 — the plan of chained installs; everyone — the module's record.

**Examples** have three functions: **proof** (a rule gives what its author states), **contract** (a change of version is known before installing), and **teaching material** in the words of a business owner, for people **and for agents**. (a) **Text:** kind (compute, accept, reject), title, explanation, starting facts, question or action, expected result, domain, time zone, status (active or replaced, with the reason) (`form/08` §2.2). (b) **Check at freezing:** the required examples exist (`form/08` §2.5); every active example passes with the module's own set; every example of the previous version runs again, and one that fails is fixed or marked replaced with a reason and **reported as a behaviour change** (`form/08` §2.7); no real personal data (PROOF-9). (c) **Structure:** the examples per module and **a map of coverage** — which rules have no example — writable as content through the meta view (D-73); run in example kernels (D-40). (d) **Doors:** the freeze gate (running, coverage); the behaviour-change report; C3 runs them; **agents — examples as teaching material**; people — "this is how the module behaves".

Gaps, under keep, extend, propose (D-74):

| # | Gap | Stance | Decision |
|---|---|---|---|
| 1 | The system's new forms have no kind of example | Extend | Every content that holds logic proves itself (`00-principles.md` P9), so each new form gets its kind: reactions ("facts + an action or a time → fires or not", CF-02), read rules ("reader *X* sees or not"), mappings ("message in → action", "facts → message out"), kinds of action ("a call → the facts recorded"), agent workflows ("the agent may or may not"). Detail in part C7 |
| 2 | Examples for a helper with no concept (`form/06` §8, question 10) | Extend | A direct example: "call with these values → this result" |
| 3 | An action in an example cannot carry its source or reason, so FACT-19 – FACT-21 cannot be tested (decision 0058, a known gap) | Extend | The structured stored form carries them, closing the known gap |
| 4 | Examples for bridges (`form/08` §8, question 3) | Keep: not needed | A bridge never affects a result (RELATION-9) |
| 5 | Large examples and data generators (`form/08` §8, question 2) | Not examples | Examples stay small; generators of synthetic data are **a tool for test kernels** and load tests (D-49), not part of a module |
| 6 | Who runs the examples at freezing (`form/08` §8, question 1) | Answered | The module's home always runs them, and the freeze record names the implementation (D-62); authenticity of packages is Q-27 |

- **An agent never proves itself.** The standard warns that an expected result must be computed **without running the rule** (`form/08` §2.5); the risk is far greater when **one agent writes both a rule and its expected results**. The expected results of examples written by an agent stay **proposals until a person agrees**, or are computed by another session that does not see the rule (as in the PoC, and the independent check in the [notes on agents](../2-architecture.md#agents-notes)). The procedure belongs to C10 and the Studio; the principle is fixed here.
- **An organisation's examples as acceptance tests** (extends `form/08` §2.8). In the **preparation phase** of installing a new version (D-23), **the examples in the organisation's application run against the next set**; those that fail are shown **before** installing, with the behaviour-change report — acceptance tests as content, with no code.

Three goal questions: **held?** every form holding logic can be proved, the new ones included (gap 1); **easy?** examples are the most natural way for people to say what they want — "if the facts are these, the number must be this": a person gives examples, an agent writes the rule, the judge proves it (specification by example); **impact?** change becomes safe (contracts and behaviour changes known before installing); organisations hold their own acceptance tests; agents get their best teaching material; the learning loop uses them in its step "test in a scenario" (Q-26).

### The marker for settings

*(D-79)* Root question: **which values may an organisation adjust, without a module of its own, to tune how a module works — and how are their changes guarded?** Settings as facts are the most recommended way to adjust a module ([§2](../2-architecture.md#module-lifecycle), D-39), so they are a main path, not a side one.

**Kept.** The standard has no notion of a setting (searched 1 Nov 2026), but gives almost every part: a setting is an ordinary property whose values are facts with history and two times; who may change it, its bounds, and approval are ordinary constraints (`form/06` §2.12, "Reading the action"); a value for the whole organisation is read through a single entity, as the standard reads exchange rates (`single(all(ExchangeRate))`, `content/calc.md`).

**Holes:**

| # | Hole | Consequence |
|---|---|---|
| 1 | The system cannot tell which properties are settings | The freeze judge cannot require their guards; displays and agents cannot list what can be adjusted; the gate cannot treat their changes apart |
| 2 | No default value | Until a value is set, a rule reading it is not computable, and a constraint that is not computable is treated as not met (`form/06` §2.12 step 5): with no approval limit set, **every purchase without an approver is rejected** |
| 3 | Two pitfalls of the standard's mechanics | Decision 8 |

Decisions:

1. **A part of the property card, not a new form.** Two card parts: a mark **"setting"** and an optional **default value**. **The marker judges nothing**, as kinds of action (D-71): constraints remain the judge.
2. **Who may change a setting and its sensible bounds are ordinary constraints.** That every setting has them is **a rule of the mandatory quality rules** in the configuration layer (changed by D-86; first written as a rule of the Studio module), run by the one judge over the meta view (D-66, D-73) — no new check in the compiler. Changes guard 1 of [the boundary with the kernel](#the-boundary-with-the-kernel).
3. **Defaults are recorded as facts at installation**, in the installation action, with the person who installs as actor, valid from the installation's valid time, and shown in the preview before installing (D-23); only for settings that have no fact yet. *Why:* the standard's reading stays whole — a result never depends on a value that is not a fact; the history says where a value came from; results stay the same after an export. *Not chosen:* the compiler or the evaluator reading the default from the card, which would give results that differ from the standard's for the same facts. A default changed in a new version does not change organisations that set or received the old one (I-A11); it is reported as a behaviour change. **Settings per entity** (minimum stock per item) get no default at installation; guideline: the rule falls back to a setting for the whole organisation when the value is empty, guarded by `exists` (D-78).
4. **Agents with no person present:** an advance approval covers the change of a setting **only if it names that setting explicitly** — closed unless opened, as read rules (D-25). Approval at once, or later through a proposal, always works (D-21). A person who may change a setting alone needs no approver (FACT-20).
5. **Changes go through one base kind of action, "change a setting"**, with **a reason required** — an extension: the standard requires a reason only for correction, retraction, and redaction (FACT-21). Agents act only through kinds of action (D-71). Its place: the base modules (part C8).
6. **"This organisation" in rules:** a helper in the base module System returns the organisation's own entity — writable today, with no extension of the language. The organisation's own entity has a concept of its own, apart from the *Organization* used for customers and suppliers — decided in part C8 (D-85).
7. **A preview of a change (impact):** the graph answers "which rules read this setting" from the dependency index (D-73), and a change can be tried first in a scenario kernel (D-40). The procedure belongs to C10 and displays, not to the graph.
8. **Two pitfalls, as guidelines for authors**, warned by Studio rules:
   - **A constraint on state that reads a setting** (one that does not read the action): changing the setting re-checks every entity of the constraint's concept at every later time (`form/06` §2.12 step 2), and the change may be rejected — "no negative stock" switched back on is rejected while any item is negative. Chosen knowingly, or written as a rule that reads the action, which is checked only for the entities the action touches (step 1).
   - **A rule that reads a setting at the asked time instead of the event's time:** a rate policy changed on 1 December would change October's rentals as known now. Read it at the event, for example `at(this.term.start, …)`.
9. **What is not a setting:** terms agreed with an outside party (a policy's coverage and cap) are facts in the transaction (a guideline in [the boundary with the kernel](#the-boundary-with-the-kernel)); a change for everyone required by law or a regulator is a rule, in a new version (D-51).

**Correction of the [kernel–graph paper test](../../appendix/kernel-graph-paper-test.md), case 2, edge B.** Lowering the approval limit with an earlier valid time is **accepted**, not rejected: an approval rule must read the action (it reads the approver), so it is checked only for the entities the action touches (`form/06` §2.12 step 1), and a change of a setting touches only the organisation's entity. Old orders are not judged again — the right behaviour, since an approval is judged at the time of its action. Many actions are re-checked only through constraints on state (decision 8).

Tested on seven cases (1 Nov 2026):

| Domain | Case | Result |
|---|---|---|
| Organisation (conformance O2) | A purchase approval limit, a constant 10,000,000 in the standard's example | ✓ A setting with a default of 10 million; lowered with an earlier valid time, accepted; old purchases not judged again |
| Rental (conformance S2) | Rate policy A or B | ✓ A choice from a closed list, legitimate since it only selects ([paper test A](../../appendix/graph-paper-test-a.md), F6); read at the rental's start |
| Inventory (built on P4's stock constraint) | "Negative stock allowed": yes or no | ✓ with care: a constraint on state, so switching the ban back on is rejected while an item is negative — chosen knowingly |
| Payroll (built on G3) | An overtime factor for the whole organisation | ✓ Read at the salary's period, not at the asked time |
| Clinic (conformance C1) | Coverage 80%, cap 10 million | ✓ **Not a setting:** terms of the policy, facts in the transaction |
| Insurer | A tariff changed by a regulator | ✓ **Not a setting:** a rule, a new version |
| Integration | A Stripe account | ✓ A text setting; the key stays in the vault (D-27) |

**Four boxes.** (a) **Text:** on the property card, the mark "setting" and an optional default value. (b) **Check at freezing:** by the compiler — the default fits its property (value type, unit and quantity, choice list, direction); a computed property cannot be a setting. By the mandatory quality rules over the meta view (decision 2, D-86) — every setting has constraints on who may change it and on its sensible bounds. By Studio warnings (advice, D-86) — examples cover every choice of a setting that selects among rules, and its bounds; the two pitfalls. Against the previous version: a changed default or marker is reported as a behaviour change. (c) **Structure, per set:** the list of settings with their defaults and concepts, and for each setting the rules that read it (from the dependency index). (d) **Doors:** C10 — the defaults to record at installation; C4 — is a fact a change of a setting (for advance approvals); C6 — a view of settings and the tool "change a setting"; agents and displays — what can be adjusted and what it affects.

Three goal questions: **held?** every kind of setting — for the whole organisation, per scope or entity, selecting among declared rules — has a way, and the boundary with contract terms and rules holds; **easy?** defaults, so that a module works at once after installing; a list of what can be adjusted; a reason recorded; a preview of the effect; **impact?** organisations tune modules safely without modules of their own, agents tune within clear fences, and changes of behaviour are seen before they happen. Candidate finding: CF-28.

### Reactions

*(D-80)* Root question: **what must happen when something happens, or when a time comes?** The graph already states what is true (calculation rules) and what must not happen (constraints); a reaction states what must be **done**.

- **Three triggers**, from the two times: an **action** changes what is known; **time passes** while the facts stay; **knowledge arrives late** — a condition was true in the past and is learned now.
- **Everything the system can do reduces to an action through the write gate**, plus an outgoing effect when it leaves the system (D-22): telling someone outside an application, waking an agent, calling an outside system, recording facts.
- **Not reactions:** what can be computed — a status "overdue", depreciation (derived, `form/06` §2.1), a notice inside an application (D-22) — is a calculation rule; what must not happen is a constraint (settled in the log).
- **A reaction travels through many components** ([§2, main path 3](../2-architecture.md#main-paths)): C9 names the conditions an action touches; C5 judges "from no to yes" and holds the clock; C3 computes the condition; C4 records the reaction's action; C11 sends; C7 gives a woken agent its one-time permission; C12 limits what the agent reads; C10 checks at freezing and installing. Most are not designed yet, so this decides **the form, and what those components need from the graph** (CLAUDE.md §8.12).

**Kept:** reactions proven in v1 first (D-16); outgoing effects as two facts, the body not stored (D-22); the installer's advance approval, the list of effects, and the baseline at installing (D-23); waking an agent with one task and a one-time permission (D-26); agents act through kinds of action (D-71); no form runs text, no AI inside a rule (D-52, D-73); a kind of example for every new form (D-77); main path 3 — a reaction runs after the action that set it off is stored, its actor is the reaction and its approver the installer, and a rejected action is not retried.

**The form.** It revises the form proposed in the [reactions paper test](../../appendix/reactions-paper-test.md) §2.

| Part | Content | Example | Required |
|---|---|---|---|
| **Card** | Address, label, definition; the concept watched | "Propose a reorder", for every stock point | Yes |
| **Condition** | A yes/no rule in the ordinary rule language | projected stock < reorder point | Yes |
| **Consequence** | **One** thing to do, naming one of three: a **kind of action** (recording facts, a proposal included), an **outgoing mapping** (e-mail or an outside system), or an **agent workflow** (waking an agent); its parts filled by formulas | wake the workflow "purchasing agent" | Yes |
| **Once per** | When it may fire again | once per stock point, armed again when the condition becomes no | Default: per entity, while true |
| **Late** | When it is learned that the condition was true in the past: *current only* / *fire marked* / *skip* | fire marked | Default: current only |
| **Gather** | A time window and a grouping key | 15 minutes, per supplier | No |

The acts the mechanisms record for a reaction — starting a task, the decision to send, its result — use base kinds of action in System (D-89).

Removed from the paper test's form:

| Before | Now | Why |
|---|---|---|
| `evaluate` (on actions, on time at a given hour) | **Derived by the compiler** | The compiler knows whether a condition depends on time; "not before 08:00" is written in the condition |
| Several consequences per reaction | **One consequence** | Simpler to check, record, and approve; two consequences are two reactions on the same condition |
| `tools` for the agent | The **agent workflow** | An agent's fences belong to workflows and kinds of action (D-26, D-71) |
| `call` an outside system | An **outgoing mapping** | D-27 |
| `notify role` | An **outgoing mapping** to e-mail or a notice channel | A notice inside an application stays a calculation rule (D-22) |

- **Late and gather are fixed options** of the form, not freely written; more come only with a new form version (D-61). Answers Q-12.
- **Five fences:** (1) **judges nothing** — the action of a consequence is judged by constraints, like a person's; (2) **no steps and no order** — one consequence; reactions connect only through facts, and their cycles are checked before installing; (3) **does not read the clock** — C5 holds it (`form/06` §2.7); (4) **never taken back** — a firing stays recorded; one set off by knowledge later corrected goes on a list for agents (paper test F8); (5) **records facts only through a kind of action** — the Studio warns when what is recorded could be computed (paper test F1).
- **Approving reactions that record facts automatically** (answers Q-11): at freezing, the module owner, as for all content; at installing, the person who installs sees the list of all effects, with **automatic records shown apart**, and gives the advance approval by installing (D-23); at run time, constraints judge every action, and a change of a setting needs its name in the approval (D-79). No new role or rule.

**Four boxes.** (a) **Text:** the form above; formulas as trees (D-73). (b) **Check:** per module — the condition is yes/no; the consequence exists in the set and its parts fit; the keys of once per and gather make sense; late is one of the fixed options; examples of the kind "react" exist. **Per set**, when an application is frozen and when installing — **a cycle check**: reactions that record automatically must not set each other off without end; refused unless a person is in the loop (a proposal) or a limit per period is stated (CF-04). Studio warnings: recording what could be computed; a condition reading a setting at the asked time (D-79). Against the previous version: reactions added, changed, or removed are reported as behaviour changes. (c) **Structure:** per reaction — what its condition reads (the dependency index, both shapes of path, D-78); whether it depends on time and how — a moment that can be computed (a due date + 1 day) or periodic checking (paper test F7); what its consequence writes. Per set — a map of reactions (reads → writes) for the cycle check, and the list of all effects. (d) **Doors:** C9 — which conditions read property *X*; C5 — the condition, its time plan, once per, late, gather, and consequence; C10 — the list of effects, the cycle check, and the reactions changed between two sets, for the baseline (CF-05); C4 — the kind of action of a consequence; C11 — the mapping named; agents and people — "what happens automatically in my organisation".

**The kind of example "react"** (D-77, gap 1; CF-02): starting facts, then an action or the clock run to a time → the reaction fires, with its consequence, or does not. Four variants must be writable: fires and does not fire; does not fire twice (once per); late knowledge; does not fire when a version is installed (the baseline). Run in example kernels with a simulated clock (D-28); never sends anything.

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | Staged dunning: day 1 an e-mail; day 15 an e-mail and the collector told; paid on day 14 | ✓ Time only; the compiler computes "changes at due date + 1 day"; the payment cancels day 15's schedule through C9. Day 15 has two consequences, so two reactions on one condition |
| 2 | Inventory | Below the reorder point, an agent proposes purchases gathered per supplier | ✓ Returns from another author's module change the condition without knowing of the reaction. *Found:* a proposal whose condition no longer holds must be shown as such → decided by D-85: computed by C5 when read, never recorded |
| 3 | Clinic | A critical lab result; the doctor on duty is told | ✓ The recipient is computed in the mapping. *Found:* the message holds a patient's personal data — **the content of an outgoing message must follow the recipient's read rules** → read rules (part C7) and C11 |
| 4 | Inventory, finance | (a) A receipt of last month corrected; (b) a payment imported after the reminder was sent | ✓ (a) decided by late; (b) on the list of firings on knowledge later corrected, which needs **a firing log with both times** → C5 |
| 5 | Sales, two authors | Module A raises the price when the margin is low; module B lowers it when above a competitor | ✓ The cycle check refuses the pair; a way out is a proposal (a person in the loop) or once per day. Possible because kinds of action state what they write |

Three goal questions: **held?** notices, agents' proposals, calls to outside systems, automatic records, time, late knowledge, and assembly by many authors all have a way; steps in stages ("not approved in three days → escalate") are a condition with time; a sequence of steps is deliberately not held — it stays status, kinds of action, and several reactions; **easy?** one reaction reads as one sentence, "when this happens, do that", the other parts have defaults, and people and agents can see a list of everything that runs automatically; **impact?** an organisation's automation becomes readable, checkable before installing (cycles, the list of effects), and explainable afterwards ("why did this happen?"), and late knowledge is handled openly instead of silently wrong.

**Deferred:** "stale" proposals → decided by D-85 (computed by C5 when read, never recorded); the content of outgoing messages under the recipient's read rules → read rules (C7 of part C) and C11; a firing log with both times → C5.

### Mappings

*(D-81)* Root question: **how is meaning inside the system matched with the shape of messages outside it, both ways, with no code?** Outgoing: which values go into which fields, to whom, and which facts the answer becomes (an invoice in Stripe, a reminder e-mail, waking an agent). Incoming: which action a message from outside becomes, and which field fills which part (a Stripe payment, a web shop's order, importing old data). **Not mappings:** how to send — HTTP, e-mail, retries — is mechanism (C11); secrets are in the vault (C7); when to send is a reaction (D-80); the content of a message is an ordinary calculation rule (D-27).

A mapping travels through many components, none designed yet: C11 runs outgoing mappings, sends, never sends twice, and refuses effects from scenarios; C6 receives incoming messages, imports included; C7 recognises the sender and holds the secrets; C4 records the action and the answers; C3 computes a message's content; C5 triggers sending; C12 limits content to what the recipient may read. So this decides **the form, and what those components need from the graph** (CLAUDE.md §8.12).

**Kept:** channels are mechanism, mappings content, and the mapping the only new form (D-27); outgoing messages are calculation rules, with no transformation language; incoming messages become actions through the gate, rejected with a reason sent back, the source naming the outside system and its message number; outgoing effects as two facts, the body not stored (D-22); request keys against recording twice (D-28); content names a secret, never holds it; agents act through kinds of action (D-71).

**Holes:** the standard knows no outside systems (outside its scope, `00-principles.md` §2); incoming values need small changes before any fact exists (cents, "PAID"); messages hold lists (an order with twelve lines), which kinds of action could not state; outside codes differ from our choices; Uniti talking to Uniti should need almost no work.

**The outgoing mapping**

| Part | Content | Stripe | E-mail |
|---|---|---|---|
| **Card** | Address, label, definition | "Create a Stripe invoice" | "Invoice reminder e-mail" |
| **Channel** | One of a fixed list (HTTP, e-mail) | HTTP | E-mail |
| **Destination** | Where and to whom; accounts and base addresses are **settings** (D-79); a secret only by name | The organisation's Stripe account (a setting); secret "stripe-key" | The customer's billing contact (computed) |
| **Content** | Names a **calculation rule** that gives the message's content, and pairs its parts with the outside field names | amount → `amount`, currency → `currency` | subject, body |
| **Answer** | How the answer becomes facts: names an **incoming mapping** | Stripe's invoice number → recorded on the invoice | — |

**The incoming mapping**

| Part | Content | Example: a Stripe payment |
|---|---|---|
| **Card** | Address, label, definition | "Stripe payment received" |
| **Sender** | The outside system that sends — the **actor** of the action | Stripe |
| **Match** | A simple condition on the message, choosing which mapping applies | type = "payment succeeded" |
| **Kind of action** | **One** kind of action | "Record a payment" |
| **Field → part** | Each field paired with one part of the kind of action, through **one change from a fixed list** | below |

| Change | Use | Example |
|---|---|---|
| Direct | The value as it is | a note |
| Code table | An outside code → one of our choices; may hold a row **"otherwise"** mapped to one choice ("to be checked"), so a new outside code is still recorded | "PAID" → *paid* |
| Scale and unit | Changes a number and gives it its unit | 1500000 cents → 15,000 IDR |
| Time format | Text → a date or an instant | "1730419200" → 1 Nov 2026 |
| **Find the entity** | An outside identifier → our entity that holds it | `cus_123` → the customer whose "Stripe ID" is `cus_123` |
| **Find or create** (D-89) | As above, or a new entity with that identifier, created in the same action, when none holds it | a web shop's new customer |

- **Not chosen:** recording the raw message as facts first and deriving its meaning by rules — two steps, raw outside data (personal data included) piling up in the kernel, and facts born from facts. Instead **the raw message may be attached to the action** as evidence (attachments, D-34).
- **Repeating parts in kinds of action** (changes D-71): a part may be a repeating group with parts of its own (the lines of an order); an incoming mapping pairs a list in the message with it, and MCP tools for agents gain the same ability. See [kinds of action](#kinds-of-action).
- **The outside system is an entity of its own**, like an agent (D-26), and the actor of actions from its messages. When it acts for someone else (a web shop recording a customer's order), an approver is required (FACT-20): as for reactions, **the person who installs the module gives the advance approval**, limited to the mapping's kind of action, and incoming mappings appear in the list of effects before installing (D-23, D-80). Constraints judge every action.
- **Uniti to Uniti:** when both sides use the same community module, the mapping is generated; a purchase order on one side is a sales order on the other, so **a community module may carry its pair of mappings** (outgoing for the buyer, incoming for the seller), installed by both. With different modules, bridges let an agent propose pairs of fields for a person to approve (D-72). The key between organisations stays the identity of the decision fact (D-22, D-28).
- **Six changes, not five**, since D-89 added "find or create" ([paper test B](../../appendix/graph-paper-test-b.md), F8); the kind of action must allow the entity to be created.
- **Five fences:** (1) **no code** — changes only from the fixed list; a mapping computes nothing and calls nothing itself; (2) **judges nothing** — an incoming message is checked by the gate like a person's action; (3) **one direction per mapping**, an incoming mapping to one kind of action; (4) **never holds a secret** — accounts and addresses are settings, keys in the vault; (5) **the content of an outgoing message is always computed, never stored**.

**Four boxes.** (a) **Text:** the two forms above; the code tables live inside the mapping. (b) **Check:** by the compiler — the calculation rule for the content exists and gives every field paired; the kind of action exists and **every required part is filled**, by the mapping or by the kind's fixed facts; every change fits (the choices of a code table are in the effective list; a scale gives a fitting unit; the property for "find the entity" exists); settings referred to carry the marker; the channel is from the fixed list. Studio warning: an outgoing message reads personal data (detail with read rules). Against the previous version: a changed mapping is reported as a behaviour change — **an agreement with an outside party changes too**. (c) **Structure:** outgoing — the plan for computing the content and its fields; incoming — per point of entry, the match conditions choosing the mapping, then each field with its part and change; per set — the outside systems, points of entry, and names of secrets needed, and the properties used by "find the entity", so that they can be indexed. (d) **Doors:** C11 — outgoing mappings and their content plans; C6 — the points of entry and their mappings, and **documentation for outside developers** generated from them; C4 — the kind of action and the properties for "find the entity"; C7 — the outside systems and secrets needed; C10 — the list of effects, incoming mappings included, for the advance approval; C5 — the mapping a reaction names; agents and people — "which outside systems does my organisation talk to".

**Kinds of example** (D-77, gap 1), run without sending anything: **message in → action** (a sample message → the expected action, or a rejection with its reason); **facts → message out** (starting facts and a decision to send → the expected content); **answer → facts** (a sample answer → the facts recorded).

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | Stripe reports a payment | ✓ Cents to IDR; customer and invoice found by Stripe's numbers; Stripe sends the same event again, and its event number as request key prevents recording twice |
| 2 | Sales | A web shop's order with twelve lines | ✓ Repeating parts; items found by SKU; the shop acts for the customer, with the installer's advance approval; the shop's price stated in the transaction (a guideline in [the boundary with the kernel](#the-boundary-with-the-kernel)) |
| 3 | Finance | An invoice reminder e-mail | ✓ Content computed with text operations (D-73); recipient computed; the language chosen per customer by a rule |
| 4 | Logistics | A courier's codes ("DLV", "RTS") → our statuses | ✓ *Found:* a new code would be rejected until the table is updated → the row "otherwise" |
| 5 | Between organisations | Nusantara sends a purchase order to a supplier also on Uniti | ✓ *Found:* a purchase on one side is a sale on the other → a community module may carry both mappings |

Three goal questions: **held?** payments, web shops, e-mail, couriers, Uniti to Uniti, and **importing old data** (a file → an incoming mapping → actions with their original valid times, D-29); complex changes on the way in are deliberately not held — the value is recorded as it is and its meaning computed by an ordinary rule; **easy?** a mapping is a table of field ↔ part pairs; an agent can build one from an outside API's documentation and sample messages, and examples prove it; Uniti to Uniti needs almost no work; **impact?** integration with no code and no middleman, readable, proved by examples, its changes seen before installing, and documentation for outside developers generated from the graph.

**Deferred:** finding an entity by an outside identifier needs an index or kernel door 3 with a filter → C4 and the joint session on storage and speed; rejection answers and retries of outside senders → C6, C11; the list of channels → C11; making sure a message really comes from its sender → C7 and §4 (security); outgoing content and read rules → read rules (C7 of part C).

### Read rules

*(D-82)* Root question: **who may know what?** The graph states what is true; a read rule states who may know it. Three axes: **who** — a person, an agent acting for a person, an outside system, the recipient of a message; **what** — a property, a computed value, part of a trace, a file, the existence of an entity, the model itself; **when** — a reader's rights are judged when reading, while the data may be of another time (an auditor reading last year's salaries). **Not read rules:** permission to write (constraints), logging in (C7), preventing inference from open data (not promised, D-25).

Read rules are used far beyond a reading screen — the main read path (§2, main path 2: C7 recognises the reader, C12 asks "may this be asked", C3 computes everything, C12 filters the result and its trace); agents with the narrowest rights (D-26); outgoing messages to their recipients (D-80, D-81); rejection messages to their writer (values in messages, D-78); scenarios, which inherit their creator's rights; files, which follow the facts that refer to them (D-34); the existence of entities in kernel door 10 (D-56); the stream of changes; and the model itself. The components that enforce them (C12, C7, C3, C6, C11, C5, C10) are not designed yet, so this decides **the form, and what they need from the graph** (CLAUDE.md §8.12).

**Kept:** D-25 in full — a read rule for everything readable; a summary may be open while its details are closed; traces filtered with a mark "exists, but closed to you"; history, rejections, and scenarios follow the facts inside; closed unless opened, with defaults in every module; personal data closed unless opened explicitly; agents with the narrowest rights; C3 reads everything and C12 filters the output, error messages included; a result filtered for one reader is never reused for another; the form proven in v1 first (CF-06).

**Holes:** the standard governs no access rights (`00-principles.md` §2) and its language has no "reader"; one rule per property would multiply rules; modules of many authors can conflict; the time at which a reader's rights are judged; recipients who are not users; the existence of an entity; the model itself (Q-28).

**The form**

| Part | Content | Example |
|---|---|---|
| **Card** | Address, label, definition | "A manager sees the salaries of their team" |
| **Applies to** | A **concept** (all its properties at once), or one **property** or computed value | `Employee.salary` |
| **Opens or closes** | Most rules open; closing only in the organisation's own modules | opens |
| **Condition** | A yes/no rule in the ordinary language, with two new values usable **only in read rules**: **the reader** and **the time of the question** | the employee's department is led by the reader |

1. **The reader** is an entity — a person, an agent, an outside system, or a message's recipient; its roles are read from ordinary facts, as constraints read the actor's position. For an agent acting for a person, C12 judges twice: the rule must hold **for the person**, and the agent's workflow must allow it — the narrowest rights (D-26).
2. **One rule per concept covers all its properties**; a rule per property only where it must differ. **Exception:** properties marked as personal data are **not opened** by a rule for their concept; each must be named (D-25).
3. **Combining rules from many modules, in three layers:** (1) the owner of a concept or property opens, as its default; (2) other modules **add openings** — openings on another owner's content are **shown apart at installing**; (3) **the organisation's own modules** (its application and private modules) add openings **and may close**, and a closing wins over every opening. **Readable = some rule opens it, and the organisation does not close it.** Vendors cannot close each other, so they never conflict; the organisation keeps the last word on its own data.
4. **Rights are judged at the time of reading** — the reader's current position. An author who wants otherwise uses the time of the question: "the current manager sees the whole history of their team" reads the department now; "a former manager still sees the salaries of their own period" reads it at the time of the question. C12 gives the time of reading, so a rule never reads the clock.
5. **A recipient is a reader**, with no special case: "a customer may see their own invoices" — the invoice's customer is the reader. The same rule is ready for customer and parent portals later.
6. **Existence follows the read rule of the concept.** An entity whose concept is closed to a reader appears in no list, door 10 included; inside the trace of a value the reader may read, its part shows only as "closed", without its identity.
7. **The model itself** (answers Q-28): no new form — the content of modules is already entities in the **meta view** (D-73), so the same read rules apply to it. Defaults: community modules are open to everyone; private modules are open to the organisation's members and closed to outside parties and their agents; the organisation may close parts, such as a price formula. A result can still be computed for a reader without showing the rule.

**Five fences:** (1) **changes no result** — C3 computes everything; read rules only filter the output; (2) **filters every way out** — values, traces, error messages, rejection messages, outgoing messages, and lists of entities; (3) **does not read the clock** — the time of reading is given by C12; (4) **no code** — the ordinary language plus two values; (5) **personal data opens only when named**.

**Four boxes.** (a) **Text:** the card, what it applies to, opens or closes, and the condition as a formula tree. (b) **Check:** by the compiler — the condition is yes/no; the reader and the time of the question appear only in read rules; what is named exists; **closing rules only in the organisation's own modules**; an opening for a concept does not open its personal properties. Studio warning: a concept of the module that no rule opens to anyone. Per set, at installing: openings on another owner's content and openings of personal data shown apart. Against the previous version: changed openings or closings reported as behaviour changes — who may see what changes too. (c) **Structure, per set:** for every readable thing (concept, property, computed value, part of the model), its **effective rules** — the openings of all installed modules plus the organisation's closings; the personal properties; and **what each rule reads**, so that a change of position changes rights at once. (d) **Doors:** C12 — the effective rules per thing, ready to judge; C3 — which part of a trace belongs to which thing; C6 — **a schema per reader**, so an agent sees only the tools and fields it may read; C11 and C5 — rules for recipients; C10 — openings shown at installing; C9 — what rules read, for changes of position; agents and people — "who may see this?" and "what may I see?".

**The kind of example "sees or not"** (D-77, gap 1): starting facts, a reader, and a question (entity, property, the two times, the time of reading) → **visible** or **closed**, and for a trace, which parts are closed; a variant for recipients: which parts a message to recipient *Y* holds.

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | HR and payroll | The HR module opens salaries to HR staff; the payroll module opens them to finance; the organisation closes directors' salaries to finance | ✓ All three layers; salary is personal, so both openings name it |
| 2 | Clinic | An e-mail with a critical lab result to the doctor on duty | ✓ *Found:* a message holding a part closed to its recipient makes no sense with "closed" inside it → **such a message is not sent**; the failure is recorded as a fact and the responsible person told → C11 |
| 3 | Purchasing | The purchasing agent acting for Budi, who works in HR | ✓ Budi may see salaries, but the agent's workflow covers purchasing only, so the agent cannot, and its MCP tools hold no salary fields |
| 4 | School | Parents see their child's grades; teachers see their classes | ✓ Other pupils do not even appear; a current teacher sees the class's whole history, a former teacher their own period, through the time of the question |
| 5 | Sales | Nusantara's price formula in a private module | ✓ Sales staff do not see the formula but get the computed price, the formula shown as "closed" in the trace; an outside party's agent cannot read the private model; community modules stay open |

Three goal questions: **held?** employees, managers, agents, outside systems, recipients, parents and customers (portals), auditors reading the past, and the model itself; preventing inference is deliberately not promised; **easy?** one rule per concept; modules arrive with sensible defaults; the organisation writes only its exceptions, closing included; anyone can ask "who may see this?"; **impact?** access to data and to logic is governed by one form — readable, proved by examples, its changes seen before installing; an agent never sees more than its person; portals need no new mechanism. Answers Q-08 for the form (C12 keeps its enforcement) and Q-28.

**Deferred:** a message holding a closed part is not sent → C11; the speed of filtering large reports → C12 (D-25's assumption); the schema per reader → C6.

### Agent workflows

*(D-83)* Root question: **how far does the authority given to an agent reach?** A workflow is **a fence plus a brief**: what the agent may **see** (enforced by C12), what it may **do** — which kinds of action (C4), **how much** — values, number of actions, how long a task lives (C4), **who answers** for it (C4, C10), and **the brief** — instructions for the language model, **not guaranteed**, only read by the agent. **Not workflows:** a sequence of steps run by the system (v1 has no such engine, and the agent runs outside v1, D-08), and the rights of a person using an agent in a chat (those are the person's own).

A workflow touches more components than any other form: C5 wakes it through a reaction (D-80); C11 calls the agent platform and sends the summary; C7 knows the agent, the task, and the one-time permission; C6 offers its MCP tools; C12 enforces what it may read; C4 what it may write, with approvals; C10 names the responsible person and the advance approval at installing; the approvals base module keeps proposals; the Studio is itself a workflow (D-66). v1 cannot guarantee that an outside agent follows steps (D-08): **only what the gates enforce is guaranteed**. The components are not designed yet, so this decides **the form, and what they need from the graph** (CLAUDE.md §8.12).

**Kept:** one universal agent on an outside platform as an MCP client (D-08); four roles, the agent an entity of its own, only what its workflow states with no person present, one task and a one-time permission per wake-up, approvals never through an agent's door (D-26); the approver always a person, advance approvals with limits (I-S1, D-21); agents act only through kinds of action (D-71); settings named in advance approvals (D-79); a reaction names a workflow (D-80); the narrowest rights (D-82); the Studio as content used by agents (D-66); an agent never proves itself (D-77); MCP cannot wake an agent, so v1 calls out ([§2, agents notes](../2-architecture.md#agents-notes)).

**Holes:** the standard knows no authority of agents, only the approver (FACT-20); which costs can be enforced; the overlap of a workflow's limits with advance approvals; the brief is text, while no form may run text (D-52); whether a workflow applies with a person present; which writes are direct and which wait for a person; the responsible person and the summary.

**The form**

| Part | Content | Example: the purchasing agent |
|---|---|---|
| **Card** | Address, label, purpose | "Purchasing agent: propose orders to suppliers" |
| **May see** | Written in **the form of read rules** (D-82), with one more value usable only here: **the subject of the task** — the entity that set off the reaction, or **a group of entities with its grouping key** when the reaction gathers (D-89) | Items, suppliers, purchase prices, stock — **for the items of this task** |
| **May do** | A list of kinds of action, each marked **direct** or **as a proposal**, and **draft operations** from C10's closed list (D-89: editing a draft is not an action in the kernel, D-60); a workflow allowed the generic kind "change a setting" **names the settings** it may change, and the installer's advance approval names them too (D-79, D-89) | "Propose a purchase order" (proposal); "record a task note" (direct) |
| **Limits** | Kinds of limit from a **fixed list** — value per action, total per task, number of actions per task, life of a task; their values are **settings** (D-79) | 50 million per task; the task expires after 2 hours |
| **Used by a person?** | Whether people may also use it in a chat | Yes, by purchasing staff |
| **Brief** | Instructions for the language model, with its language | "Group by supplier, respect minimum order quantities…" |

1. **Authority = the rights of the party represented ∩ the workflow.** For a person (in a chat): that person's rights ∩ the workflow, when one is used. For the organisation (woken by a reaction): the workflow alone, since the organisation holds rights to all its data. **A workflow only narrows**; it never opens what is closed to the party represented.
2. **Costs:** only business costs are enforced — value, number of actions, the life of a task — counted by C4, since every action names its task (D-26). The cost of the AI (tokens) is the outside platform's; v1 does not promise it.
3. **Limits and advance approvals**, along the graph–kernel boundary (D-51): **the kind of limit** is structure, in the workflow; **its value** is a setting in the kernel, with a default from the module; **the advance approval** for direct actions within those limits is given by the person who installs (D-23, as for reactions, D-80). Changing a limit is changing a setting: a reason, history, and named in any advance approval (D-79).
4. **The brief is only read by the agent.** No part of the system reads it as a command, and it grants nothing; every guarantee comes from the fences. "No form runs text" (D-52) holds.
5. **With a person present:** an agent used **within** a workflow (the Studio, a sales assistant) has the person's rights ∩ the workflow; with no workflow, the person's own rights, still through kinds of action. Approvals always come from the person's own door (D-26).
6. **Direct or proposal**, per kind of action in "may do": direct — recorded under the installer's advance approval, within the limits; proposal — waits for a person in the approvals base module (D-21).
7. **The responsible person** is named at installing (by default the installer, D-26) and kept as a setting. When a task ends or expires, they receive a summary through an outgoing mapping (D-81). **The summary is computed from the actions really recorded in the task, not written by the agent**; the agent may add a note.
8. **Every chat session within a workflow opens a task too**, so that limits per task and the summary apply when no reaction started it (found in case 5).

**Five fences:** (1) **only narrows**; (2) **no steps run by the system** — the brief is only read; (3) **an agent never changes its own workflow** — its limits, its responsible person, its version; C4 refuses an agent changing the settings of the workflow it runs; (4) **approvals never through the agent** (D-26); (5) **everything traceable** — every action names its task; every task names the reaction or request that started it and the version of its workflow.

**Four boxes.** (a) **Text:** the form above; conditions as formula trees. (b) **Check:** by the compiler — "may see" is a valid condition and the subject of the task is used only here; the kinds of action named exist; every limit is from the fixed list and points to a property carrying the setting marker with a default; **a workflow holds no kind of action that changes its own settings**, and none that freezes or installs modules. Per set: every reaction naming a workflow finds it; the cycle check of reactions counts what workflows write (D-80). Studio warning: a direct action with no limit. Against the previous version: **widening** — new kinds of action, wider reading, proposal turned direct — reported as a behaviour change and shown apart at installing. (c) **Structure:** per workflow — its read limits compiled as read rules; its kinds of action with direct or proposal; its limits with their settings; the reactions that wake it; **its list of MCP tools**. (d) **Doors:** C6 — the tools of a workflow; C12 — its read limits; C4 — kinds allowed, direct or proposal, limits per task; C7 — which workflow a task or permission belongs to; C5 and C11 — the workflow woken, the mapping for the summary; C10 — workflows and their widening at installing, the responsible person; agents — the card and the brief, as their letter of assignment; people — "what may this agent do?".

**The kind of example "the agent may or may not"** (D-77, gap 1): starting facts, a workflow, a task with its subject, then an attempt to read or an action → **direct**, **becomes a proposal**, **refused by a limit**, or **refused as outside the fence**. Examples prove only the fences; whether the agent does its task well is not provable by examples (part D).

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory | The purchasing agent woken by the reorder reaction | ✓ Reads only the items of its task; proposes orders that wait for a manager; reading salaries is closed; when the task expires midway, proposals already made stay and later actions are refused |
| 2 | Finance | A dunning agent drafting reminders suited to each customer | ✓ Messages needing judgement are proposals, sent through C11 after approval (D-27); the limit on actions per task prevents a flood |
| 3 | Building modules | A person builds a draft with an agent through the Studio | ✓ The person's rights ∩ the Studio; its "may do" holds C10's draft operations (corrected by D-89; first written here as kinds of action); freezing is impossible for the agent; expected results written by the agent stay proposals (D-77) |
| 4 | Settings | An agent woken by a reaction tries (a) to raise its own limit per task, (b) to change a reorder point | ✓ (a) refused by fence 3; (b) only if the advance approval names that setting (D-79) |
| 5 | Sales | Sari uses the workflow "sales assistant" in a chat | ✓ Sari may see margins, the workflow does not cover them, so the agent cannot; Sari approves a discount in her own app. *Found:* limits per task and the summary need a task → decision 8 |

Three goal questions: **held?** agents woken by reactions, agents used in a chat, the Studio, agents that propose, and agents acting directly within limits; deliberately not promised: the cost of the AI and whether an agent follows its brief — only the fences; **easy?** one card reads as a letter of assignment — may see what, may do what, up to how much, who answers; its limits are settings an organisation adjusts with no module of its own; **impact?** agents work safely with no person present; everything they do is traceable to its task and reason; the responsible person gets an honest summary, computed from what really happened.

**Deferred:** calling the agent platform → C11; the one-time permission and tasks for chat sessions → C7; the list of MCP tools per workflow → C6; the quality of agents and testing briefs → part D; the learning loop → part D (Q-26).

### Base modules, the application, and the birth package

Content shipped with the system, built from the forms above — no new form. Three groups: the **configuration layer** of the birth package (modules the mechanisms depend on), its **capability layer** (useful from the first day, not depended on), and **the application** (each organisation's private module that assembles). For each module: what it holds, who depends on it, and how it may change.

**Principles** *(D-84)*

1. **The test for the configuration layer:** a module belongs there if (a) **mechanism code knows its addresses** — it reads them directly, not through rules — or (b) **safety must hold from the first action**. Every other module belongs to the capability layer.
2. **Code's dependence on content is declared and guarded.** Every component declares the content addresses it relies on, with its component declaration (D-10, I-S2), so the list is visible and kept as small as possible. A module of the configuration layer **may only grow**: at freezing, the one judge checks a new version against that list, and a missing address or a changed shape of a property refuses it — stricter than the standard's rule that addresses never disappear or change meaning (CHANGE-6, CHANGE-7), since mechanisms must run with **every version still installed somewhere**.
3. **The configuration layer cannot be uninstalled**; organisations still extend it in their own modules (constraints, choices, read rules, settings), never change it (ADDRESS-6). Capability modules may be removed, replaced, or moved to new versions at any time.
4. **The system's base modules have an owner account of their own**, apart from the standard's owner `uniti`, whose content follows the standard's governance; mixing them would blur keep and extend (D-74). The name is chosen later. Kept tightly, mainly by Fareza (D-66).
5. **The birth package is an application**: a set of module versions frozen together, owned by the base modules' owner — no new notion.
6. **The lists may change** as other components are designed (I-S4): the capability layer freely; the configuration layer by adding only, so it is kept as small as possible now.
7. **A configuration module never uses a capability module** (D-89, [paper test B](../../appendix/graph-paper-test-b.md), F3), since a capability module may be removed. The reaction sending the summary of a task lives in the capability layer with the mapping "e-mail a person"; without them the summary is shown in the application as a computed notice.

**The configuration layer** *(D-85)*

| Module | Owner | Why it passes the test |
|---|---|---|
| **System** | Base owner | Birth records the organisation, its founder, and its time zone; reading at two times uses the time zone; C10's set resolver reads installations (D-65) |
| **Permissions** | Base owner | Birth knows the administrator role; "always at least one administrator" must hold from the first action (D-54) |
| **Approvals and proposals** | Base owner | C4 reads the proof of approval and records approved proposals automatically (D-21, §2 main path 4) |
| **Documents** | Base owner | C12 must know which property refers to a file, so that files follow the read rules of the facts that refer to them (D-34); redaction of files likewise (D-55) |
| **Mandatory quality rules** | Base owner | Rules that refuse freezing must never disappear (D-86) |
| **Meta vocabulary** | Base owner | The compiler emits it; the Studio reads it (D-73); its detail with the intermediate representation (D-64) |
| **Units** (`uniti/unit`) | Standard | The compiler reads it for the algebra of units (D-68, D-78) — **moved from content to the configuration layer** |
| **Parties** (`uniti/party`) | Standard | Human actors are its *Person*; C4 must tell a person from an agent or an outside system, since only a person may be responsible alone (FACT-20) |

Two modules of the standard sit in the configuration layer; safe, since the standard only adds (decision 0059).

| Item gathered in part C | Home |
|---|---|
| A concept for **the organisation itself**, apart from the *Organization* of `uniti/party` used for customers and suppliers, and the helper "this organisation" (D-79) | System |
| **Agent** and **outside system** as kinds of actor (D-26, D-81), never a *Person*, so always with an approver | System |
| **Task** — its subject, workflow, origin, and life (D-26, D-83) | System |
| The kinds of action **"change a setting"** (D-79) and **"restore the previous value"** (D-76) | System |
| **Kinds of action for acts the mechanisms record themselves** — starting a task, the decision to send, the result of sending (D-22, D-26, D-83) — added by D-89 | System |
| **Default read rules** for the model and for outside parties (D-82) | Permissions |
| Proposals linked to their task, reaction, and subject; the advance approvals given by installers (D-80, D-81, D-83) | Approvals and proposals |

- **Generic kinds of action** (extends D-71): "change a setting" and "restore the previous value" must serve **any** property; one kind per property would multiply MCP tools. A kind of action may have a part of the type **"which property"**, limited to "properties carrying the setting marker" or "any property"; since C4 must check it in a special way, **generic kinds exist only in the configuration layer**.
- **"Stale" is computed, never recorded** (changes the deferred item of D-80): whether the condition that set off a proposal still holds is a computed value; recording it would make a computed value a fact (I-A3). A proposal keeps only its links to the reaction and its subject; **C5 computes "does the condition still hold" when the proposal is read** and shows it to the approver.

Tested on five cases (1 Nov 2026): the birth of a kernel (the organisation itself, the founder as *Person* and administrator, the time zone — from the first action); an agent woken by a reaction proposes a purchase (actor *Agent*, its task recorded, the proposal linked, the approver sees whether the condition still holds); Stripe records a payment (actor an outside system, with the installer's advance approval); restoring a wrongly corrected value on any property (one generic kind, reason required); erasing an employee's scanned identity card (through Documents). ✓ all.

**The capability layer** *(D-86)* — the minimum for an organisation to work, be safe, and build from the first day; the rest comes from the community (D-69).

| Module | Why from birth |
|---|---|
| **Studio** (D-66) | People and agents can build modules from the first day |
| **Calculation library** (`uniti/calc`, standard) | Almost every module that computes uses it |
| **First vocabulary: items and payments** (`uniti/item`, `uniti/payment`, standard) | A shared base, so modules of different authors fit |
| **Mapping "e-mail a person"** (D-81), with the reaction sending summaries (D-89) | Summaries to responsible persons and notices need a way out from the start |
| **Units helper** (D-89) — converting packaging units by a fact per item, as `convert_money` does for currency (D-78) | The standard's library converts only currency (CF-18) |

- **Not included:** vocabulary of domains (clinic, school, rental) and mappings to a particular agent platform — they come from the community.
- **The Studio's rules are split.** A rule that **refuses freezing** must hold everywhere, so it lives in the configuration layer, in **mandatory quality rules** — first among them, every setting has a rule on who may change it (changes D-79, decision 2). **Advice** stays in the Studio, with the workflow "build or fix a module" (its "may do" C10's draft operations, D-83, D-89) and the measures of a graph's health (part E). Both run inside the one judge (D-52).
- **The Studio's first warnings**, gathered from part C: comparisons with an optional value not guarded (D-78); a constraint on state reading a setting, and a rule reading a setting at the asked time (D-79); a reaction recording what could be computed (D-80); an outgoing message reading personal data (D-81); a concept no rule opens to anyone (D-82); a direct action with no limit (D-83); the map of coverage — rules with no example (D-77). The list grows or shrinks as components are designed.
- **Whose rules judge a freeze:** those installed at the module's home — Community OS for community modules, the organisation for private ones (D-62). For C10.

Tested on five cases (1 Nov 2026): an organisation removes the Studio and its developer edits module documents directly (the setting rule still holds; only advice is gone); Community OS updates the Studio's warnings weekly (a new version, no machine change); a module uses the library v1 while the organisation has v2 (one version per module per kernel, planned by C10); a new clinic needs *Patient* (a community module, not the birth package); an organisation on its own servers with no e-mail (summaries stay as computed notices; the mapping can be removed). ✓ all.

**The application** *(D-87)*

1. **The application holds only what changes no computed result:** its modules and their versions; examples, run as acceptance tests before installing (D-77); and read rules, closing included (D-82). Calculation rules, constraints, reactions, mappings, and workflows go into a **private module**. This states precisely "it only assembles and adds no meaning" (D-39).
2. **The birth package is the first application**, installed at birth. When the organisation freezes its own application, **it replaces the birth package** as the installed application (D-46). **Every application installed must hold every module of the configuration layer.** The rule that no module may use an application (D-39, D-77) holds.
3. **An organisation aligning two vendors' concepts** (answers Q-31): **no new extension in v1.** The way now is a **private glue module** with contributions, constraints, and computed properties reading both concepts — shared availability through contributions to one open property, no double renting across both, revenue joined; the way for the long term is the community, a vendor adopting a shared concept. *Not chosen:* an organisation stating a new parent for a vendor's concept in its kernel — it breaks the rule that only the owner of a child concept states its parent (`form/05` §2.3), and it changes the behaviour of both vendors' rules unproved by their examples. *Accepted limit:* a rule written for one vendor's concept (a late fee on *Rental*) does not apply to the other's; it is written again in the glue module if needed. The question stays a candidate for the standard (CF-27).

Tested on five cases (1 Nov 2026): Nusantara's first application (the birth package's configuration modules, community sales and inventory, its credit rule in a private module); closing directors' salaries (a read rule in the application); an acceptance example "an order of 120 million needs the credit manager" before a new sales version; a shop with QuickRent and Happy Camp's rental module (a glue module); application v8 tried in a test kernel first (D-40). ✓ all.

**The birth package as a whole** *(D-88)*

1. **Content:** the configuration layer — System, Permissions, Approvals and proposals, Documents, mandatory quality rules, meta vocabulary, units, parties (D-85) — and the capability layer — Studio, calculation library, items and payments, the mapping "e-mail a person" (D-86).
2. **The birth action of a main kernel** installs the birth package as the first application; records the organisation itself and its time zone; records the founder as a *Person* and administrator, whose login C7 maps to that entity; and records the defaults of the settings of the modules installed (D-79). Quality rules and default read rules come as module content; nothing is recorded for them. The two exceptions of the birth action stay (D-41).
3. **Versions:** new organisations are born with the latest version; an existing organisation never changes because of a new version (I-A11) and moves when it chooses. *Assumption (a procedure, I-S4):* a release of the mechanisms runs with every version of the configuration modules still installed; a feature needing a newer version stays off in a kernel until it installs that version.
4. **Per kind of kernel** (D-40):

| Kind | Birth |
|---|---|
| **Main** | The full birth above |
| **Test** | Installs one application chosen by its creator — by default **the main kernel's current application**, so that the test kernel mirrors the main one; its creator is administrator |
| **Scenario** | **No birth action of its own:** a layer on the main kernel, inheriting its facts and installations (changes the text of D-41) |
| **Example** | **A bare birth:** it installs **exactly the module's own set** (`form/08` §2.6) — the birth package only as far as the module uses it — and takes its time zone from the example (`form/08` §2.2) |

5. **An example kernel accepts the actor, the approver, and the recorded time as an example states them** (widens D-40, which accepted recorded times). Otherwise the standard's examples would fail: in its example "a large purchase approved by a manager" the approver is only named, while the system requires the approver to record the approval (D-21), and the actor comes from the login (I-S3). Safe, since an example kernel holds no testimony and sends nothing (D-40, D-57); main and test kernels never do it.

Tested on five cases (2 Nov 2026): Nusantara is born (the organisation, its time zone, the founder as administrator, the defaults of settings — from the first action); a test kernel to try application v5 (born with the main kernel's application, then installs v5); a scenario "prices up 10%" (no birth; a layer on the main kernel, a draft allowed); the standard's example "a large purchase approved by a manager" (passes only with decision 5; the result equals the standard's); a release adds a property to *Task* while an organisation still has package v1 (the mechanisms run; the new feature stays off until it moves). ✓ all, decision 5 found by the test.

Three goal questions, for parts 1–5: **held?** the four kinds of kernel are born fittingly and conformance holds; what the mechanisms need has a home, every item deferred in part C is placed, organisations work and build from the first day, and they assemble, test, close access, and join vendors; **easy?** a new organisation is ready at once, a test kernel mirrors the main one, examples are written as in the standard; one test decides where a module belongs; one generic tool changes any setting; the line between application and private module is "does it change a result"; **impact?** content cannot break the machine, content grows without touching code, the code's dependence on content is visible and checked, mandatory quality cannot vanish with one module removed.

## Open

### Q-03 — Which form of the model is given to agents

Moved from [§2](../2-architecture.md#open) by D-90. Narrowed by D-61: no separate format; a view generated from the stored structure; which view suits a language model best is **tested** in part D, not assumed. Also concerns C6.

### Q-26 — The learning loop of agents

How does an agent understand the organisation's logic as a whole and propose improvements — capability level 6, "Act & Learn": X3 and L1 – L4 in the [catalogue of §1](../1-scope.md#purpose), all as proposals a person approves? None of the five main paths (D-30) covers it, so it must be traced end to end, or it falls between components. Four steps, each in a different component: (1) **understand** — read the graph (C2 doors); (2) **see evidence** — facts, rejections, corrections, traces (C1, C3, C12); (3) **propose and test** — a draft tested in a scenario kernel over real data, with the behaviour-change report (C10, C2's compiler, D-40); (4) **a person decides** — approve, freeze, install (C10, C4). Three kinds of proposal take different paths: a **setting** is an ordinary fact with approval, not through C10; a rule or choice in **the organisation's own module** goes draft → scenario → frozen → installed; a fix to **another owner's module** can only be proposed to its owner or patched in one's own module (ADDRESS-6, D-24).

Where: inputs to the shape now (B2 readable by a language model, B5 doors for agents); reading and building in part D; the draft side in C10; then **one paper test of the whole loop** after C10, to show it is assembled from the mechanisms with no special one (D-05).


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

**Checks** (D-67): (1) every topic closes with a small test on situations from several domains and the four boxes filled — no separate document; (2) **two paper tests**, time-boxed, in an appendix: **A** ([done 31 Oct 2026](../../appendix/graph-paper-test-a.md)) after C5, on about eight examples taken from the standard's own conformance cases across domains (rental, payroll, inventory, clinic, school, finance, organisation, change), proving each can be written in the stored form, compiled, and given its four boxes — **and also a source of ideas** for the extensions left open (packaging units, ordered choices; D-75); **B** ([done 2 Nov 2026](../../appendix/graph-paper-test-b.md); findings decided by D-89) after C8, on end-to-end scenarios (a reaction waking an agent; an agent building a module through the Studio; an agent changing a setting with no person present; a read rule on the model; part of the learning loop — the whole loop after C10, Q-26); (3) a consistency check at the end of each part. **Rules:** cases chosen before a test starts and not added during it; every finding ends in one of four places — a decision now, a question under **Open** where it will be answered, a candidate finding for the standard, or parked; a test never starts work outside the graph.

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

**Part C closed (D-90)**, 2 Nov 2026: the concrete doors collected in [Doors](#doors), and a consistency check across part C made. **Next: part D, agents.**

**D. Agents** — reading (a compact slice; which form suits a language model, Q-03); building (closed steps, proposals, a person freezes); fences (workflow modules); the learning loop (Q-26); building through the Studio module (D-66).

**E. Quality** — examples as contracts (`form/08`); health of the graph (the PoC's six diagnoses, P2 §2.7, and what else is needed); where the one judge sits, and the boundary with C10.

**F. Load and closing** — load map (D-49); **technology** (graph database or structures in memory, where the store lives; measured where needed); what the PoC leaves (the file store, the seal, the transcript, the computed catalog); minimal mechanical tests; recording.

**Not graph topics** — parked when they come up: the procedures of drafting, freezing, and installing (C10); running rules (C3); tracking changes at run time (C9); enforcing read rules (C12); the detail of generating the API and MCP (C6); governance of the community (D-24).

**Rules of the discussion:** as for the kernel — one part at a time, closed with clear decisions; every proposal checked against the standard and the PoC without trusting either fully; **from first principles** (agreed 30 Oct 2026): derive each form from the root question it answers, test it against cases from several domains (the standard's conformance cases first), and use a story only to explain; recorded at the end of each part when Fareza asks.

## Notes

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

*Answered:* every root question has a part of the graph that answers it ([inventory](#inventory-of-the-graph), D-67; part C, D-68 – D-90).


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

- **Duplicate entities** (one customer recorded twice) cannot be joined: bridges exist between concepts, not between entities (CF-15).
- **Identifiers of entities moved to another kernel** (selling a subsidiary, D-38): may they stay the same? Touches the standard's open question on entities across organisations (CF-16).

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

