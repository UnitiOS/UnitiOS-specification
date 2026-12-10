# C2 — Model store (the graph): Vocabulary

*In short:* the vocabulary of the graph — choice lists and units, concepts and properties, kinds of action, relations and bridges — follows the standard fully where it defines the result, and adds the kind of action as the system's own form.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Inventory of the graph

*(D-67)* The map of the parts of the graph.

**Parts inside the content of a module**

| Group | Part | In short | From | Where |
|---|---|---|---|---|
| Module | **Module header** | Module address; modules used with exact versions (CHANGE-14); versions of the forms used (D-61) | Standard, plus the form versions | [module](05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| | Examples as proof | Three kinds in the standard: compute, accept, reject (`form/08`); *D-370, D-372:* twelve with the system's own — `call`, `react`, `message_in`, `message_out`, `answer`, `sees`, `agent`, `shows`, `navigates` ([the format](12-module-text-format.md#examples)) | Standard, plus the system's kinds | [module](05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| Vocabulary | Concept card | Label, definition, includes, excludes, one parent (`form/04`) | Standard | [concepts and properties](#concepts-and-properties) |
| | Property card | Value type, number of values, quantity and direction for numbers, personal data mark; the system's mark "opened only when named" ([format](12-module-text-format.md#the-read-rule), D-181) | Standard | [concepts and properties](#concepts-and-properties) |
| | "Applies to", and required | | Standard | [concepts and properties](#concepts-and-properties) |
| | Choice lists and choices | Open, closed, or code; a choice may be added to another owner's open list | Standard | [values](#values) |
| | Bridges | Same as, broader, narrower, similar (`form/05`) | Standard | [relations and bridges](#relations-and-bridges) |
| Rules | Computed property | Open or closed, with parameters (`form/06`) | Standard | [rules](05-rules-and-examples.md#calculation-rules-and-constraints) |
| | Contribution | To an open computed property of another module | Standard | [rules](05-rules-and-examples.md#calculation-rules-and-constraints) |
| | Helper | Including the calculation library | Standard | [rules](05-rules-and-examples.md#calculation-rules-and-constraints) |
| | Constraint | Yes/no rule with a rejection message | Standard | [rules](05-rules-and-examples.md#calculation-rules-and-constraints) |
| New forms of the system | **Reaction** (D-80), **mapping** (D-81), **read rule** (D-82), **agent workflow** (D-83) | Each with its runner in v1 | System | [reactions](07-reactions.md#reactions), [mappings](08-mappings.md#mappings), [read rules](09-read-rules.md#read-rules), [agent workflows](10-agent-workflows.md#agent-workflows) |
| | **Kinds of action** — a form (D-71) | Agents' fences, MCP tools | System | [kinds of action](#kinds-of-action) |
| No new form | **A marker for settings** — a part of the property card (D-79) | A mark and a default value | System | [settings](06-settings.md#the-marker-for-settings) |
| | Rules about the content of modules — the meta view (D-73) | | System | [rules](05-rules-and-examples.md#calculation-rules-and-constraints), point 6 |

**Not new parts** — they use the forms above ([base modules](11-base-modules.md#base-modules-the-application-and-the-birth-package)): message templates (computed properties); the calculation library (a module of helpers); units, currencies, languages (modules of code lists); the base modules; the Studio, the application, the birth package, the default vocabulary.

**Outside the content of a module** — never put into a module: the freeze record and the owner's statements, deprecated, withdrawn, and **"replaced by"** (the store, D-62); installation facts and the values of settings (the kernel; a setting's default is a part of its card, recorded as a fact at installation, D-79); secrets (the vault); drafts (C10's workspace). The standard lists "replaced by" among its relations (`form/05` §2.2), but also requires the deprecation marker to be an owner's statement, not an edit of the version (CHANGE-8), so in v1 it lives in the store with the marker. For **examples**, by contrast, the status "replaced" and its replacement are part of the module text of the new version (`form/08` §2.7; D-78).

**Every root question has a part that answers it** — the minimum a model of an organisation must be able to state:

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

### Values

*(D-68)* Of the whole form of values (`form/03`), only two things are **content of the graph**: **choice lists** and **the list of units**. The seven value types are form, held by the compiler; quantity and direction are parts of the property card (C1); time and references are decided in the kernel (D-43 – D-45).

1. **Values follow the standard fully** — a zone where the standard defines the result (I-A1, D-59).
2. **Four boxes for choice lists.** (a) **Text:** a list card — address, kind (open, closed, code), label, definition, choices; an added choice to another owner's open list, addressed in the adding module; the lists of units and currencies imported from the standard's content through the translator (D-61). (b) **Check at freezing:** a complete card (VALUE-19); a kind stated (VALUE-12); no choice added to another owner's closed list (VALUE-13); code-list names exactly the outside codes (ADDRESS-2); against the previous version: closed may become open, open may not become closed, a code list may not be opened (VALUE-15). (c) **Structure:** **the effective choice list is computed at linking, per set** — the list's own choices plus the choices added by installed modules, since an added choice applies only where its module is installed (`form/03` §2.6); the unit list becomes a map from unit to quantity, **with compound units and the algebra of quantities** — IDR/day, IDR/USD, money/money, a duration divided by `1 day` (D-78). (d) **Doors:** C4 — is the choice in the effective list (VALUE-14), does the unit fit the quantity (VALUE-5), is a value with no direction not negative (VALUE-18); C6 — choices and units for the schema; C3 — the unit of a number; agents and people — cards with labels.
3. **Units and quantities are a content module** (`uniti/unit`), imported from the standard's content — in the **configuration layer**, since the compiler reads it (D-85).
4. **Three common needs**, all writable: **packaging units** ("2 cartons", 24 bottles per carton, differing per item) and **ordered choices** (low, medium, high), by the extensions of point 5; **text length limits**, with text operations (D-73) — the mapping form does not handle them (D-81).
5. **Candidate findings:** packaging units (CF-18), ordered choices (CF-19), a text length operation (CF-20). Packaging units and ordered choices are **extended** (D-78, from [paper test A](../../../appendix/graph-paper-test-a.md)):
   - **Packaging units, by analogy with currency.** Currencies already work so: units differ, adding them is a mismatch, converting needs a **fact** (the exchange rate). A quantity **"count"** has units from an **open list** (carton, box, bottle — annotations, like UCUM's `{carton}`), so adding cartons to bottles is a unit mismatch the compiler catches; conversion reads **a fact per item** ("24 bottles per carton") through a library helper like `convert_money`. The unit check is restored; the standard's closed code lists are untouched.
   - **Ordered choices.** A card part **"ordered"** on **closed** lists only, the order as listed, allowing `<`, `≤`, `>`, `≥` between choices of the same list. Open lists stay unordered: a choice added by another owner has no place in the list owner's order. Status transitions need no order — they are kinds of action plus a constraint (D-71).

Three goal questions: **held?** yes — the three gaps each have a way; **easy?** agents and people choose from labelled effective lists, and units are checked automatically; **impact?** direction and units prevent the most invisible mistake, a reversed sign, which is the basis for trusting numbers the system computes.

### Concepts and properties

*(D-70)* The root questions *what kinds of things exist* and *what can be said about them* are answered by a small, complete set of primitives: concept cards; **standalone** property cards; "applies to" (and required), which assembles properties onto concepts, **other owners' included**; type and role; the check per action (`form/04`). A strong foundation, tested in thirteen domains, and a zone where the standard defines the result: **followed fully** (I-A1).

**Four boxes.** (a) **Text:** concept cards, property cards, and "applies to" statements with required or not, written in any module. (b) **Check at freezing:** complete cards (CONCEPT-1, CONCEPT-3 – CONCEPT-5, CONCEPT-17, CONCEPT-20); one parent with no loop (CONCEPT-9, CONCEPT-10); required only by the concept's owner (CONCEPT-8); two domains for the vocabulary (CONCEPT-2); against the previous version, a change of meaning needs a new address (CONCEPT-21) and "made required" is reported apart (CONCEPT-22). (c) **Structure, per set:** the concept tree with all ancestors; **the effective properties per concept** — its own, inherited, and added by installed modules; **the effective required list**; for every reference, the concept referred to with all its descendants (VALUE-16); the personal data mark; labels by language; the number of values per property. (d) **Doors:** C4 — which properties apply, which are required, is *A* a descendant of *B* (CONCEPT-6, CONCEPT-18, CONCEPT-19); C10 — the register of the number of values for the kernel (D-46); C6 — a schema per concept; redaction and C12 — the personal data mark; **agents — the concept cards, their main material for understanding the organisation**.

1. **The personal data mark belongs to a property, not to whose value it is**: the tax number of a sole trader is personal, that of a company is not; the standard's own example marks "name" as personal, though company names are not. **Guideline:** mark "yes" when **any** possible owner of the value can be a person — more protective; the cost is small (kept out of technical logs, redactable with reason and approval, D-42, D-55). Candidate finding: a mark that depends on the owner's type (CF-21). **The system extends here when a real need appears** (D-75, under D-74); not urgent. *(D-160)* **A computed property states the mark too**, and the compiler refuses "not personal" where its formula passes a personal value on unchanged — read directly, through a branch, or joined into a text; a value worked out of many, a sum or a count, is not personal. Otherwise a read rule opening a concept would open the name of a patient under another name. A candidate finding (CF-43).
2. **A requirement tied to a role** ("a customer must have a tax number") is a **constraint**, since a customer is a role (CONCEPT-13). For ease, the compiler knows which properties each constraint reads, so C6 can give agents and applications a hint — "the tax number is needed when this party is used as a customer" — with no new form.
3. **A more specific entity found later** (recorded as Organization, always a hospital): a correction of its type to the child concept; the child inherits every property and references asking for the parent still hold, so the safe rule for type corrections (D-44) passes. A guideline, no new mechanism. Becoming more specific over time is a role or a status, not a type.

### Kinds of action

*(D-71)* **A new form: the kind of action**, a minimal declaration. Judged by the three goal questions: **held?** yes without it — acts are event concepts, status changes are facts with constraints; **easy?** weak without it — MCP could offer only a general "add facts" or "create X" per concept, with no natural tool for "approve an order" or "cancel an order", for agents or buttons (Palantir makes each action type one MCP tool); **impact?** weak without it — an agent's fence is far clearer as "may *receive goods*, may not *approve orders*" than as a list of properties, and testimony keeps only a free-text action name, so patterns of work cannot be analysed, though they feed the learning loop ([C6](../c6-doors-in.md#the-learning-loop)). The need lies in ease and impact, two of the three goals, so it belongs to the foundation. Not in the standard (searched 30 Oct 2026: the action name is free text, FACT-22).

| Part of the declaration | Example "approve an order" |
|---|---|
| Address, label, definition | `nusantara/sales/approve_order`, "Approve an order" |
| Entities created or touched | One sales order |
| Parts given by the caller | The order; a note (may be empty) |
| Fixed facts stated | Status = approved |

**Generic kinds of action** (D-85): a part of the type "which property", limited to settings or to any property — only in the configuration layer. Five (D-96, D-159, D-171) — "change a setting", "restore the previous value", "correct a value", "retract a value", and "merge entities" — listed in [base modules](11-base-modules.md#base-modules-the-application-and-the-birth-package); the form of a kind of action as written: [the module text format](12-module-text-format.md#the-kind-of-action) (D-161).

**Repeating parts** (D-81): a part given by the caller may be a **repeating group** with parts of its own — the lines of an order — for incoming mappings and MCP tools alike. *D-370:* written as the mark `repeats` on a part of a kind of action ([the format](12-module-text-format.md#the-kind-of-action)).

Constraints that read the action may read its kind (D-89), so a status can be allowed to change only through a given kind of action.

**Three fences:** (1) **it judges nothing** — constraints remain the judge; C4 only checks that an action fits its declaration; (2) **no steps and no order** — it states only *what* is recorded together; flows stay computed status plus constraints; (3) an action **carries the address of its kind**, an opaque label to the kernel, as a request key is.

**Four boxes.** (a) **Text:** the declaration above. (b) **Check at freezing:** its concepts and properties exist in the module set and apply; its fixed facts fit their properties; the caller's parts are properties that apply. (c) **Structure:** an index per kind of action — concepts, parts, fixed facts — and the constraints that read what it touches. (d) **Doors:** C4 (does the action fit its kind); **C6 — one API endpoint per kind, and one MCP tool per kind** while a reader's list is under a threshold, above it "find tools" and "call a kind of action" (D-200, [C6](../c6-doors-in.md#mcp-tools)); C5 — reactions "when *goods are received*"; C12 and workflows — **agents' fences by kind**; the action name in testimony, structured.

**Agents act only through kinds of action** at the outside doors; the general door "add facts" stays for imports, migration, and authorised people (D-26). Candidate finding: CF-22.

### Relations and bridges

*(D-72)* Two kinds of connection: **between entities** — facts with references in the kernel (decided); **between content** — structural relations are card parts (C1, C2), "replaced by" lives in the store (D-67), and **bridges** (same as, broader, narrower, similar) are content of the graph (`form/05`).

1. **Kept as the standard defines them** (D-74). Connections between entities need no new part of the graph: one to many (references, read backward through door 10, D-56); many to many and relations with their own data (references with many values, or a linking entity); trees and hierarchies (references to the same concept plus bounded recursion, level 3); roles that come and go.
2. **Four boxes for bridges.** (a) **Text:** on the card — kind, the target's address or IRI, a note on the difference. (b) **Check:** a permanent address or IRI (RELATION-8); the same kind of content when the target is in the store, a warning otherwise (RELATION-12); a warning for similar, broader, or narrower with no note (RELATION-10), and for vocabulary content with no bridge to an outside standard (RELATION-11). (c) **Structure, per set:** the graph of bridges **from installed modules only** (RELATION-5), indexed both ways for searching while its meaning stays one way, each bridge with its author. (d) **Doors:** agents (finding equal or related content; importing); people (cards); C6 (an emitter for web vocabulary). **C4 and C3 never use bridges**, since a bridge never affects a result (RELATION-9).
3. **Importing outside ontologies always leaves a bridge to the source** (for example "same as schema.org/Person"), so the origin is traceable and its author recorded; the import tool belongs to the doors for agents (C6) and to C10.
4. **An opportunity for C6:** through bridges to schema.org, the doors can emit data in **common web vocabulary (JSON-LD)**, readable by search engines, other agents, and other systems — one more emitter (D-64).
5. **Duplicate entities** (one customer recorded twice) have no form: bridges join content, not entities (CF-15). Merging belongs to the facts — correcting references, helped by door 10 — and is done by a generic kind "merge entities" with only the standard's kinds of fact (D-96, [C4](../c4-write-gate.md)).
6. **Guideline:** "same as" between two number properties only when their unit conventions are the same; otherwise "similar" and a rule that converts (answers for the system `form/05` §8, question 2).

Three goal questions: **held?** every shape of connection between entities has a way; **easy?** imports keep their origin, and agents find equal content across authors and propose joining it; **impact?** no silent merging — a joint report is an explicit rule — and data readable by the wider web.
