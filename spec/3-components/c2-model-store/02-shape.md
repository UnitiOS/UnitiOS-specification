# C2 — Model store (the graph): Shape

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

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

Tested on five situations (30–31 Oct 2026): authoring and freezing in Community OS; installing on an organisation's own servers with no connection (needs a **local store**, B3); a scenario with a draft over real data; a question about the past with past rules (a past set compiled again, B4); exporting a kernel (versions travel from the store; compiled models are rebuilt). Displays built by others — *and the shell, D-246* — and agents reach the compiled model only through the doors (B5; D-07).

### Module text

*(D-61)* Designed for **three readers only**: the compiler, people, and agents (Fareza: only this system exists, and the conformance tests check meaning, not format). The **meaning** stays exactly the standard's; the **format** is the system's choice (I-A1, D-59).

| Reader | What it really does | Needs |
|---|---|---|
| **Compiler** | Reads every module, all the time | An exact structure, easy to parse, with one meaning |
| **People** | Almost never read raw text: most authors are not programmers and work through an agent or the Studio; the person who freezes must see the content and the differences between versions | **Views**: readable cards and clear differences |
| **Agents** | **Read** to understand the logic; **write** through closed steps (writing raw files failed in the PoC) | To read, a compact text; to write, structured commands (tool calls) |

1. **The stored form is a structured document, in JSON** *(D-127; before: "such as JSON or YAML", left to part F)*. Rule expressions were first stored as text in the standard's expression language; **changed by D-73: formulas are stored as a structured tree**, with the standard's notation as the default view.
2. **Views are generated from the structure, never stored as a source**: cards and differences for people (shown by the Studio or applications through the doors); a compact text for agents, perhaps close to the standard's notation. **Which view suits a language model best is tested in part D**, not assumed (Q-03). *Tested and decided by D-202:* a map and cards ([C6](../c6-doors-in.md#the-form-of-the-model-for-agents)).
3. **Writing goes through closed steps** (agents, the Studio); a developer may edit the document directly, since the judge is the same (D-60). A **translator from the standard's notation** is a tool, not the main path: for importing the standard's content (vocabulary, calculation library) and for running the conformance tests.
4. **One version = content + freeze record** (meaning + provenance, as an action carries the provenance of its facts). The freeze record is kept by the store (D-62).
5. **Every module states the versions of the forms it uses**, for permanence: the system's new forms will change over time, and a module frozen with version 1 of the reaction form must stay readable forever, as old facts do.
6. **The fingerprint is computed over the canonical form of the document** (fixed order and spacing), so the same document always gives the same fingerprint.

*(D-127)* **The format: JSON, and how it is kept from going wrong.** Decided in part S4 of the joint session on storage and speed, 13 Nov 2026 ([C1, result of part S4](../c1-kernel/README.md#result-of-part-s4--the-test-bench)).

- **Why JSON** (Claude's proposal, agreed by Fareza): the fingerprint is computed over the canonical form of the document, and JSON has one simple canonical form; YAML writes the same thing in many ways and has traps of reading. YAML reads more easily, which matters little here: people read cards, not the raw file.
- **Fareza: the format is very important, and must not be set wrongly.** What is hard to change later is the meaning stored, not the punctuation. Five guards:

| # | Guard |
|---|---|
| 1 | **Every module states the versions of the forms it uses** (point 5 above): a format found lacking gets a new version, and old modules stay readable |
| 2 | **A draft first, the specification later.** The exact format of each form — today decided as a list of parts, in the four boxes of part C — is written as a draft of the check; it enters the specification only after it has proved itself and Fareza asks |
| 3 | **Tested on cases from many domains:** every module of the standard's conformance cases is translated into the format, and its results must stay exactly the same; *(D-132)* the system's own forms to the same bar, on their own suite of examples |
| 4 | **There and back:** from the standard's notation to the document and back to the view, the meaning must not change, and the fingerprint must always be the same |
| 5 | **Fareza sees the draft as cards and examples** before the compiler uses it |

- **A trap to guard, as an example:** many JSON readers take a number as inexact; the standard requires exact numbers (VALUE-4), so a number is written as text.
- **The translator from the standard's notation** (point 3 above) is a Python tool built on the reference calculator's reader — an importer, never a second compiler.
- *(D-152)* **Guard 2 applied:** the base of the format entered the specification — [the module text format](12-module-text-format.md); the system's seven forms stay a draft, each entering with the design of the component that owns it.

*Costs:* the source moves away from the standard's notation (meaning kept equal, proved mechanically by the translator and the conformance tests); developers may find a structured document less pleasant than the notation (a notation could later be offered as a way in, translated into the document); the view for agents is not yet proven. Answers Q-14.

### Module store

*(D-62)*

1. **The store is only ever added to**, like the kernel. It holds **versions** — content plus freeze record: number, when, who, previous version (CHANGE-3), the authors of the draft (D-164), who confirmed each expected result (D-166, D-169), fingerprint, modules used with their exact versions (CHANGE-14), versions of the forms used (D-61), the implementation that ran the examples (`form/08` §2.6); the transcript of steps and a conversation may be attached as evidence, not required (as D-35) — and **statements by the owner**: deprecated (with its replacement) and withdrawn (with its reason) (CHANGE-8 – CHANGE-12). Nothing is ever edited.
2. **Every module has one home, which gives its version numbers.** Numbers run in sequence without gaps (CHANGE-2); if one module could be frozen in two places, both could make "version 4". The home of a **community module** is the Community OS store; the home of an organisation's **private module**, its application included, is **that organisation's store**. **Freezing needs the home; reading and installing do not**, so a kernel never waits for Community OS in daily work (D-38). Freezing a community module needs a connection; freezing is rare.
3. **Two places, one mechanism.** The **Community OS store**: home of every community module and the catalog of the ecosystem. **The local store of every organisation**: copies of every version the organisation has used, and the home of its private modules; shared by its main, test, scenario, and example kernels. A version is kept **as long as something refers to it** (facts, installations, other modules) — for a version used to record facts, **forever**, since old facts must stay readable and an export carries it (D-41).
4. **From any source** (D-24), a package enters a local store after three checks — *D-218:* **four, with the home's signature** ([§4](../../4-cross-cutting.md#the-authenticity-of-module-packages)) —, **judged by C10**, the one way in for changes to the model (D-163); the store re-checks integrity only: its fingerprint matches its content; its freeze record is complete — every part of point 1 (D-169); every module it uses, down the whole chain, is present or fetched with it. *The form of a package and its door: [C10](../c10-module-lifecycle.md#modules-in-and-out) (D-168).* **A hole:** a fingerprint proves the content is **whole**, not that **its owner froze it**. *Closed by D-218:* every version with its freeze record, and the owner's statements, are **signed by the home**; a signature wrong is refused, one not yet checkable brought in only by a recorded decision ([§4](../../4-cross-cutting.md#the-authenticity-of-module-packages)).
5. **Deprecated and withdrawn** are recorded at the module's home — for a community module in Community OS's kernel (D-39) — and copied to local stores when connected. Installation refuses a withdrawn version (CHANGE-11) — *D-171:* adding it or installing it again; one already installed may be kept (D-169). *Accepted:* an organisation long without a connection may install a version already withdrawn without knowing; the system warns when it connects again. Answers for the system the standard's open question on where these markers are recorded (`form/07` §8, question 1; CF-17).
6. **Private modules** use the same root; their owner is the organisation account, unique in the ecosystem (D-39); their home is **always the organisation's store**, even when drafted in Community OS, since drafts live in C10's workspace (D-60) (answers for the system `form/02` §8, question 2).

7. **Physical form of the local store** *(D-171, at the closing of the graph; at the level of principles and shape, as the kernel's physical form, D-153)*. The local store lives **in the organisation's folder** (D-121, D-153) and is **truth**: frozen versions with their freeze records and the owner's statements. It is **backed up continuously**, like the journal, and **a freezing, or a package brought in, is confirmed only after the standby has stored it** — as an attachment (D-153, D-154). Without this, a private module or an application, whose only home is the organisation, could be lost while the facts that use it stay, and those facts could no longer be read. **Drafts** (C10's workspace) live in the same folder and are backed up, but are **not truth**. **Compiled models are derived** and rebuilt (D-63). Whether frozen versions share one physical store with the attachments — both named by fingerprint (D-34) — is detail for implementation. Tested in implementation with the kernel's tests of reliability ([§6](../../6-implementation.md#testing), stage 3).

Tested on six situations (31 Oct 2026): a member freezes a community module; an organisation installs it a month later with no connection; an organisation freezes its application; a package shared through GitHub (whole, but not yet proved authentic — *D-218:* proved by the home's signature); an owner withdraws a version many have installed; exporting a kernel.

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
6. **Which set is used.** **Writing** always uses the **current** set at the action's place in the order, backdated actions included (D-46; `form/04` §2.7). **Reading**, decided for C3 by D-101 ([C3](../c3-evaluator.md#the-questions-that-can-be-asked), point 4): by default **the set installed as known at *R*** (for *R* = now, the current set); **"with today's rules"** as an explicit choice, for restatements, always marked. The standard depends on the default: a projection for a past *R* "is never stale" (`form/06` §2.15) only if the module set is fixed at *R* too; the paper test's cases 3 and 11 (a message body produced again exactly; a regulator's report at the 30 Sep close that never changes) point the same way. **C2 decides only the mechanism:** any set can be compiled and served; the default belongs to C3 (CF-05, CF-08).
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
| 5. **Emitters** | One per caller: C4, C3, C5, C6 (API and MCP), C7, C10, C11, C12, agents, views for people, the behaviour-change report (C7, C10, C11 added by D-90; C9 withdrawn by D-109) | **Free**: they only read the intermediate representation and never change meaning |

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
- *(D-127)* **The compiler is written in the language of the core** — Rust, tried directly (D-126), confirmed by D-151 — since the evaluator reads the compiled model straight from memory, and one compiler serves everything (D-60, point 5). It is not critical in speed, so it gets no contest of languages of its own. A small compiler is tested in the prototype of the joint session, in three tiers (changed by D-133): [C1, result of part S4](../c1-kernel/README.md#result-of-part-s4--the-test-bench).
