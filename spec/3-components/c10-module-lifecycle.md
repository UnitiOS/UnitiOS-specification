# C10 — Module lifecycle

*Component file, started 26 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — the one way in for changes to the model (D-110). Its path: [§2 Main paths](../2-architecture.md#main-paths), path 5. Its place in the order of work, with the graph's part E (quality): D-91.*

## Specification

Nothing is decided in this file yet. What is already decided of the lifecycle stays where it was decided — [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23, D-24, D-39, D-66) and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

### Discussion plan

Agreed by Fareza on 26 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). **Boundary:** the module lifecycle judges the model coming in (D-110); the graph stores and compiles (D-60); it does not compute (C3), does not record facts (C4 records the cut, D-23), and does not decide who may read (C12). **Touched only at its boundary:** the authenticity of module packages — Q-27, §4 (security); the baseline of reactions at installing — C5; the governance of the community (D-24).

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | What the lifecycle is and is not; its boundary with the graph; the floor that never depends on content (D-66) |
| **B. The draft workspace** | Who may read and change a draft; the closed list of draft operations; drafts made by agents |
| **C. Freezing** | The freeze gate, the one judge: which rules judge a freeze, the mandatory quality rules, what freezing refuses |
| **D. Quality** — *the graph's part E (D-91)* | Examples as contracts (`form/08`); the health of the graph (the PoC's six diagnoses, P2 §2.7, and what else is needed); mandatory quality rules apart from the Studio's advice; where the one judge sits |
| **E. Installing** | The plan of chained installs; the three phases; what is shown before installing; proposals still pending |
| **F. Modules in and out** | The form of a module package and the door to install it (D-13); publishing a module to Community OS |
| **Closing** | A blind paper test, a consistency check, and a comparison with this plan |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| The three stages and their owners; installing as a fact; the three phases of installing; the installer's advance approval; the behaviour-change report and the list of outgoing effects shown before installing; the personal mark required at freezing; chained installs | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23) |
| Mechanism now, governance later; the lifecycle works the same wherever it runs | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-24) |
| Community OS and organisations: downloading is not installing; owner names; levels of adjusting a module; the application | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-39) |
| The Studio as a meta module; the floor that never depends on content; one judge | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-66) |
| The draft workspace and the freeze gate are the lifecycle's; the graph's store re-checks integrity only; one compiler | [C2 shape](c2-model-store/02-shape.md#layers-and-boundaries) (D-60) |
| The set resolver; the graph's doors for the lifecycle — the register of the number of values, chained installs, the effects shown apart, the cycle check of reactions, the defaults of settings, the mandatory checks, the freeze gate, comparing two sets, compiling on demand | [C2 doors](c2-model-store/03-doors.md#doors), doors 1, 36 – 44 (D-65, D-90) |
| Configuration modules only grow; whose rules judge a freeze; mandatory quality rules and the bounds of the rule language; the Studio's first warnings; the application holds only what changes no result; the birth package | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-84, D-86, D-87, D-88, D-160) |
| The evaluator's doors for the lifecycle: running examples, the impact of a change, preparing the next set | [C3 doors](c3-evaluator.md#the-evaluators-doors), doors 6 – 8 (D-105 – D-107) |
| The cut through the write gate; a cut rejected after another cut is prepared again | [C4 special actions](c4-write-gate.md#special-actions) (D-96) |
| Writing the kernel's register of the number of values | [C1 content](c1-kernel/03-content.md#relation-to-the-model) (D-46) |

### From the discussion of 26 Nov 2026 — modules building on one another

Fareza asked how modules build on one another, seen from the user's side: a tax module on someone else's finance module, and a conflict when the finance module already computes tax that does not fit. **Agreed:** how modules are cut, and where they leave seams, is for their authors and the community, not regulated by the system. What touches this component's mechanisms is placed in its parts — not decided:

| Point | Part |
|---|---|
| **The chain of versions** — a module names the exact version it uses (`form/07` §2.5), so when a base module moves on, every module using it must freeze a new version before an organisation can move | E. Installing |
| **A slot and counting twice** — a replaceable part can already be written as an open computed property with one contribution per replacement module (`form/06` §2.11); two installed together count twice. *Proposed by Claude:* an application refused at freezing when a slot marked "one only" has two contributors | C. Freezing; D. Quality |
| **Advice to authors** — leave seams for what differs per country or organisation (settings, open properties, a separate module); a warning when two modules compute the same thing on one concept | D. Quality (the Studio's advice, not a mandatory rule) |

The stories of this discussion — finance and tax, swapping a module, the chain of versions — are candidate cases for the closing's paper test.

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created.*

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
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: refuse at freezing a consequence that names a mapping or a workflow not found in the set; a setting with no rule on who may change it; a generic kind outside the configuration layer; **when the personal mark is required** — the standard's own conformance modules leave it out, the mark being provisional (appendix A); which entity is "the organisation" that carries its settings; filling the responsible person of a workflow and the organisation's settings at installing; the installer's advance approval covering reactions, workflows, mappings, and their kinds; which modules are the organisation's own, for closings; the Studio's warning on a step of `iterate` that does not round; proposals pending when a new version is installed.
