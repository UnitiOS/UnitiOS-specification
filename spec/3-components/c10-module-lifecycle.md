# C10 — Module lifecycle

*In short:* the module lifecycle is **the one way in for changes to the model** (D-110): drafts live in its workspace, changed only through closed steps derived from the forms; it is **the one judge of freezing**, through a gate of fixed stages that gathers every finding; and it judges every package from any source — the three checks of integrity and the home's signature — before it enters a local store. **A person decides every move that binds**: agents draft and propose; a person freezes and installs, from a door they use directly. Installing is freezing a new version of the application and installing it in one confirmation, after the behaviour-change report, the outgoing effects, and the impact on real data are seen; nothing changes silently, and a module whose content is used by recorded facts is never uninstalled. Quality has three layers — mandatory rules that refuse at freezing, the Studio's advice, and health that never refuses — and the correctness of numbers comes only from examples. Its place: [§2 Components](../2-architecture.md#components) (D-20); its path: [§2 Main paths](../2-architecture.md#main-paths), path 5.

## Specification

Duties of the module lifecycle decided in other files: [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23, D-24, D-39, D-66) and [Duties already decided elsewhere](#duties-already-decided-elsewhere).

### Concept and boundaries

*(D-163)* Root question: **how does a change of meaning enter the model an organisation uses, without anything breaking silently?** Its role in one sentence (D-110): **the one way in for changes to the model.**

| The module lifecycle does | It does not (whose it is) |
|---|---|
| Keeps drafts in its workspace, changed only through closed steps (D-60) | Compile (C2; it asks) |
| Judges freezing — the one judge (D-52, D-60) | Run examples or compute the impact (C3; it asks, doors 6 – 8) |
| Hands a frozen version to C2's store, which re-checks integrity only (D-60) — *D-366:* through the graph's door 49, the one door that writes | Store versions (C2) |
| **Judges a package from any source before it enters a local store** — the three checks of D-62: the fingerprint matches, the freeze record is complete, every module used is present or fetched with it; and **the home's signature** (D-218, [§4](../4-cross-cutting.md#the-authenticity-of-module-packages)) | Record facts: the cut and the installation are recorded by C4 (D-23) |
| Plans chained installs; runs the three phases of installing; shows the behaviour-change report and the outgoing effects before installing (D-23) | Decide who may read the model, a draft, or a report (C12) |
| **Plans the installation of the birth action**, as of every installation; C4 records it, with the two exceptions of birth — its actor may be an entity created in that same action, and its facts use the versions that same action installs (D-41). *D-364:* **makes test and example kernels** through the kernel's door 9, and writes a kernel's default time zone into its register ([its doors](#its-doors), door 2) | Hosting, review, and distribution in the community (Community OS, D-09); governance (D-24) |
| Answers which module set a kernel uses at *R* or at order number *N* — the set resolver (D-65) | |

**Seven disciplines**

| # | Discipline | From |
|---|---|---|
| 1 | **The one way in for changes to the model.** Drafts, freezing, packages from outside, installing — the birth's included — all pass it. No side way: no editing the store, no change of a model that skips it | I-B2, D-110 |
| 2 | **One judge.** The Studio, agents, and editors that want to check first call the same judge | D-52, D-66 |
| 3 | **Mechanism, not policy.** The closed steps are code; which quality rules apply, and procedures, are content in modules | D-66, D-86, I-S4 |
| 4 | **A floor that never depends on content.** The lifecycle works without the Studio, so a broken Studio version can always be replaced | D-66 |
| 5 | **A person decides every move that binds.** Agents draft and propose; a person freezes and installs | D-23, D-24 |
| 6 | **Nothing changes silently for a user.** An organisation moves to a new version only by its own installation, and sees its effects first | CHANGE-1, CHANGE-15, D-23 |
| 7 | **The same wherever it runs** — in Community OS or in an organisation's own environment. Freezing needs the module's home; reading and installing do not | D-24, D-62 |

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance, tax | A member freezes a tax module that uses another owner's finance module | ✓ Frozen at its home, Community OS, by the rules installed there (D-86). *Found:* a draft written in an organisation's environment must reach the home to be frozen → [modules in and out](#modules-in-and-out), point 2 |
| 2 | Sales | An organisation installs a new version of a sales module that sends messages | ✓ As decided (D-23, D-80, D-81, D-105) |
| 3 | Any | An agent fixes a module through the Studio; a person freezes it | ✓ *Found:* whether freezing, like an approval (D-26), is never accepted through an agent's door → [freezing](#freezing), point 2 |
| 4 | Any | A package from GitHub enters an organisation with no connection | ✓ Judged here, by the checks D-62 names |
| 5 | System | A broken version of the Studio is replaced | ✓ Through the floor (discipline 4) |
| 6 | System | The birth action installs the birth package | ✓ Planned here, as every installation. Nothing is shown before it, since nothing is installed yet |

### The draft workspace

*(D-164)* Root question: **before it is frozen, where does a change of meaning live, who may touch it, and how?**

**Kept:** a draft is not a fact and is not referred to by other content (CHANGE-4); it lives in this component's workspace, compiled by C2 on demand, never stored as a version (D-60); it may be used in a scenario over real data (D-40, D-57), which inherits its creator's read permissions (D-25); an agent touches a draft only through the draft operations its workflow's "may do" names — **guarded by C10**, as C4 guards actions, C2's door 11 serving C10 too (D-169) — and never freezes (D-83, D-89); expected results written by an agent stay proposals until a person confirms them (D-77); a developer may edit the document directly, since the judge is the same (D-61). *D-204:* an agent never sends a whole module text, only draft operations; the Studio's agent is an ordinary workflow ([C6](c6-doors-in.md#building-through-the-studio)). *D-205:* **an agent never drafts the card of the workflow it runs under** — refused here; a person, or an agent under another workflow, drafts it ([C6](c6-doors-in.md#the-learning-loop)).

1. **Several drafts of one module may exist at once.** Every draft names **its base** — the frozen version it starts from, or none for a new module. **At freezing, the base must be the latest version**; a draft overtaken by another freezing is refused, with the differences shown, and is brought up to date first — as a cut overtaken by another cut is prepared again (D-96).
2. **Who may touch a draft:**

| Matter | Rule |
|---|---|
| **Starting a draft** | Anyone, from any version they may read. *(D-169)* Of the organisation's own modules, those holding "may draft"; a draft of another owner's module is always an offer |
| **The owner of a draft** | **The owner account of its module** — for a private module, the organisation, not the person who started it — so that a draft never leaves with a person, and an administrator can take it over |
| **Reading and changing** | Its creator and the people they invite; the administrators of the owner account always. *(D-169)* A creator's access ends when they leave the owner account; their drafts go on the handover list (C7) |
| **Rights within an organisation** | **"May draft"** and **"may freeze"** the organisation's own modules are content in the base module Permissions, like "who may install" (D-54) — mechanism, not policy (D-163, discipline 3) |
| **A draft of another owner's module** | May be made, but **never frozen** by its maker — only the owner creates addresses under its name (ADDRESS-6); it may only be **offered to the owner** ([Modules in and out](#modules-in-and-out), D-168). *(D-169)* It belongs to its maker's account until accepted |

3. **Who wrote it is recorded.** The freeze record names **the authors of the draft** — the people and agents who made its steps, an agent with the party it acted for — beside who froze it (CHANGE-3). *(D-169)* The party is named as such, and as an author only if it made steps; who confirmed each expected result is noted apart (D-166). *Why:* a complete record of who drafted, froze, and installed is required from day one (D-24, condition 3).
4. **The closed list of draft operations is derived from the forms**, never written by hand: *D-375:* for every form of card the module text holds ([the format, cards](c2-model-store/12-module-text-format.md#cards)) — the forms of presentation, the clause, the hold, the named reading, and the navigation among them —, **add, change, remove**; and a small set at the level of the module — start a draft, change the version of a module used, ask for its holes, run its examples, **bring it up to date** (*D-169:* its steps replayed on the new base; a card changed by both, the person chooses), discard the draft. Removing a card that exists in the base is allowed in a draft and refused at freezing, since an address never disappears (CHANGE-6); removing a module from an application is judged by CHANGE-17 instead ([Installing](#installing), D-169). The exact list is generated from the forms in implementation.

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Two members of staff change version 3 of a sales module at once | ✓ The first freezes version 4; the second is refused, sees the differences, brings the draft up to date, and freezes version 5 |
| 2 | Finance | A community member drafts a fix to another owner's finance module | ✓ The draft may be made, never frozen by its maker; offered to the owner ([modules in and out](#modules-in-and-out)) |
| 3 | Any | A person and the Studio's agent build a private module in a chat | ✓ The agent uses draft operations; its expected results stay proposals; both are named as authors |
| 4 | Any | A developer edits the JSON document directly | ✓ The same judge; the developer named as author |
| 5 | Payroll | A draft of payroll tried in a scenario by a person who may not read salaries | ✓ The scenario inherits the creator's rights; salaries stay closed |
| 6 | Any | The person who started a draft leaves the organisation | ✓ The draft is the organisation's; an administrator takes it over |

### Freezing

*(D-165)* Root question: **when may a draft become a version that never changes again, and who decides?** The checks decided form by form, each in its four boxes, are **assembled into one gate**.

1. **The stages of the freeze gate:**

| Stage | Content | From |
|---|---|---|
| **0. Admission** | The person holds "may freeze" and belongs to the module's owner account; at the module's home; the draft's base is the latest version; the draft is not empty | D-62, D-164 |
| **1. Compiling** | No holes: every check of the forms at freezing — properties, rules, kinds of action (generic kinds only in the configuration layer), settings, reactions, mappings, read rules, workflows; *D-231:* holds for a duty of law ([the format](c2-model-store/12-module-text-format.md#the-hold-for-a-duty-of-law)); *D-375:* **cards in the right kind of module** — a view module holds no card of logic, an application no view, and the card `navigation` is only in an application, at most one (`module.7`, `navigation.1`, [the format](c2-model-store/12-module-text-format.md#the-checks-of-the-format)) | D-68 – D-85; D-375 |
| **2. Against the previous version** | Addresses never disappear (CHANGE-6); no change of meaning at an address (CHANGE-7); the kind of change computed, not stated (CHANGE-5); configuration modules only grow (D-84); widening of authority marked (D-80 – D-83) | The standard; D-84 |
| **3. Per module set** | One version per module (CHANGE-16, D-77); no withdrawn version added or installed again (CHANGE-11) — one already installed may be kept (D-169; below); no cycle of reactions (D-80); every mapping and workflow a consequence names is found in the set (D-161); a property marked "at most one contribution" has at most one (D-166); *D-197:* no two incoming mappings of one sender can fit one message ([C6](c6-doors-in.md#messages-from-outside)). *D-268:* **a view module's checks of installation and its examples `shows` run against the set**, a break refused naming the part ([C13](c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)) — *D-368:* with the code `view_breaks` ([§4](../4-cross-cutting.md#the-catalogue-of-codes)). For an application: it holds every configuration module and changes no computed result (D-87); no module used by recorded facts removed (CHANGE-17, D-169) | The standard; D-77 – D-87 |
| **4. Mandatory quality rules** | Those installed at the module's home (D-86): every setting has a rule on who may change it (D-79); the bounds of the rule language (D-160); the personal mark (point 3) | D-86 |
| **5. Examples** | Every expected result confirmed by a person or an independent session (D-166); every example passes with its module's own set (PROOF-6), those of accept and reject submitted through C4 in their example kernel (D-108); run again with every new version of a module used (PROOF-24); an example replaced because it failed reported as a behaviour change (PROOF-22). *D-354:* **the module lifecycle's runner of examples** runs them here: compute, accept, and reject examples through the evaluator's door 6; **examples of the kind `react`** in an example kernel made through its door "the birth of a kernel", the starting facts and each step's action recorded through the write gate, the clock set through C5's door 1, the firings of each step asked of C5's door 3 and compared exactly ([C5](c5-reactions-and-clock.md#its-doors)); **examples `shows`** through presentation's door 5 ([C13](c13-presentation/01-concept.md#its-doors)); *D-355:* **examples of the kind `sees`** through the read gate's door 1 on the example kernel, the reader taken from the example and the time of reading its `read_at`, set through C5's door 1 — door 1 then answers the reasons of what is closed ([C12](c12-read-gate.md#its-doors)); *D-365:* **every kind of example has its route** — `call`, `agent`, `message_in`, `message_out`, and `answer` among them —, each in an example kernel prepared by the module lifecycle ([its doors](#its-doors), doors 3 and 4) | The standard; D-108; D-354; D-355; D-365 |
| **6. A person decides** | They see the differences as cards, the Studio's warnings, and the behaviour-change report; they freeze; the freeze record is stored with the authors of the draft (D-164). *D-263:* **every rule pointing to a clause whose text that holds, or place, changed is changed in the draft or confirmed "still right" by the person**, from a door used directly, the confirmation kept in the freeze record ([C13](c13-presentation/03-text.md#a-rule-and-its-clause)). *D-354:* a confirmed act of freezing reaches the module lifecycle from identity's confirmation page ([C7](c7-identity.md#its-doors), door 12) | D-23, D-61, D-86; D-263 |

   **After admission, every finding is gathered**, not stopped at the first, so that an author sees every hole at once — as the write gate gathers (D-93). The Studio's warnings never refuse (D-86).

   **A withdrawn version already installed** (D-169). Keeping a version already installed is **not a new use**: stage 3 refuses only adding a withdrawn version or installing it again (CHANGE-11). It is shown plainly in the report and in health (lagging version, D-166), with the replacement suggested — *D-239:* and **on the "my list" of the installer and the administrators**, as is a deprecated version still installed ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)). *Why:* otherwise an organisation that recorded facts with it would be locked — never removed (CHANGE-17), never frozen again. Proposed to the standard (CF-45).
2. **Freezing only from a door a person uses directly.** An agent may prepare everything and **ask** for freezing; the freezing counts only when the person confirms it from their own door — an app, a link; identity's confirmation page, its door 12 ([C7](c7-identity.md#its-doors)) — never through an agent's door, even with the person's token, as for approvals (D-26). Otherwise an agent holding a person's token could freeze in their name.
3. **The personal mark** (CONCEPT-20, a MUST of the standard, its notation provisional, appendix A; the standard's vocabulary already states it):

| Case | Rule |
|---|---|
| **A version frozen in the system** | Always required, by the mandatory quality rules (D-23, D-42) |
| **A package frozen at another home** | Not judged again by our quality rules; only the three checks of integrity (D-163) and the home's signature (D-218) |
| **A property with no mark in such a package** — the standard's conformance modules among them | **Treated as personal**: closed unless opened (D-25), and open to redaction (D-169). Conformance results do not change, since examples other than `sees` run without the read gate (D-355) — *D-365:* the standard's kinds, `compute`, `accept`, and `reject`, never pass it |

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Trade | Nusantara freezes its private module with a credit rule | ✓ Its examples pass; the warning on an optional value not guarded is shown and does not refuse |
| 2 | Any | An agent asks to freeze through MCP | ✓ Recorded only as a request; the person confirms in an app |
| 3 | Finance | Version 4 of a community finance module removes an address | ✓ Refused at stage 2, naming the address |
| 4 | Any | A module of the standard's conformance cases, with no personal mark, enters as a package | ✓ Accepted; its unmarked properties treated as personal |
| 5 | Any | An application that leaves out Permissions | ✓ Refused at stage 3 |
| 6 | Pricing | Two reactions of two authors set each other off | ✓ Refused at stage 3; the way out — a proposal, or once per day (D-80) |

### Quality

*(D-166)* Root question: **how do we know a graph is good, and who says so when it is not?** This part is also **the graph's part E** (D-91).

**Kept:** examples are proof, contract, and teaching material (D-77; `form/08` §2.7); the mandatory quality rules apart from the Studio's advice, both inside the one judge (D-86); an agent never proves itself (D-77); the map of coverage through the meta view (D-73, D-77).

1. **Three layers of quality:**

| Layer | What it is | Refuses? |
|---|---|---|
| **Mandatory** — the mandatory quality rules, configuration layer (D-86) | Rules that must hold everywhere | **Yes**, at freezing (stage 4, D-165) |
| **Advice** — the Studio (D-86) | Warnings to the author | No |
| **Health** — the graph in use | Measures read **against one installed set and its facts**; content in the Studio, over the meta view and the kernel together (D-73; C3, two sources in one formula), never code; the kernel's numbers per property given in the meta view (D-203) | **Never** |

   **The correctness of numbers comes only from examples** — a module's examples, and the organisation's acceptance tests (D-77). Health shows only what is dead or lagging; it does not promise to find a wrong number.
2. **The health measures of v1** — twelve. Content of the Studio, so the list grows without a new version of the system:

| Measure | Meaning in the system |
|---|---|
| **Never filled, never read** | A property no fact fills and no rule or mechanism reads — a problem |
| **Filled, not read by rules** | Information only: a date or a label is read by people |
| **Never filled** | A property no fact ever fills |
| **Empty concept** | A concept with no entity in the kernel |
| **Not written by any kind of action** | A concept or property that no kind of action of the set writes |
| **Lagging version** | A newer version exists, or the version used is deprecated or withdrawn |
| **Installed, not recording** | A module still installed whose properties no new fact uses within the window the measure states (D-169). Replaces the orphaned fact, **which cannot happen**: a module whose facts exist is never uninstalled |
| **A reaction not computable** | A reaction whose condition is not computable for some entity |
| **A rule with no example** | The map of coverage (D-77) |
| **A concept open to no one** | No read rule opens it (D-82) |
| **Closed because a rule cannot tell** *(D-182)* | The values and entities closed because the condition of a closing is not computable or empty — for readers it was not written about too ([C12](c12-read-gate.md#how-it-judges)) |
| **A read rule no example sees** *(D-181)* | Dropped from the set, no example fails: a dead rule, such as one opening a property to readers for whom its concept is not open ([format](c2-model-store/12-module-text-format.md#the-read-rule)) |

3. **Who confirms an expected result.** For every example, **who confirmed its expected result** is noted: a person, or **an independent session that does not see the rule**. *(D-169)* It is noted in **the freeze record**, not in the module text, which keeps what its author wrote (D-61); a confirmation is accepted only from a door the person uses directly, as freezing (D-165). **Freezing is refused** while any active example has an expected result written by an agent alone (stage 5, D-165). Without this, one agent could write a rule and its proof.
4. **A slot: "at most one contribution"** — an **extension of the system** (`form/06` §2.11 has no such mark). An open computed property may carry the mark **at most one contribution**; a module set with two contributors to such a property is **refused at freezing** (stage 3, D-165), naming both modules — counted by the compiler's linking per set, reported at stage 3 (D-169). With it, a replaceable part — a tax computed by one of several modules — is written safely, and two installed together never count twice. **A tool authors may use, not a rule on how modules are cut**: how modules are cut, and where they leave seams, is for their authors and the community. As closing an open property is refused (`form/06` §2.11), adding the mark to an open property in a later version is refused at stage 2; removing it is allowed; so a slot on an existing open property is a new property carrying the mark (D-169). Proved by examples, then proposed to the standard (CF-44).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance, tax | Andi's finance module with tax as a slot marked "at most one" | ✓ An organisation chooses Andi's tax or Budi's |
| 2 | Finance, tax | An organisation puts both tax modules in its application | ✓ Refused when the application is frozen, naming both modules |
| 3 | Pricing | The Studio's agent writes a discount rule and its examples | ✓ Freezing refused until a person confirms the expected results |
| 4 | Trade | Nusantara after a month of use | ✓ Document dates shown as information, not a problem; one empty concept seen |
| 5 | Rental | A shop moves from Alex's rental module to RentPro | ✓ Alex's module stays installed, shown as "installed, not recording"; no orphaned fact |
| 6 | Stock | A stock number wrong because of a wrong conversion of units | ✓ Health does **not** find it, nor promises to; the organisation's acceptance tests catch it |

### Installing

*(D-167)* Root question: **how does an organisation move to a new version without anything changing silently?**

**Kept:** installing is a fact in the organisation's kernel, its actor the person who installs; three phases — preparation beside the old set, one cut, clean-up (D-23, D-109); the behaviour-change report and every outgoing effect shown before installing, the effects of door 38 apart (D-23, D-80 – D-83); the numbers of the impact on real data, computed by C3 in the background with the kept values of the next set, in one pass, complete or openly partial, passing C12 (D-105 – D-107; [C12](c12-read-gate.md#its-doors), door 5); the decision after the preparation (D-108); the defaults of settings recorded in the installation action (D-79); one version per module (CHANGE-16); the cut names the state its preparation was built on, and an old violation of a new constraint does not block and is reported apart (D-96); **a module whose content is used by recorded facts is never uninstalled** (CHANGE-17). *D-243:* the cut holds writing ≤ 1 second; the behaviour-change report computed in the preparation as a heavy report ([§6](../6-targets-and-conformance.md#targets-and-failure-criteria)).

1. **The way to install.** Installing is always freezing a new version of the application and installing it (D-87). So that this is easy:
   - **Three closed steps** make the application's next draft from the installed one: **add a module**, **move a module to a version**, **remove a module**. C10 computes the plan of chained installs — every version that must change with it (door 37). *D-375:* **Beside them, the application's next draft takes the ordinary draft operations on its own cards** — read rules, examples run as acceptance tests, and the card `navigation` ([the draft workspace](#the-draft-workspace), point 4; D-87). Still one confirmation.
   - **Freezing the application and installing it are one confirmation**, by a person who holds both "may freeze" (D-164) and "who may install" (D-54), **from a door that person uses directly** — never through an agent's door, as for freezing (D-165) and approvals (D-26). An agent may prepare and propose; it never installs. *(D-169)* The preparation runs on the set of the application's draft (D-63); the freeze gate runs on it then, and once more at the confirmation, which freezes the application and makes the cut.
   - **When the chain is not ready** — a module of another author has no version using the new one — the install is refused, naming the module waited for and both versions that would be needed (D-23, CHANGE-16; D-169), and the plan shows **the newest set that can be installed now**.
   - Removing a module whose content is used by recorded facts is refused, naming it (CHANGE-17) — checked at the application's freezing and **again at the cut** by C4, since a fact may enter between (D-169); it stays installed, and health shows it as "installed, not recording" (D-166). Its facts may still be corrected, since its properties stay in force (D-169). *D-192:* its reactions and workflows may be paused, a setting; resuming is as installing ([C5](c5-reactions-and-clock.md#reactions-across-time)).
2. **What the person sees before deciding** — beside what is kept above:

| Added | Rule |
|---|---|
| **Settings with no value** | A new setting with no default and no fact may be filled in the installation action itself. Left empty, a rule reading it is honestly not computable (D-102) |
| **The responsible person of a module's reactions** *(D-190)* | By default the installer; another may be named in the installation action, kept as a setting, as for a workflow ([C5](c5-reactions-and-clock.md#a-reactions-own-action)) |
| **The responsible person of a workflow** | By default the installer (D-26, D-89); another may be named in the installation action, kept as a setting of the workflow (D-83), changed under its rule like any setting (D-79; D-169) |
| **What fires at once** *(D-189)* | For every reaction with `fire_existing`, how many entities already yes would fire at the cut ([C5](c5-reactions-and-clock.md#deciding-what-fires)) — *D-193:* only a reaction added or changed; shown likewise before resuming a paused module ([C5](c5-reactions-and-clock.md#reactions-across-time), point 1). *D-354:* computed through the evaluator — at installing by door 7, the impact of a change; before resuming by door 4, each reaction's condition over the entities at the present position |
| **What a workflow may see** *(D-180)* | For every workflow in the set: what its agent may see, **its personal properties shown apart** — a woken agent reads by its workflow alone ([C12](c12-read-gate.md#who-reads)) |
| **Doors becoming stricter** *(D-195)* | Every door whose content becomes stricter — a new required property, a new constraint, computed by comparing the two versions (CHANGE-5) — or whose address is marked deprecated, with **the actors who wrote through it recently**, from the indexes by actor and kind (D-119); so the installer knows which outside applications to fix before deciding ([C6](c6-doors-in.md#the-shape-of-the-doors)) |
| **An incoming mapping for many senders with no guard** *(D-207)* | An incoming mapping whose sender is a concept, and whose kind of action has no constraint reading the actor: one sender may touch another's entities; **a warning**, the guard being content ([C6](c6-doors-in.md#closing)) |
| **A field computed from a closed value** *(D-215)* | A field of an outgoing mapping — an e-mail's text — computed from a property closed to some readers, while the field's own property is not closed as tightly: the closed value could leave inside it; **a warning, not a refusal** ([C11](c11-doors-out.md#the-outgoing-mapping-and-its-content)) |
| **A dead entry of a workflow** *(D-201)* | An entry of "may see" that reads `subject_key`, in a workflow no reaction of the set wakes with gathering: it opens nothing; **a warning, not a refusal**, since a reaction that gathers may come from another module later ([C6](c6-doors-in.md#agents-at-work)) |
| **Proposals still waiting** | Those the new version would affect — *D-169:* found in the preparation, C10 asking C4's door "check only" with the next set for each — are named in the report and **not cancelled**; an approver later sees "would be rejected now" (D-93, D-94), since an approved proposal is checked with the set in force at approval |

3. **The advance approval is per module version.** The person who installs a version of a module gives the advance approval for its reactions, the direct actions of its workflows within their limits (D-95), and its incoming mappings and their kinds of action (D-81) — while that version is installed. **A module not changed by an installation keeps the approval of the person who installed its version.** So a handover when a person leaves (C7) names exactly the versions they installed. *D-178:* the approval also covers recording the proposals of its workflows, as their approver of record; another person may take it over by the kind "take over", with no new version ([C7](c7-identity.md#the-life-of-an-identity), point 4).
4. **A cut overtaken by another cut** is prepared again automatically, and **the person is asked again**, shown what changed (D-96). *(D-169)* The application's draft, overtaken too, is brought up to date by replaying its closed steps — *D-375:* and the draft operations on its own cards — on the application now installed. A person always decides on the latest effects; it happens rarely.

**Two points** (D-161): settings for the whole organisation are recorded on **the organisation's own entity**, recorded at birth (D-85, D-88); **the organisation's own modules** — where closing read rules may be written (D-82) — are those whose owner is the organisation's account (D-39).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Nusantara installs a sales version that sends messages | ✓ The outgoing effects seen first; Sari installs; the advance approval of the sales reactions hers only |
| 2 | Finance, tax | Finance v3 is released; Andi's tax module still uses v2 | ✓ Refused, naming Andi's tax; the plan shows staying at v2; once Andi freezes a tax version using v3, the install goes through |
| 3 | System | Budi and Eva install at the same time | ✓ Budi's cut prepared again; Budi asked again, shown the differences |
| 4 | Rental | A shop removes Alex's rental module after moving to RentPro | ✓ Refused, its facts use it; it stays installed |
| 5 | Sales | A new version brings a commission setting with no default | ✓ Filled at installing; left empty, the commission shown as not computable |
| 6 | Purchasing | A purchase proposal is waiting when a stricter purchasing version is installed | ✓ Named in the report and left waiting; the approver sees "would be rejected now" |

### Modules in and out

*(D-168)* Root question: **how does a module move between places — from GitHub into an organisation, from a laptop to its home, from an organisation to the community — without losing its trace, and without anything else leaving with it?**

**Kept:** every module has **one home**, which gives its numbers — Community OS for a community module, the organisation's store for a private one; freezing needs the home, reading and installing do not (D-62); a package from any source enters a local store after the three checks, judged here (D-62, D-163), and the home's signature (D-218, [§4](../4-cross-cutting.md#the-authenticity-of-module-packages)); downloading is not installing (D-39); an export carries every module version used (D-41).

1. **The module package and its door** (D-13, criterion 6):

| Matter | Rule |
|---|---|
| **What a package holds** | One or more frozen versions, each **the module document and its freeze record**, with **its home's signature** (D-218) — for a private module, signed by identity ([C7](c7-identity.md#its-doors), door 6); the modules they use, or fetched later; the markers "deprecated" and "withdrawn" known when it was made, copied as at the home (D-62) |
| **What it never holds** | **Drafts and facts** |
| **One form for every way** | A download from Community OS, GitHub, a file carried by hand, and the export of a kernel |
| **The door "bring in a package"** | From a file or an address — the home serves a package to it **to whoever the read rules of the model allow** (D-82, point 7; D-269, [C13](c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)). *D-354:* the system's own fetch carries no secret, so from an address it brings only what a home serves to anyone; **a package not open to all is brought in from a file**. From an address, through the doors out's door 3 ([C11](c11-doors-out.md#its-doors)). It runs the three checks and the home's signature, a signature not yet checkable letting the package in only by a recorded decision (D-218); a form version this release does not read, read from the freeze record, is refused, `form_version_unknown`, naming the first release that reads it (D-235, [§4](../4-cross-cutting.md#between-unitis)); a package holding one version not read is refused whole (D-245, [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section)); then into the local store. *(D-169)* It needs "who may install"; versions missing are fetched when connected ([C11](c11-doors-out.md#its-doors), door 3). **Installing stays a step of its own**, through "add a module" (D-167). A package holding a draft is refused at the door |

2. **A draft goes home.** A draft may be **sent to its module's home**, naming its base and its authors (D-164):

| Sent by | At the home |
|---|---|
| A person of the owner who may draft there | **A draft** in the workspace, frozen there as usual (D-165) |
| Anyone else | **An offer to the owner**, who **accepts** it — it becomes the owner's draft, the sender named among its authors — or **declines** it with a reason; both recorded as facts at the home. *(D-169)* Through three kinds of action in System — send an offer, accept, decline; for an organisation's module, those who may freeze may accept |

   For a module whose home is an organisation, offers **wait in Community OS** until the organisation connects ([C11](c11-doors-out.md#its-doors), door 4), so that an organisation opens no door from outside; a reason for declining returns to the sender the same way (D-169). How offers are reviewed — who judges, mentors — is governance (D-24).
3. **Publishing is sending a package to Community OS; the home stays.** No new mechanism: later versions are frozen at the home and sent again; at Community OS the package is judged by its own C10 like any other, and whether it is listed in the catalog is Community OS's policy, governance later (D-24). **Only the module text and its freeze record leave**, never facts; examples holding real personal data are already refused at freezing (PROOF-9). Since a private module's text may show an organisation's logic, publishing needs the right **"may publish"**, content in Permissions like "may freeze" (D-164), and is decided by a person **from their own door**, after seeing what will leave (D-165, D-167). **Not a fourth crossing** (D-110): a person's decision on the sending side, and **the model in** on the receiving side, with its judge. *D-208:* every call out of the module lifecycle — sending a package, a draft, or an offer, and fetching versions that are missing — is carried by the doors out ([C11](c11-doors-out.md#concept-and-boundaries), point 1): sending and publishing through doors 1 – 2, fetching through doors 3 – 4 ([C11 doors](c11-doors-out.md#its-doors)). *Not chosen:* moving the home to Community OS — it needs a way to hand over the numbers safely; a copy under a member's name — a new address, so that moving the organisation's facts to it is costly.

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Any | A package from GitHub brought into an organisation with no connection | ✓ The three checks pass; with no connection, the home's key may be unknown: then in only by a recorded decision, the signature checked when connected (D-218); into the local store; installed later through "add a module" |
| 2 | Tax | Andi drafts his own tax module with no connection | ✓ Sent when connected; frozen at Community OS |
| 3 | Finance | Budi fixes Andi's finance module | ✓ An offer; Andi accepts it, Budi named among the authors — or declines it with a reason |
| 4 | Retail | Nusantara publishes its retail module | ✓ A package sent; the home stays Nusantara's; version 2 frozen there and sent again |
| 5 | Any | A kernel exported | ✓ The versions it used in the same form of package |
| 6 | Any | A package holding a draft | ✓ Refused at the door; a draft moves only by being sent to its home |

### Closing

*(D-169)* Closed by a blind paper test of eight cases, their expected results written before the test and hidden, traced by a fresh agent from a copy of the specification with this file's tested cases removed, and the standard's normative text — the chain of versions; a slot; removing a module; an agent building a module; two drafts; a fix to another owner's module; a package with no connection; installing a version with effects — every outcome as expected. The gaps it found are decided in the sections above, marked D-169.

### Its doors

*(D-367)* Each door with its callers, and what is given and what is answered ([component manifests](../../implementation/2-stages.md#component-manifests)). The doors used by persons, agents, the Studio, and developers come to it through the doors in ([C6](c6-doors-in.md)); an act that binds comes confirmed from identity's confirmation page ([C7](c7-identity.md#its-doors), door 12).

| # | Door | Callers | Given → answered | From |
|---|---|---|---|---|
| | ***Kernels and sets*** | | | |
| 1 | **The set resolver** — served as the graph's door 1 | Every component ([C2 doors](c2-model-store/03-doors.md#doors), door 1) | A kernel *K* and *R*, or an order number *N* → the fingerprint of the module set it uses; for the current set, the pointer moved at the cut (D-63). Read from the installation facts through the kernel's door 2, with no model ([C2 doors](c2-model-store/03-doors.md#doors), point 2) | D-63, D-65 |
| 2 | **The birth of a kernel** | *D-364:* identity, for a main kernel — its command "found an organisation" ([C7](c7-identity.md#its-doors), door 13); the module lifecycle itself, for an example kernel — door 3; for a test kernel, an administrator of the main kernel through a door of the system's own at the doors in — its creator is its administrator ([C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package), D-88) | *D-364:* the kind of kernel, and — for a main kernel: the kernel already made by identity through the kernel's door 9 (D-354), and the founder named; for a test kernel: the main kernel it belongs to, and the application chosen — by default the main kernel's current application (D-88); for an example kernel: the module set, and the example's `zone`. **For a test or an example kernel, the module lifecycle makes the kernel itself** through the kernel's door 9, given its kind. **It writes the kernel's default time zone into the kernel's register** through the kernel's door 9 — for a main kernel the zone of the founding (D-41), for an example kernel the example's `zone` — so that the kernel never reads the model ([C1 content](c1-kernel/03-content.md#relation-to-the-model)). It then plans the birth installation — the birth package for a main kernel, the application chosen for a test kernel, the example's own set, bare, for an example kernel — and submits the birth action through the write gate → the kernel's address and the birth's result, or the write gate's rejection | D-40, D-41, D-88, D-99, D-163, D-345, D-353, D-354, D-364 |
| 3 | **Prepare an example's kernel** | *D-365:* the module lifecycle's own runner of examples (door 4) and its preview of a view's example (door 5) | A module set or a draft, and one example → a bare birth through door 2; the starting facts recorded through the write gate, never checked by constraints or required properties (PROOF-30, D-108); the clock set to the example's `read_at` through C5's door 1 (D-354) → the example kernel, discarded after use through the kernel's door 9 | D-108, D-353 – D-355, D-365 |
| | ***Examples*** | | | |
| 4 | **Run examples** — the runner of examples | The freeze gate, stage 5 ([freezing](#freezing)); at installing, stage 3, the examples `shows` of a view module (D-268); an application's examples, as acceptance tests before installing (D-77) | A module version or a draft, with its own set (`form/08` §2.6) — for a view at installing, the set to be installed → for each example, passed, or failed with what differs. Each example runs in a kernel prepared by door 3, **through the component that owns its form** — its route below (D-354, D-355, D-365) | D-77, D-108, D-268, D-354, D-355, D-365 |
| 5 | **Preview a view's example** | *D-365:* the doors in (C6), for the Studio's preview in the shell and for an agent building a view in its session through MCP Apps ([C13](c13-presentation/01-concept.md#its-doors), door 4) | A view and one of its examples `shows` → its example kernel prepared through door 3; then presentation's door 4 → the page description of the same example, for people to look at — shown before freezing, never required | D-257, D-269, D-281, D-365 |
| | ***Drafts, freezing, installing, packages*** — through the doors in | | | |
| 6 | **Draft operations** | Persons, the Studio, agents — an agent only those its workflow's "may do" names, guarded here with the graph's door 11 (D-169); a developer also by sending the document directly (D-61) | A draft and one step from the closed list derived from the forms ([the draft workspace](#the-draft-workspace), point 4) → the draft changed, with its holes as data; or refused, naming why — an agent drafting the card of its own workflow `own_workflow_card` (D-205) | D-164, D-169, D-204, D-205 |
| 7 | **The one judge, asked first** | The Studio, agents, and editors that check before freezing (discipline 2) | A draft → every finding of the freeze gate, gathered; nothing frozen | D-52, D-66, D-165 |
| 8 | **Freeze; confirm an expected result** | A person only, from a door they use directly — the confirmed act from identity's confirmation page; an agent only asks ([freezing](#freezing), point 2) | A draft → frozen: the version and its freeze record stored through the graph's door 49 ([C2 doors](c2-model-store/03-doors.md#doors), D-366); or refused — `refused_at_freezing` with every finding, `draft_overtaken`, `expected_by_agent_alone`, `two_contributors` | D-165, D-166, D-169, D-354, D-366 |
| 9 | **Install** — add a module, move a module to a version, remove a module; one confirmation | The three closed steps through the doors in — *D-375:* the application's own cards drafted through door 6 —; the confirmation by a person holding "may freeze" and "who may install", from identity's confirmation page ([installing](#installing), point 1) | The application's next draft → the report before installing ([installing](#installing), point 2); at the confirmation, the application frozen and the cut submitted through the write gate → recorded; or refused — `chain_not_ready`, naming the module waited for; a cut overtaken prepared again, the person asked again (D-96) | D-167, D-169 |
| 10 | **Bring in a package** | A person holding "who may install", through the doors in | A file, or an address fetched through the doors out → the three checks and the home's signature, then stored through the graph's door 49 (D-366); or refused — `package_refused`, `form_version_unknown`; a signature not yet checkable, `signature_not_checkable`, let in only by a recorded decision (D-218) | D-62, D-168, D-169, D-218, D-235, D-245, D-366 |
| 11 | **Send a draft or an offer to its home; publish** | A person, from their own door | A draft with its base and its authors, or a package → sent through the doors out, doors 1 – 2 ([C11](c11-doors-out.md#its-doors)); at the home, a draft or an offer to the owner ([modules in and out](#modules-in-and-out), point 2) | D-164, D-168, D-208 |

**The route of each kind of example** — door 4 *(D-354, D-355, D-365)*:

| Kind | Route |
|---|---|
| `compute`, `accept`, `reject` | The evaluator's door 6 ([C3](c3-evaluator.md#the-evaluators-doors)); accept and reject submitted through the write gate in their example kernel (D-108) |
| `call` | *D-365:* the call submitted through the write gate in its example kernel, as accept and reject (D-108). A rejection is compared with `rejected_by`; a recording with `recorded`, through the evaluator's door 6, widened: the facts the action recorded, read from the kernel's stream and stated at the level of meaning — added, ended, corrected, retracted — compared exactly, their order not compared ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-kind-of-action-a-call)) |
| `react` | C5's door 3, the starting facts and each step's action recorded through the write gate, the clock set through C5's door 1 ([C5](c5-reactions-and-clock.md#its-doors)) |
| `sees` | The read gate's door 1, the reader taken from the example and the time of reading its `read_at` ([C12](c12-read-gate.md#its-doors)) |
| `shows` | Presentation's door 5, given the example kernel prepared by door 3 ([C13](c13-presentation/01-concept.md#its-doors)) |
| `navigates` | *D-372:* presentation's door 5, widened, given the example kernel prepared by door 3: the reader's entries compared in order ([C13](c13-presentation/01-concept.md#its-doors); [the format](c2-model-store/12-module-text-format.md#the-example-of-a-navigation-navigates)) |
| `agent` | *D-365:* each attempt submitted through the write gate with the example's task and workflow; the write gate's fences and the read gate's door 9 judge it ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-workflow-agent)) |
| `message_in` | *D-365:* the doors in's door 1, "apply an incoming mapping" ([C6](c6-doors-in.md#its-doors)), then the write gate ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-message-in)) |
| `message_out` | *D-365:* the decision to send recorded through the write gate, then the read gate's doors 10 and 11 on the example kernel ([C12](c12-read-gate.md#its-doors); [the format](c2-model-store/12-module-text-format.md#the-example-of-a-message-out)) |
| `answer` | *D-365:* the doors in's door 1 on the answer, through the incoming mapping the outgoing one names ([the format](c2-model-store/12-module-text-format.md#the-example-of-an-answer)) |

**Not doors of the module lifecycle:** accepting or declining an offer — kinds of action of System, recorded through the write gate (D-169); the behaviour-change report and the impact — the graph's door 43 and the evaluator's door 7, which it asks.

*For building* — the module lifecycle's build sheet, when each door is first built, and its tests: [C10 — for building](../../implementation/components/c10-module-lifecycle.md).

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of the module lifecycle were decided outside this file. Not new decisions.

| Duty | Where decided |
|---|---|
| The three stages and their owners; installing as a fact; the three phases of installing; the installer's advance approval; the behaviour-change report and the list of outgoing effects shown before installing; the personal mark required at freezing; chained installs | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23) |
| Mechanism now, governance later; the lifecycle works the same wherever it runs | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-24) |
| Community OS and organisations: downloading is not installing; owner names; levels of adjusting a module; the application | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-39) |
| The Studio as a meta module; the floor that never depends on content; one judge | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-66) |
| The draft workspace and the freeze gate are the lifecycle's; the graph's store re-checks integrity only; one compiler | [C2 shape](c2-model-store/02-shape.md#layers-and-boundaries) (D-60) |
| The set resolver; the graph's doors for the lifecycle — the register of the number of values, chained installs, the effects shown apart, the cycle check of reactions, the defaults of settings, the mandatory checks, the freeze gate, comparing two sets, compiling on demand; *D-366:* storing a version | [C2 doors](c2-model-store/03-doors.md#doors), doors 1, 36 – 44, 49 (D-65, D-90, D-366) |
| Configuration modules only grow; whose rules judge a freeze; mandatory quality rules and the bounds of the rule language; the Studio's first warnings; the application holds only what changes no result; the birth package | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-84, D-86, D-87, D-88, D-160) |
| The evaluator's doors for the lifecycle: running examples, the impact of a change, preparing the next set | [C3 doors](c3-evaluator.md#the-evaluators-doors), doors 6 – 8 (D-105 – D-107) |
| The cut through the write gate; a cut rejected after another cut is prepared again | [C4 special actions](c4-write-gate.md#special-actions) (D-96) |
| Writing the kernel's register of the number of values — *D-364:* and of its default time zone | [C1 content](c1-kernel/03-content.md#relation-to-the-model) (D-46, D-364) |
