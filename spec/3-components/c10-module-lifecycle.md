# C10 — Module lifecycle

*Component file, started 26 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — the one way in for changes to the model (D-110). Its path: [§2 Main paths](../2-architecture.md#main-paths), path 5. Its place in the order of work, with the graph's part E (quality): D-91.*

## Specification

### Concept and boundaries

*(D-163)* Root question: **how does a change of meaning enter the model an organisation uses, without anything breaking silently?** Its role in one sentence, from the boundary review (D-110): **the one way in for changes to the model.**

| The module lifecycle does | It does not (whose it is) |
|---|---|
| Keeps drafts in its workspace, changed only through closed steps (D-60) | Compile (C2; it asks) |
| Judges freezing — the one judge (D-52, D-60) | Run examples or compute the impact (C3; it asks, doors 6 – 8) |
| Hands a frozen version to C2's store, which re-checks integrity only (D-60) | Store versions (C2) |
| **Judges a package from any source before it enters a local store** — the three checks of D-62: the fingerprint matches, the freeze record is complete, every module used is present or fetched with it — *D-218:* and a fourth, **the home's signature** ([§4](../4-cross-cutting.md#the-authenticity-of-module-packages)) | Record facts: the cut and the installation are recorded by C4 (D-23) |
| Plans chained installs; runs the three phases of installing; shows the behaviour-change report and the outgoing effects before installing (D-23) | Decide who may read the model, a draft, or a report (C12) |
| **Plans the installation of the birth action**, as of every installation; C4 records it, with the two exceptions of birth (D-41) | Hosting, review, and distribution in the community (Community OS, D-09); governance (D-24) |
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

**Tested on six cases** (26 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance, tax | A member freezes a tax module that uses another owner's finance module | ✓ Frozen at its home, Community OS, by the rules installed there (D-86). *Found:* a draft written in an organisation's environment must reach the home to be frozen — part F |
| 2 | Sales | An organisation installs a new version of a sales module that sends messages | ✓ As decided (D-23, D-80, D-81, D-105) |
| 3 | Any | An agent fixes a module through the Studio; a person freezes it | ✓ *Found:* whether freezing, like an approval (D-26), is never accepted through an agent's door — part C |
| 4 | Any | A package from GitHub enters an organisation with no connection | ✓ once judged here; before, D-62 named the checks but not their judge, so the model could come in with none |
| 5 | System | A broken version of the Studio is replaced | ✓ Through the floor (discipline 4) |
| 6 | System | The birth action installs the birth package | ✓ once planned here; before, the birth installed past the lifecycle. Nothing is shown before it, since nothing is installed yet |

### The draft workspace

*(D-164)* Root question: **before it is frozen, where does a change of meaning live, who may touch it, and how?**

**Kept:** a draft is not a fact and is not referred to by other content (CHANGE-4); it lives in this component's workspace, compiled by C2 on demand, never stored as a version (D-60); it may be used in a scenario over real data (D-40, D-57), which inherits its creator's read permissions (D-25); an agent touches a draft only through the draft operations its workflow's "may do" names — *guarded by C10 (D-169)* — and never freezes (D-83, D-89); expected results written by an agent stay proposals until a person confirms them (D-77); a developer may edit the document directly, since the judge is the same (D-61). *D-204:* an agent never sends a whole module text, only draft operations; the Studio's agent is an ordinary workflow ([C6](c6-doors-in.md#building-through-the-studio)).

1. **Several drafts of one module may exist at once.** Every draft names **its base** — the frozen version it starts from, or none for a new module. **At freezing, the base must be the latest version**; a draft overtaken by another freezing is refused, with the differences shown, and is brought up to date first — as a cut overtaken by another cut is prepared again (D-96).
2. **Who may touch a draft:**

| Matter | Rule |
|---|---|
| **Starting a draft** | Anyone, from any version they may read. *(D-169)* Of the organisation's own modules, those holding "may draft"; a draft of another owner's module is always an offer |
| **The owner of a draft** | **The owner account of its module** — for a private module, the organisation, not the person who started it — so that a draft never leaves with a person, and an administrator can take it over |
| **Reading and changing** | Its creator and the people they invite; the administrators of the owner account always. *(D-169)* A creator's access ends when they leave the owner account; their drafts go on the handover list (C7) |
| **Rights within an organisation** | **"May draft"** and **"may freeze"** the organisation's own modules are content in the base module Permissions, like "who may install" (D-54) — mechanism, not policy (D-163, discipline 3) |
| **A draft of another owner's module** | May be made, but **never frozen** by its maker — only the owner creates addresses under its name (ADDRESS-6); it may only be **offered to the owner** ([Modules in and out](#modules-in-and-out), D-168). *(D-169)* It belongs to its maker's account until accepted |

3. **Who wrote it is recorded.** The freeze record names **the authors of the draft** — the people and agents who made its steps, an agent with the party it acted for — beside who froze it (CHANGE-3). *(D-169)* The party is named as such, and as an author only if it made steps; who confirmed each expected result is noted apart (D-166). Closes a hole: a complete record of who drafted, froze, and installed, required from day one (D-24, condition 3), had no place for who drafted.
4. **The closed list of draft operations is derived from the forms**, never written by hand: for every kind of card (concept, property, choice list, rule, constraint, bridge, kind of action, reaction, mapping, read rule, workflow, example), **add, change, remove**; and a small set at the level of the module — start a draft, change the version of a module used, ask for its holes, run its examples, **bring it up to date** (*D-169:* its steps replayed on the new base; a card changed by both, the person chooses), discard the draft. Removing a card that exists in the base is allowed in a draft and refused at freezing, since an address never disappears (CHANGE-6); removing a module from an application is judged by CHANGE-17 instead ([Installing](#installing), D-169). The exact list is generated from the forms in implementation.

**Tested on six cases** (26 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Two members of staff change version 3 of a sales module at once | ✓ The first freezes version 4; the second is refused, sees the differences, brings the draft up to date, and freezes version 5 |
| 2 | Finance | A community member drafts a fix to another owner's finance module | ✓ The draft may be made, never frozen by its maker; offered to the owner (part F) |
| 3 | Any | A person and the Studio's agent build a private module in a chat | ✓ The agent uses draft operations; its expected results stay proposals; both are named as authors |
| 4 | Any | A developer edits the JSON document directly | ✓ The same judge; the developer named as author |
| 5 | Payroll | A draft of payroll tried in a scenario by a person who may not read salaries | ✓ The scenario inherits the creator's rights; salaries stay closed |
| 6 | Any | The person who started a draft leaves the organisation | ✓ The draft is the organisation's; an administrator takes it over |

### Freezing

*(D-165)* Root question: **when may a draft become a version that never changes again, and who decides?** Most of the checks were already decided, form by form, each in its four boxes; this part **assembles them into one gate** and closes three gaps.

1. **The stages of the freeze gate:**

| Stage | Content | From |
|---|---|---|
| **0. Admission** | The person holds "may freeze" and belongs to the module's owner account; at the module's home; the draft's base is the latest version; the draft is not empty | D-62, D-164; the PoC |
| **1. Compiling** | No holes: every check of the forms at freezing — properties, rules, kinds of action (generic kinds only in the configuration layer), settings, reactions, mappings, read rules, workflows; *D-231:* holds for a duty of law ([the format](c2-model-store/12-module-text-format.md#the-hold-for-a-duty-of-law)) | D-68 – D-85 |
| **2. Against the previous version** | Addresses never disappear (CHANGE-6); no change of meaning at an address (CHANGE-7); the kind of change computed, not stated (CHANGE-5); configuration modules only grow (D-84); widening of authority marked (D-80 – D-83) | The standard; D-84 |
| **3. Per module set** | One version per module (CHANGE-16, D-77); no withdrawn version added or installed again (CHANGE-11) — *D-169:* one already installed may be kept, shown in the report and in health with its replacement; no cycle of reactions (D-80); every mapping and workflow a consequence names is found in the set (D-161); a property marked "at most one contribution" has at most one (D-166); *D-197:* no two incoming mappings of one sender can fit one message ([C6](c6-doors-in.md#messages-from-outside)). *D-268:* **a view module's checks of installation and its examples `shows` run against the set**, a break refused naming the part ([C13](c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)). For an application: it holds every configuration module and changes no computed result (D-87); no module used by recorded facts removed (CHANGE-17, D-169) | The standard; D-77 – D-87 |
| **4. Mandatory quality rules** | Those installed at the module's home (D-86): every setting has a rule on who may change it (D-79); the bounds of the rule language (D-160); the personal mark (point 3) | D-86 |
| **5. Examples** | Every expected result confirmed by a person or an independent session (D-166); every example passes with its module's own set (PROOF-6), those of accept and reject submitted through C4 in their example kernel (D-108); run again with every new version of a module used (PROOF-24); an example replaced because it failed reported as a behaviour change (PROOF-22) | The standard; D-108 |
| **6. A person decides** | They see the differences as cards, the Studio's warnings, and the behaviour-change report; they freeze; the freeze record is stored with the authors of the draft (D-164). *D-263:* **every rule pointing to a clause whose text that holds, or place, changed is changed in the draft or confirmed "still right" by the person**, from a door used directly, the confirmation kept in the freeze record ([C13](c13-presentation/03-text.md#a-rule-and-its-clause)) | D-23, D-61, D-86; D-263 |

   **After admission, every finding is gathered**, not stopped at the first, so that an author sees every hole at once — as the write gate gathers (D-93). The Studio's warnings never refuse (D-86).
2. **Freezing only from a door a person uses directly.** An agent may prepare everything and **ask** for freezing; the freezing counts only when the person confirms it from their own door — an app, a link — never through an agent's door, even with the person's token, as for approvals (D-26). Otherwise an agent holding a person's token could freeze in their name.
3. **The personal mark** (CONCEPT-20, a MUST of the standard, its notation provisional, appendix A; the standard's vocabulary already states it):

| Case | Rule |
|---|---|
| **A version frozen in the system** | Always required, by the mandatory quality rules (D-23, D-42) |
| **A package frozen at another home** | Not judged again by our quality rules; only the three checks of integrity (D-163) — *D-218:* and the home's signature |
| **A property with no mark in such a package** — the standard's conformance modules among them | **Treated as personal**: closed unless opened (D-25), and open to redaction (D-169). Conformance results do not change, since examples run without the read gate |

**Tested on six cases** (26 Nov 2026), chosen before the test:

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

**Kept:** examples are proof, contract, and teaching material (D-77; `form/08` §2.7); the mandatory quality rules apart from the Studio's advice, both inside the one judge (D-86); an agent never proves itself (D-77); the map of coverage through the meta view (D-73, D-77). **Lesson of the PoC:** its health report meant something only when read against one installed set, its readers included mechanisms, not only rules, and over a month of data **it found no wrong number** — people found them (`PoC/DESIGN_NOTES.md` §8.4; `PoC/archived/COMPOSITION_EXPERIMENT.md`).

1. **Three layers of quality:**

| Layer | What it is | Refuses? |
|---|---|---|
| **Mandatory** — the mandatory quality rules, configuration layer (D-86) | Rules that must hold everywhere | **Yes**, at freezing (stage 4, D-165) |
| **Advice** — the Studio (D-86) | Warnings to the author | No |
| **Health** — the graph in use | Measures read **against one installed set and its facts**; content in the Studio, over the meta view and the kernel together (D-73; C3, two sources in one formula), never code; the kernel's numbers per property given in the meta view (D-203) | **Never** |

   **The correctness of numbers comes only from examples** — a module's examples, and the organisation's acceptance tests (D-77). Health shows only what is dead or lagging; it does not promise to find a wrong number.
2. **The health measures of v1** — the PoC's six, adapted, and five of the system's own (added by D-181 and D-182). Content of the Studio, so the list grows without a new version of the system:

| Measure | Meaning in the system | From the PoC |
|---|---|---|
| **Never filled, never read** | A property no fact fills and no rule or mechanism reads — a problem | Dead term, split in two |
| **Filled, not read by rules** | Information only: a date or a label is read by people (in the PoC this list grew too long to use) | Dead term, split in two |
| **Never filled** | A property no fact ever fills | Empty column |
| **Empty concept** | A concept with no entity in the kernel | Empty class |
| **Not written by any kind of action** | A concept or property that no kind of action of the set writes | Replaces the unfilled role |
| **Lagging version** | A newer version exists, or the version used is deprecated or withdrawn | Lagging pin |
| **Installed, not recording** | A module still installed whose properties no new fact uses within the window the measure states (D-169). Replaces the orphaned fact, **which cannot happen**: a module whose facts exist is never uninstalled | Replaces the orphaned fact |
| **A reaction not computable** | A reaction whose condition is not computable for some entity | New |
| **A rule with no example** | The map of coverage (D-77) | New |
| **A concept open to no one** | No read rule opens it (D-82) | New |
| **Closed because a rule cannot tell** *(D-182)* | The values and entities closed because the condition of a closing is not computable or empty — for readers it was not written about too ([C12](c12-read-gate.md#how-it-judges)) | New |
| **A read rule no example sees** *(D-181)* | Dropped from the set, no example fails: a dead rule, such as one opening a property to readers for whom its concept is not open ([format](c2-model-store/12-module-text-format.md#the-read-rule)) | New |

3. **Who confirms an expected result.** For every example, **who confirmed its expected result** is noted — *D-169:* in the freeze record, not in the module text; a confirmation accepted only from a door the person uses directly —: a person, or **an independent session that does not see the rule** (as the PoC's "accountant"). **Freezing is refused** while any active example has an expected result written by an agent alone (stage 5, D-165). Without this, one agent could write a rule and its proof.
4. **A slot: "at most one contribution"** — an **extension of the system** (`form/06` §2.11 has no such mark). An open computed property may carry the mark **at most one contribution**; a module set with two contributors to such a property is **refused at freezing** (stage 3, D-165), naming both modules — counted by the compiler's linking per set, reported at stage 3 (D-169). With it, a replaceable part — a tax computed by one of several modules — is written safely, and two installed together never count twice. **A tool authors may use, not a rule on how modules are cut** (the discussion of 26 Nov 2026). As closing an open property is refused (`form/06` §2.11), adding the mark to an open property in a later version is refused at stage 2; removing it is allowed. Proved by examples, then proposed to the standard (CF-44).

**Tested on six cases** (27 Nov 2026), chosen before the test:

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

**Kept:** installing is a fact in the organisation's kernel, its actor the person who installs; three phases — preparation beside the old set, one cut, clean-up (D-23, D-109); the behaviour-change report and every outgoing effect shown before installing, the effects of door 38 apart (D-23, D-80 – D-83); the numbers of the impact on real data, computed by C3 in the background with the kept values of the next set, in one pass, complete or openly partial, passing C12 (D-105 – D-107); the decision after the preparation (D-108); the defaults of settings recorded in the installation action (D-79); one version per module (CHANGE-16); the cut names the state its preparation was built on, and an old violation of a new constraint does not block and is reported apart (D-96); **a module whose content is used by recorded facts is never uninstalled** (CHANGE-17). *D-243:* the cut holds writing ≤ 1 second; the behaviour-change report computed in the preparation as a heavy report ([§6](../6-implementation.md#targets-and-failure-criteria)).

1. **The way to install.** Installing is always freezing a new version of the application and installing it (D-87). So that this is easy:
   - **Three closed steps** make the application's next draft from the installed one: **add a module**, **move a module to a version**, **remove a module**. C10 computes the plan of chained installs — every version that must change with it (door 37).
   - **Freezing the application and installing it are one confirmation**, by a person who holds both "may freeze" (D-164) and "who may install" (D-54), **from a door that person uses directly** — never through an agent's door, as for freezing (D-165) and approvals (D-26). An agent may prepare and propose; it never installs. *(D-169)* The preparation runs on the set of the application's draft (D-63); the freeze gate runs on it then, and once more at the confirmation, which freezes the application and makes the cut.
   - **When the chain is not ready** — a module of another author has no version using the new one — the install is refused, naming the module waited for and both versions that would be needed (D-23, CHANGE-16; D-169), and the plan shows **the newest set that can be installed now**.
   - Removing a module whose content is used by recorded facts is refused, naming it (CHANGE-17) — checked at the application's freezing and **again at the cut** by C4, since a fact may enter between (D-169); it stays installed, and health shows it as "installed, not recording" (D-166). *D-192:* its reactions and workflows may be paused, a setting; resuming is as installing ([C5](c5-reactions-and-clock.md#reactions-across-time)).
2. **What the person sees before deciding** — beside what is kept above:

| Added | Rule |
|---|---|
| **Settings with no value** | A new setting with no default and no fact may be filled in the installation action itself. Left empty, a rule reading it is honestly not computable (D-102) |
| **The responsible person of a module's reactions** *(D-190)* | By default the installer; another may be named in the installation action, kept as a setting, as for a workflow ([C5](c5-reactions-and-clock.md#a-reactions-own-action)) |
| **The responsible person of a workflow** | By default the installer (D-26, D-89); another may be named in the installation action, kept as a setting of the workflow (D-83), changed under its rule like any setting (D-79; D-169) |
| **What fires at once** *(D-189)* | For every reaction with `fire_existing`, how many entities already yes would fire at the cut ([C5](c5-reactions-and-clock.md#deciding-what-fires)) — *D-193:* only a reaction added or changed; shown likewise before resuming a paused module ([C5 closing](c5-reactions-and-clock.md#closing)) |
| **What a workflow may see** *(D-180)* | For every workflow in the set: what its agent may see, **its personal properties shown apart** — a woken agent reads by its workflow alone ([C12](c12-read-gate.md#who-reads)) |
| **Doors becoming stricter** *(D-195)* | Every door whose content becomes stricter — a new required property, a new constraint, computed by comparing the two versions (CHANGE-5) — or whose address is marked deprecated, with **the actors who wrote through it recently**, from the indexes by actor and kind (D-119); so the installer knows which outside applications to fix before deciding. *A widening of this part, named openly* ([C6](c6-doors-in.md#the-shape-of-the-doors)) |
| **An incoming mapping for many senders with no guard** *(D-207)* | An incoming mapping whose sender is a concept, and whose kind of action has no constraint reading the actor: one sender may touch another's entities; **a warning**, the guard being content ([C6](c6-doors-in.md#closing)) |
| **A field computed from a closed value** *(D-215)* | A field of an outgoing mapping — an e-mail's text — computed from a property closed to some readers, while the field's own property is not closed as tightly: the closed value could leave inside it; **a warning, not a refusal** ([C11](c11-doors-out.md#the-outgoing-mapping-and-its-content)) |
| **A dead entry of a workflow** *(D-201)* | An entry of "may see" that reads `subject_key`, in a workflow no reaction of the set wakes with gathering: it opens nothing; **a warning, not a refusal**, since a reaction that gathers may come from another module later ([C6](c6-doors-in.md#agents-at-work)) |
| **Proposals still waiting** | Those the new version would affect — *D-169:* found in the preparation, C10 asking C4's door "check only" with the next set for each — are named in the report and **not cancelled**; an approver later sees "would be rejected now" (D-93, D-94), since an approved proposal is checked with the set in force at approval |

3. **The advance approval is per module version.** The person who installs a version of a module gives the advance approval for its reactions, the direct actions of its workflows within their limits (D-95), and its incoming mappings and their kinds of action (D-81) — while that version is installed. **A module not changed by an installation keeps the approval of the person who installed its version.** So a handover when a person leaves (C7) names exactly the versions they installed. *D-178:* the approval also covers recording the proposals of its workflows, as their approver of record; another person may take it over by the kind "take over", with no new version ([C7](c7-identity.md#closing)).
4. **A cut overtaken by another cut** is prepared again automatically, and **the person is asked again**, shown what changed (D-96). *(D-169)* The application's draft, overtaken too, is brought up to date by replaying its closed steps on the application now installed. A person always decides on the latest effects; it happens rarely.

**Two points made precise** (promises of D-161): settings for the whole organisation are recorded on **the organisation's own entity**, recorded at birth (D-85, D-88); **the organisation's own modules** — where closing read rules may be written (D-82) — are those whose owner is the organisation's account (D-39).

**Tested on six cases** (27 Nov 2026), chosen before the test:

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

**Kept:** every module has **one home**, which gives its numbers — Community OS for a community module, the organisation's store for a private one; freezing needs the home, reading and installing do not (D-62); a package from any source enters a local store after three checks, judged here (D-62, D-163); downloading is not installing (D-39); the authenticity of a package — *D-218:* signed by its home ([§4](../4-cross-cutting.md#the-authenticity-of-module-packages)); an export carries every module version used (D-41).

1. **The module package and its door** (D-13, criterion 6):

| Matter | Rule |
|---|---|
| **What a package holds** | One or more frozen versions, each **the module document and its freeze record** — *D-218:* with **its home's signature**; the modules they use, or fetched later; the markers "deprecated" and "withdrawn" known when it was made, copied as at the home (D-62) |
| **What it never holds** | **Drafts and facts** |
| **One form for every way** | A download from Community OS, GitHub, a file carried by hand, and the export of a kernel |
| **The door "bring in a package"** | From a file or an address — *D-269:* the home serves a package to it, **to whoever the read rules of the model allow** (D-82, point 7) ([C13](c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)): the three checks — *D-218:* four, with the signature; one not yet checkable only by a recorded decision —, *D-235:* a form version this release does not read refused, `form_version_unknown`, naming the first release that reads it ([§4](../4-cross-cutting.md#between-unitis)) — *D-245:* read from the freeze record; a package holding one version not read refused whole [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section) —, then into the local store. *(D-169)* It needs "who may install"; versions missing are fetched when connected. **Installing stays a step of its own**, through "add a module" (D-167). A package holding a draft is refused at the door |

2. **A draft goes home.** A draft may be **sent to its module's home**, naming its base and its authors (D-164):

| Sent by | At the home |
|---|---|
| A person of the owner who may draft there | **A draft** in the workspace, frozen there as usual (D-165) |
| Anyone else | **An offer to the owner**, who **accepts** it — it becomes the owner's draft, the sender named among its authors — or **declines** it with a reason; both recorded as facts at the home. *(D-169)* Through three kinds of action in System — send an offer, accept, decline; for an organisation's module, those who may freeze may accept |

   For a module whose home is an organisation, offers **wait in Community OS** until the organisation connects, so that an organisation opens no door from outside; a reason for declining returns to the sender the same way (D-169). How offers are reviewed — who judges, mentors — is governance (D-24).
3. **Publishing is sending a package to Community OS; the home stays.** No new mechanism: later versions are frozen at the home and sent again; at Community OS the package is judged by its own C10 like any other, and whether it is listed in the catalog is Community OS's policy, governance later (D-24). **Only the module text and its freeze record leave**, never facts; examples holding real personal data are already refused at freezing (PROOF-9). Since a private module's text may show an organisation's logic, publishing needs the right **"may publish"**, content in Permissions like "may freeze" (D-164), and is decided by a person **from their own door**, after seeing what will leave (D-165, D-167). **Not a fourth crossing** (D-110): a person's decision on the sending side, and **the model in** on the receiving side, with its judge. *D-208:* every call out of the module lifecycle — sending a package, a draft, or an offer, and fetching versions that are missing — is carried by the doors out ([C11](c11-doors-out.md#concept-and-boundaries), point 1). *Not chosen:* moving the home to Community OS — it needs a way to hand over the numbers safely; a copy under a member's name — a new address, so that moving the organisation's facts to it is costly.

**Tested on six cases** (27 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Any | A package from GitHub brought into an organisation with no connection | ✓ The three checks pass; into the local store; installed later through "add a module" — *D-218:* with no connection, the home's key may be unknown: then in only by a recorded decision, the signature checked when connected |
| 2 | Tax | Andi drafts his own tax module with no connection | ✓ Sent when connected; frozen at Community OS |
| 3 | Finance | Budi fixes Andi's finance module | ✓ An offer; Andi accepts it, Budi named among the authors — or declines it with a reason |
| 4 | Retail | Nusantara publishes its retail module | ✓ A package sent; the home stays Nusantara's; version 2 frozen there and sent again |
| 5 | Any | A kernel exported | ✓ The versions it used in the same form of package |
| 6 | Any | A package holding a draft | ✓ Refused at the door; a draft moves only by being sent to its home |

### Closing

*(D-169, 28 Nov 2026)* By the plan's closing: a blind paper test, a consistency check, and a comparison with the plan ([CLAUDE.md](../../CLAUDE.md) §8, rules 11 and 14).

**The blind paper test.** Eight cases, their expected results written before the test and hidden: the chain of versions; a slot; removing a module; an agent building a module; two drafts; a fix to another owner's module; a package with no connection; installing a version with effects. A fresh agent traced them by a copy of the specification with this file's tested cases removed, and the standard's normative text. **Every outcome was the expected one**; in one point the trace was right and the expectation wrong — the facts of a module kept installed may also be corrected, since its properties stay in force. It reported **36 findings**: 4 contradictions, 12 ambiguous, 16 silent, 4 promises.

| Sort | Count | What was done |
|---|---|---|
| **Texts unclear or left behind**, the answer following the decisions | 14 | Fixed in their places, marked D-169 — among them: the application's draft prepared, judged, and frozen at the one confirmation; a removal of a module checked against facts at freezing and again at the cut; a draft of the application overtaken brought up to date by replaying its closed steps; freezing a matter of the owner, not the author (§2); facts of "a module uninstalled" no longer possible (C4) |
| **Gaps decided** | 4 groups | Below |
| **Promises** of components not designed | 5 | In their notes: C5, C6, C7; C11 and C12 already noted; authenticity in §4 — *decided by D-218* |
| **As designed** | 1 | A slot on an existing open property: a new property carrying the mark |

**The gaps decided:**

1. **A withdrawn version already installed.** Keeping a version already installed is **not a new use**: stage 3 refuses only adding a withdrawn version or installing it again (CHANGE-11). It is shown plainly in the report and in health (lagging version, D-166), with the replacement suggested — *D-239:* and **on the "my list" of the installer and the administrators**, as is a deprecated version still installed ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)). Otherwise an organisation that recorded facts with it would be locked: never removed (CHANGE-17), never frozen again. Proposed to the standard (CF-45).
2. **The fences of agents in a draft.** **C10 guards** the draft operations a workflow's "may do" names, as C4 guards actions (C2 door 11 serves C10 too). **Confirming an expected result is accepted only from a door a person uses directly**, as freezing (D-165). Who confirmed each is noted in **the freeze record**, not in the module text, which keeps what its author wrote (D-61). *D-205:* **an agent never drafts the card of the workflow it runs under** — refused here; a person, or an agent under another workflow, drafts it ([C6](c6-doors-in.md#the-learning-loop)).
3. **Drafts made precise.** A draft operation **"bring up to date"**: its steps replayed on the new base; a card changed by both, the person chooses. **"May draft"** governs drafts of the organisation's own modules; a draft of another owner's module is always an offer. **A creator's access ends when they leave the owner account**; their drafts go on the handover list (C7).
4. **Offers and packages made precise.** A draft of another owner's module **belongs to its maker until accepted**. Three kinds of action in System — **send an offer, accept, decline**; for an organisation's module, those who may freeze may accept; a reason for declining returns through Community OS. **Bringing in a package needs "who may install"**; versions missing are fetched when connected.

**Compared with the plan:** every decision falls within parts A – F. Named as widening when proposed: the mark "at most one contribution" (D-166) and the right "may publish" (D-168). The Studio's warning on a step of `iterate` that does not round (D-161) placed among the Studio's first warnings, with no new decision ([C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)). **The module lifecycle is closed.**

What else is already decided of the lifecycle stays where it was decided — [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23, D-24, D-39, D-66) and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

### Discussion plan

Agreed by Fareza on 26 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). **Boundary:** the module lifecycle judges the model coming in (D-110); the graph stores and compiles (D-60); it does not compute (C3), does not record facts (C4 records the cut, D-23), and does not decide who may read (C12). **Touched only at its boundary:** the authenticity of module packages — Q-27, §4 (security); the baseline of reactions at installing — C5; the governance of the community (D-24).

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-163)**; see Specification |
| **B. The draft workspace** | **Decided (D-164)**; see Specification |
| **C. Freezing** | **Decided (D-165)**; see Specification |
| **D. Quality** — *the graph's part E (D-91)* | **Decided (D-166)**; see Specification |
| **E. Installing** | **Decided (D-167)**; see Specification |
| **F. Modules in and out** | **Decided (D-168)**; see Specification |
| **Closing** | **Done (D-169)**; see [Closing](#closing) |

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

Fareza asked how modules build on one another, seen from the user's side: a tax module on someone else's finance module, and a conflict when the finance module already computes tax that does not fit. **Agreed:** how modules are cut, and where they leave seams, is for their authors and the community, not regulated by the system. Its points of mechanism are answered: the slot and the advice to authors in [Quality](#quality) (D-166) — the mark "at most one contribution", a tool authors may use; how modules are cut stays theirs; the chain of versions in [Installing](#installing) (D-167) — refused naming the module waited for, with the newest set that can be installed now.

The stories of this discussion — finance and tax, swapping a module, the chain of versions — are candidate cases for the closing's paper test.

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created. Answered and removed: in [Freezing](#freezing) (D-165), [Installing](#installing) (D-167), and [Modules in and out](#modules-in-and-out) (D-168).*

