# C2 — Model store (the graph): Base modules, the application, and the birth package

*In short:* the content shipped with the system, built from the forms above — the configuration layer the mechanisms depend on, which cannot be uninstalled and only grows; the capability layer, useful from the first day and removable; and the application, each organisation's private module that only assembles — together the birth package installed when a kernel is born.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Base modules, the application, and the birth package

Content shipped with the system, built from the forms above — no new form. Three groups: the **configuration layer** of the birth package (modules the mechanisms depend on), its **capability layer** (useful from the first day, not depended on), and **the application** (each organisation's private module that assembles). For each module: what it holds, who depends on it, and how it may change.

**Principles** *(D-84)*

1. **The test for the configuration layer:** a module belongs there if (a) **mechanism code knows its addresses** — it reads them directly, not through rules — or (b) **safety must hold from the first action**. Every other module belongs to the capability layer.
2. **Code's dependence on content is declared and guarded.** Every component declares the content addresses it relies on, with its component declaration (D-10, I-S2), so the list is visible and kept as small as possible. A module of the configuration layer **may only grow**: at freezing, the one judge checks a new version against that list, and a missing address or a changed shape of a property refuses it — stricter than the standard's rule that addresses never disappear or change meaning (CHANGE-6, CHANGE-7), since mechanisms must run with **every version still installed somewhere**.
3. **The configuration layer cannot be uninstalled**; organisations still extend it in their own modules (constraints, choices, read rules, settings), never change it (ADDRESS-6). Capability modules may be removed, replaced, or moved to new versions at any time — removed only while no recorded fact uses their content (CHANGE-17, D-167).
4. **The system's base modules have an owner account of their own**, apart from the standard's owner `uniti`, whose content follows the standard's governance; mixing them would blur keep and extend (D-74). *D-342:* its name is **`uniti-base`**, which may still change until the format of the data is frozen (D-317) and is fixed from then. Kept tightly, mainly by the system's owner (D-66).
5. **The birth package is an application**: a set of module versions frozen together, owned by the base modules' owner — no new notion.
6. **The lists may change** as other components are designed (I-S4): the capability layer freely; the configuration layer by adding only, so it is kept as small as possible now.
7. **A configuration module never uses a capability module** (D-89, [paper test B](../../../appendix/graph-paper-test-b.md), F3), since a capability module may be removed. The reaction sending the summary of a task lives in the capability layer with the mapping "e-mail a person"; without them the summary is shown in the application as a computed notice.

**The configuration layer** *(D-85)*

| Module | Owner | Why it passes the test |
|---|---|---|
| **System** | Base owner | Birth records the organisation, its founder, and its time zone; reading at two times uses the time zone; C10's set resolver reads installations (D-65) |
| **Permissions** | Base owner | Birth knows the administrator role; "always at least one administrator" must hold from the first action (D-54) |
| **Approvals and proposals** | Base owner | C4 reads the proof of approval and records approved proposals automatically (D-21, §2 main path 4) |
| **Documents** | Base owner | C12 must know which property refers to a file, so that files follow the read rules of the facts that refer to them (D-34); redaction of files likewise (D-55) *D-272:* the kind of action "issue" ([C13](../c13-presentation/07-documents-issued.md#the-action-issue-and-its-reader)); *D-274:* the entity "document", its text and file marked personal (D-275, D-277); *D-298:* its property "prose", marked personal ([C13](../c13-presentation/07-documents-issued.md#evidence)) |
| **Presentation** — *D-270* | Base owner | C13 reads preferences — a person's and the organisation's — and the settings of brand ([C13](../c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)) |
| **Mandatory quality rules** | Base owner | Rules that refuse freezing must never disappear (D-86) |
| **Meta vocabulary** | Base owner | The compiler emits it; the Studio reads it (D-73); its detail with the intermediate representation (D-64). Its shape (D-203, [rules](05-rules-and-examples.md#calculation-rules-and-constraints)): one concept per form of card, derived from the forms; it only grows |
| **Units** (`uniti/unit`) | Standard | The compiler reads it for the algebra of units (D-68, D-78) |
| **Parties** (`uniti/party`) | Standard | Human actors are its *Person*; C4 must tell a person from an agent or an outside system, since only a person may be responsible alone (FACT-20) |

Two modules of the standard sit in the configuration layer; safe, since the standard only adds (decision 0059).

| Item | Home |
|---|---|
| *D-225:* **the organisation's language**, a setting; **a person's own language**, a property of their entity marked personal; **the translations of the system's own texts** — the meanings of the catalogue's codes, the sentence shapes of explanations, the confirmation page — as labels per language, Indonesian and English in v1 ([§4](../../4-cross-cutting.md#the-language-of-messages)) | System |
| A concept for **the organisation itself**, apart from the *Organization* of `uniti/party` used for customers and suppliers, and the helper "this organisation" (D-79) | System |
| **Agent** and **outside system** as kinds of actor (D-26, D-81), never a *Person*, so always with an approver; **the system**, one entity per kernel recorded by the birth action, the actor of reactions' own actions (D-94) | System |
| *D-186:* **The record of releases** as a concept, so that read rules apply to it — by default open to administrators only; and **a default read rule opening the organisation's own entity to its members** ([C12](../c12-read-gate.md#closing)) | System |
| *D-190, D-192:* per installed module, **the responsible person of its reactions** and **whether its reactions and workflows are paused** — settings ([C5](../c5-reactions-and-clock.md#reactions-across-time)) | System |
| *D-229:* **how long rejection records keep their personal values** (default 1 year) and **how long the record of releases is kept** (default kept) — settings; **a default reaction proposing the rest of an erasure when a hold for a duty of law ends** ([§4](../../4-cross-cutting.md#how-long-things-are-kept)) | System |
| *D-233:* **the version of the standard whose rules over the whole kernel apply** — named by the installed version of System, so that an organisation moves to a relaxing of the standard by installing, when it chooses ([§4](../../4-cross-cutting.md#the-versions-of-the-module-text-format)) | System |
| The helper **"the responsible party"** — the approver if there is one, otherwise the actor (D-94) | Permissions |
| **Task** — its subject, workflow, origin, and life (D-26, D-83) | System |
| *D-213:* **the ceiling per outgoing mapping per day** and **a test kernel's list of addresses that may receive** — settings; the kinds of action **"release held messages"** and **"cancel held messages"** ([C11](../c11-doors-out.md#limits-and-kinds-of-kernel)) | System |
| The kinds of action **"change a setting"** (D-79) and **"restore the previous value"** (D-76) | System |
| The kinds of action **"send an offer"**, **"accept an offer"**, and **"decline an offer"** of a draft (D-168, D-169) | System |
| **Kinds of action for acts the mechanisms record themselves** — starting a task, the decision to send, the result of sending (D-22, D-26, D-83, D-89); *D-211:* the result carries its outcome, the code and text from outside, the fingerprint of what was sent, and the decision it repeats ([C11](../c11-doors-out.md#delivering-once)); *D-191:* a firing not carried out, with its reason ([C5](../c5-reactions-and-clock.md#gathering-and-waking-agents)) | System |
| **Default read rules** for the model and for outside parties (D-82) | Permissions |
| The rights **"may draft"** and **"may freeze"** the organisation's own modules (D-164), and **"may publish"** them (D-168) | Permissions |
| *D-196:* The right **"may add facts directly"** — the general door, for people only ([C6](../c6-doors-in.md#writing-in)) | Permissions |
| Proposals linked to their task, reaction, and subject; the advance approvals given by installers (D-80, D-81, D-83) | Approvals and proposals |
| *D-178:* **Kinds of action for identity's acts** — invite, allow a client, mark a client's kind, end a login, issue or revoke a key, enter or remove a secret (its name only), grant an operator's login with an end, a relocation — and **"erase a person"**; *D-228:* **"give a person their data"** ([§4](../../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)); who may perform each, and **"always at least one administrator who can log in"**, in Permissions ([C7](../c7-identity.md#closing)) | System, Permissions |
| *D-220:* **A kind of action "security summary"**, recorded by the system over a threshold — what was attacked and how many times, never the address of origin ([§4](../../4-cross-cutting.md#watching-attacks)); its default reaction telling the administrators is in the capability layer, beside the mapping "e-mail a person" (D-245, [§4](../../4-cross-cutting.md#closing-of-the-cross-cutting-section)) | System |
| *D-241:* **A kind of action "operator's notice"**, recorded by the system in each organisation a notice of the operator is for — an upgrade planned, say — not recorded while the organisation's writing is closed ([§4](../../4-cross-cutting.md#closing-of-part-e)); its default reaction telling the administrators is in the capability layer (D-245, [§4](../../4-cross-cutting.md#closing-of-the-cross-cutting-section)) | System |
| *D-178:* **"Take over"** — another person's advance approval of a module version, or their place as responsible person, with no new version | Approvals and proposals |
| *D-171:* **A proposal keeps its proposed facts as facts of their properties**, never as one block of text, so that the personal mark reaches them and redaction can erase their values | Approvals and proposals |

- **Generic kinds of action:** "change a setting" and "restore the previous value" must serve **any** property; one kind per property would multiply MCP tools. A kind of action may have a part of the type **"which property"**, limited to "properties carrying the setting marker" or "any property"; since C4 must check it in a special way, **generic kinds exist only in the configuration layer**. *(D-159)* **Two more generic kinds: "correct a value" and "retract a value"**, for any property, a reason required — so that a typing mistake can be repaired by an agent, which acts only through kinds of action (D-71); an agent uses them only where its workflow lists them. With "merge entities" (D-96), given as written, the generic kinds are five.
- **"Stale" is computed, never recorded:** whether the condition that set off a proposal still holds is a computed value; recording it would make a computed value a fact (I-A3). A proposal keeps only its links to the reaction and its subject; **"does the condition still hold" is computed when the proposal is read**, by C3, the one place where formulas run (D-100), and shown to the approver — asked by C12, on the read path (D-110); a condition not computable shows as **"cannot tell"**, never "still holds" (D-104).

Tested on five cases: the birth of a kernel (the organisation itself, the founder as *Person* and administrator, the time zone — from the first action); an agent woken by a reaction proposes a purchase (actor *Agent*, its task recorded, the proposal linked, the approver sees whether the condition still holds); Stripe records a payment (actor an outside system, with the installer's advance approval); restoring a wrongly corrected value on any property (one generic kind, reason required); erasing an employee's scanned identity card (through Documents). ✓ all.

**The capability layer** *(D-86)* — the minimum for an organisation to work, be safe, and build from the first day; the rest comes from the community (D-69).

| Module | Why from birth |
|---|---|
| **Studio** (D-66) | People and agents can build modules from the first day |
| **Calculation library** (`uniti/calc`, standard) | Almost every module that computes uses it |
| **First vocabulary: items and payments** (`uniti/item`, `uniti/payment`, standard) | A shared base, so modules of different authors fit |
| **Mapping "e-mail a person"** (D-81), with the reaction sending summaries (D-89) — *D-245:* and the default reactions telling the administrators of a security summary and of an operator's notice [§4](../../4-cross-cutting.md#closing-of-the-cross-cutting-section) | Summaries to responsible persons and notices need a way out from the start |
| **Units helper** (D-89) — converting packaging units by a fact per item, as `convert_money` does for currency (D-78) | The standard's library converts only currency (CF-18) |

- **Not included:** vocabulary of domains (clinic, school, rental) and mappings to a particular agent platform — they come from the community.
- **The Studio's rules are split.** A rule that **refuses freezing** must hold everywhere, so it lives in the configuration layer, in **mandatory quality rules** — first among them, every setting has a rule on who may change it (D-79, decision 2). *(D-160)* Also **the bounds of the rule language**: the limit of steps of `iterate` at most 10,000, and a written precision not finer than 30 decimals — fixed values of the mandatory quality rules, versioned with them; starting values, confirmed in the load test of implementation. A frozen rule is never cut (D-102), so without a bound one module could stop the write gate. **Advice** stays in the Studio, with the workflow "build or fix a module" (its "may do" C10's draft operations, D-83, D-89) and the measures of a graph's health, read against one installed set, never refusing ([C10 Quality](../c10-module-lifecycle.md#quality), D-166). Both run inside the one judge (D-52).
- **The Studio's first warnings:** comparisons with an optional value not guarded (D-78); a constraint on state reading a setting, and a rule reading a setting at the asked time (D-79); a reaction recording what could be computed (D-80); an outgoing message reading personal data (D-81); a concept no rule opens to anyone (D-82); a direct action with no limit (D-83); the map of coverage — rules with no example (D-77); a step of `iterate` that does not round (D-161, D-169); *D-221:* **a kind of action that finds by a property marked personal** — it tells whoever may perform it whether the entity exists ([§4](../../4-cross-cutting.md#not-there-and-closed)). The list grows or shrinks as components are designed.
- **Whose rules judge a freeze:** those installed at the module's home — Community OS for community modules, the organisation for private ones (D-62). For C10.

Tested on five cases: an organisation removes the Studio and its developer edits module documents directly (the setting rule still holds; only advice is gone); Community OS updates the Studio's warnings weekly (a new version, no machine change); a module uses the library v1 while the organisation has v2 (one version per module per kernel, planned by C10); a new clinic needs *Patient* (a community module, not the birth package); an organisation on its own servers with no e-mail (summaries stay as computed notices; the mapping can be removed). ✓ all.

**The application** *(D-87)*

1. **The application holds only what changes no computed result:** its modules and their versions; examples, run as acceptance tests before installing (D-77); and read rules, closing included (D-82). Calculation rules, constraints, reactions, mappings, and workflows go into a **private module**. This states precisely "it only assembles and adds no meaning" (D-39).
2. **The birth package is the first application**, installed at birth. When the organisation freezes its own application, **it replaces the birth package** as the installed application (D-46). **Every application installed must hold every module of the configuration layer.** The rule that no module may use an application (D-39, D-77) holds.
3. **An organisation aligning two vendors' concepts:** **no new extension in v1.** The way now is a **private glue module** with contributions, constraints, and computed properties reading both concepts — shared availability through contributions to one open property, no double renting across both, revenue joined; the way for the long term is the community, a vendor adopting a shared concept. *Not chosen:* an organisation stating a new parent for a vendor's concept in its kernel — it breaks the rule that only the owner of a child concept states its parent (`form/05` §2.3), and it changes the behaviour of both vendors' rules unproved by their examples. *Accepted limit:* a rule written for one vendor's concept (a late fee on *Rental*) does not apply to the other's; it is written again in the glue module if needed. The question stays a candidate for the standard (CF-27).

Tested on five cases: Nusantara's first application (the birth package's configuration modules, community sales and inventory, its credit rule in a private module); closing directors' salaries (a read rule in the application); an acceptance example "an order of 120 million needs the credit manager" before a new sales version; a shop with QuickRent and Happy Camp's rental module (a glue module); application v8 tried in a test kernel first (D-40). ✓ all.

**The birth package as a whole** *(D-88)*

1. **Content:** the configuration layer — System, Permissions, Approvals and proposals, Documents, mandatory quality rules, meta vocabulary, units, parties (D-85), *D-298:* Presentation (D-270) — and the capability layer — Studio, calculation library, items and payments, the mapping "e-mail a person" (D-86); *D-298:* the Studio's own view module (D-269).
2. **The birth action of a main kernel** installs the birth package as the first application, planned by C10 as every installation (D-163); records the organisation itself and its time zone; records the founder as a *Person* and administrator, whose login C7 maps to that entity — *D-298:* the default content of Permissions gives the administrator "may freeze" and "who may install"; and records the defaults of the settings of the modules installed (D-79). Quality rules and default read rules come as module content; nothing is recorded for them. The two exceptions of the birth action stay (D-41).
3. **Versions:** new organisations are born with the latest version; an existing organisation never changes because of a new version (I-A11) and moves when it chooses. *D-234:* a rule ([§4](../../4-cross-cutting.md#the-versions-of-the-system)): a release of the mechanisms runs with every version of the configuration modules still installed; a feature needing a newer version stays off in a kernel until it installs that version.
4. **Per kind of kernel** (D-40):

| Kind | Birth |
|---|---|
| **Main** | The full birth above |
| **Test** | Installs one application chosen by its creator — by default **the main kernel's current application**, so that the test kernel mirrors the main one; its creator is administrator |
| **Scenario** | **No birth action of its own:** a layer on the main kernel, inheriting its facts and installations |
| **Example** | **A bare birth:** it installs **exactly the module's own set** (`form/08` §2.6) — the birth package only as far as the module uses it — and takes its time zone from the example (`form/08` §2.2); it records nothing else — no organisation, founder, or system entity (D-99) |

5. **An example kernel accepts the actor, the approver, and the recorded time as an example states them** (D-40). Otherwise the standard's examples would fail: in its example "a large purchase approved by a manager" the approver is only named, while the system requires the approver to record the approval (D-21), and the actor comes from the login (I-S3). Safe, since an example kernel holds no testimony and sends nothing (D-40, D-57); main and test kernels never do it.

Tested on five cases: Nusantara is born (the organisation, its time zone, the founder as administrator, the defaults of settings — from the first action); a test kernel to try application v5 (born with the main kernel's application, then installs v5); a scenario "prices up 10%" (no birth; a layer on the main kernel, a draft allowed); the standard's example "a large purchase approved by a manager" (passes only with decision 5; the result equals the standard's); a release adds a property to *Task* while an organisation still has package v1 (the mechanisms run; the new feature stays off until it moves). ✓ all.

Three goal questions, for parts 1–5: **held?** the four kinds of kernel are born fittingly and conformance holds; what the mechanisms need has a home, every item the forms left is placed, organisations work and build from the first day, and they assemble, test, close access, and join vendors; **easy?** a new organisation is ready at once, a test kernel mirrors the main one, examples are written as in the standard; one test decides where a module belongs; one generic tool changes any setting; the line between application and private module is "does it change a result"; **impact?** content cannot break the machine, content grows without touching code, the code's dependence on content is visible and checked, mandatory quality cannot vanish with one module removed.
