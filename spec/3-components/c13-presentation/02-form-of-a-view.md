# C13 — Presentation: the form of a view

*In short:* a view says its page pattern, its subject, what goes in which region, and where it leads — never a calculation, a filter by a formula, style, or who may see; this part fixes the nine page patterns, pointing by address with a condition for showing as a view's one formula, extending by named parts and closed operations, and the written form `view`, proved by examples `shows`.

## Specification

### The inventory

*(D-253)* Root question: **what must a view say so that a person can do their work — and what must it not say?**

| A view **says** | A view **does not say** (whose it is) |
|---|---|
| Its **page pattern** | **A calculation** — a new number is a computed property in a logic module |
| **What it is about** — one entity, one reading, one kind of action, or nothing (a dashboard at home) | **A filter by a formula** — "the claims still open" is **a named reading** in a logic module (D-198); the view points to it and gives its parameters |
| **What goes in which region** — properties, computed values, readings, kinds of action, work lists, fixed text | **Style** — locked by the shell (D-249) |
| **Order and groups** inside a region | **Who may see** — the read gate |
| **A condition for showing** — **the one formula a view may hold**, judged as a free question (D-249) | **The checks of an entry** — the write gate, through "check only" |
| **Where it leads** — links to other views, with parameters | **The state of a flow** — a flow of steps reads facts, never keeps a state of its own |
| **Its own text** — headings and help, in several languages | **Data of its own** — preferences are facts in the kernel |
| **The addresses of its parts**, so that it can be extended | **A place in the structure of another view** — the lesson of Odoo |

- **The one formula in a view is a condition for showing**, yes or no. Filtering and calculating always live in a logic module, as a reading or a computed property. So **"no logic in a view" is checked by the compiler**, not only meant. *Cost, stated openly:* an author sometimes adds a small reading to a logic module for one list; in return every rule stays in one place, proved by examples, and used again by agents and the API.
- **Interaction while in use is not part of a view:** sorting by a column, moving between pages of a list, a search box, an empty state are behaviour of the shell (part J). What a person wants kept becomes a preference — hiding, ordering, pinning (D-249).

**The parts of the form:**

| # | Part | Where |
|---|---|---|
| 1 | **The head:** address, label by language, pattern, subject, parameters | [page patterns](#page-patterns-and-their-regions); [pointing](#pointing-and-conditions) |
| 2 | **Regions**, per pattern | [page patterns](#page-patterns-and-their-regions) |
| 3 | **Items** in a region: a property, a computed value, a reading, a kind of action, a work list, a link, fixed text, a group or a tab | [pointing](#pointing-and-conditions) |
| 4 | **Arrangement:** order, groups, the size of tiles on a dashboard | [page patterns](#page-patterns-and-their-regions) |
| 5 | **Conditions for showing**, on an item or a region | [pointing](#pointing-and-conditions) |
| 6 | **Links** between views, with parameters | [pointing](#pointing-and-conditions) |
| 7 | **The addresses of parts**, and the operations of extending | [addresses of parts](#addresses-of-parts-and-extending) |
| 8 | **Examples** — the layer of meaning and the visual layer | [the written form](#the-written-form-and-its-proof) |
| 9 | **The pattern "a document":** sections, fixed formatted text, slots, fields of prose | [page patterns](#page-patterns-and-their-regions); [text](03-text.md) |

**Checked against the cases:** every case can be said with these parts, with the answers below on moving a card, nested pages, a view's default time, and "me" — the receptionist (a form, its first values); the claims handler (a work list and its detail, "mine"); a report "as we knew it on …" (a parameter of time); a dashboard over three modules (tiles, charts); onboarding (a flow of steps, its state read from facts); the policy, the monthly report, the letter (the pattern "a document").

### Page patterns and their regions

*(D-254)* Root question: **how much of a page does a view decide, and how much does the shell lock — so that views can be assembled, extended, and combined like logic modules, and still look as one?**

**The principle: the form fixed, the content open and growing, the style locked** — the principle of logic modules, applied to views:

| | **Logic modules** (as they are) | **View modules** |
|---|---|---|
| **The form — fixed** | Cards of concepts and properties, calculation rules, examples — set by the standard | **The form of a view:** patterns, sections, items, conditions, the addresses of parts, examples |
| **The operations — closed, growing centrally** | The operations of formulas, growing with versions of the standard | **The components of the vocabulary** — list, card, form, chart, map of relations …, growing with versions of the shell |
| **The content — open to anyone** | Concepts, properties, rules: made by anyone, others' extended or copied | **View modules:** made by anyone; others' extended by address, copied, combined |
| **Shared vocabulary** | Shared modules — items, parties, payments | **The community's views**, used again by many organisations |
| **Style** | — | **Locked**, but for the narrow parameter of an organisation's brand (D-249) |

- **Components are code, views are content.** "No code" means an organisation ships no code of its own, and **the catalogue of components is the boundary of security and quality**: a view arranges anything and injects nothing. So **the vocabulary grows centrally, open to proposals** — the community proposes components through Community OS; Uniti takes them into the next version of the shell — as the operations of formulas grow through versions of the standard.
- **One rule for every module.** The views of the birth package and of the base modules — the Studio among them — and of Community OS are **ordinary view modules in the same form**, made by their owners. **What is particular in them comes from components designed centrally** — a map of relations, a graph of modules, an editor of drafts, a comparison of versions — which every organisation may then use: a map of relations serves Community OS's graph of modules as it serves an organisation mapping its supply chain. *Not chosen:* screens of their own written as code in the shell — two ways of making views, built-in screens no organisation could extend, and the Studio, decided as content (D-66), turned into code. **The only exceptions stay those decided:** identity's pages (D-173) and the operator's console.

**The frame, locked by the shell on every page:** the title, the control of time ("as we knew it on …"), the locked signals, notices, navigation — *D-354:* the navigation comes with every page ([its doors](01-concept.md#its-doors), door 1). A view fills only **the regions inside the frame**.

**Nine page patterns** — a closed list:

| Pattern | Subject | Regions the view fills | Locked by the shell |
|---|---|---|---|
| **List** | A reading or a concept | **Columns** — chosen and ordered from the reading's; **an action per row**; **an action on several rows at once**; the reading's parameters shown as filters; may open the detail beside | Pages, sorting, search, the empty state |
| **Detail** | One entity | **The head** — main properties, status; **sections** — groups of properties and computed values, stacked or as tabs; **related** — small lists of what refers to it; **actions** | The history of facts in two times; "explain" on every number |
| **Form** | One kind of action, and the entity it acts on | **The order and groups of fields**, help text, first values ([pointing](#pointing-and-conditions)), **side information**, read only | "Check only" while typing; marks of required and messages of refusal from the write gate; sending, then the result — recorded, or refused naming the part (D-279); *D-291:* a confirmation of will only for an approval (D-21). **A view cannot add a field** the kind of action has not |
| **Board** | A reading or a concept + **one choice property** as columns | **What a card shows**; **the kind of action when a card is moved** | The columns and their order, from the choice list in the model |
| **Calendar** | A reading or a concept + a date or a range | What an event shows; the kind of action when it is moved; the kind of action when an empty slot is chosen, its date given as a first value | Day, week, month |
| **Timeline** | A reading or a concept + a range, and perhaps a lane — a resource | What a bar shows; the lane | **Read only in v1** — moving bars, a Gantt chart, is later ([§1](../../1-scope.md#the-shell)) |
| **Composed page** — *in place of the dashboard* | **None**, one entity, or parameters — a period | **A grid of sections**; **each section one component of the vocabulary** bound to its subject — a list from a reading, the card of an entity, **the form of a kind of action**, a chart, a map of relations, text, a work list, a number, a link; their order free; **their sizes from a closed list** | The grid and its spacing |
| **Flow of steps** | One entity going through it | **Steps:** a title; **"done when" points to a yes/no computed property in a logic module** — never a formula in the view (D-253); a step holds a form, a link — to identity's page, for example —, or a view | The step in progress is the first not done — a fixed rule of the pattern, not the author's logic |
| **Document** | One entity, or parameters | **Sections in order:** a heading, fixed formatted text (part C), slots — a property, a computed value, a reading as a table —, **named fields of prose**, filled at issue; clauses cited | The head and foot of a page — the logo, the organisation's name; the layout for print |

- **The patterns ready to use** serve common work and the generated base (part D); **the composed page** serves flows of one's own — a page for triage in a clinic: the patient's card, a form for vital signs, and the last visits side by side. **A workflow is assembled** from composed pages, flows of steps, boards, links between views, and work lists per role; **its state always lives in facts** — a status, a step done — so the view holds no logic. People are free in **order and arrangement**; not in writing components or changing style. *Risk, stated openly:* more freedom, more room for a poor page — held by the locked style, the closed sizes, the locked signals, and the Studio's advice of health.

**Settled for page patterns:**

| Matter | Answer |
|---|---|
| **Moving a card, dropping on a calendar** | **The view names one kind of action** whose part takes the new value — "change the status", "move the appointment". **None named: read only.** The action goes through the write gate as any; refused, the card returns with its reason; one that needs approval shows the signal "proposed" |
| **Nested pages** | **A whole page is never embedded in another** — a dependence on another page's structure, the failure of Odoo, and a loop. **A section published by a view module may be used again by its address** — a patient's card from the clinic's module, used in an organisation's page for triage — as a helper is used by other modules; **the compiler refuses a loop**. Related lists are ordinary items pointing to a reading or to "what refers to it", with a link to the full view. Details in B4 |
| **A home with no subject** | **A composed page with no subject**; the home per role is set by the application (D-249) — *D-375:* **the page opened first is the first entry of the reader's navigation** ([the format](../c2-model-store/12-module-text-format.md#the-navigation), rule 2; D-372); with the navigation by default, a heuristic ([D](04-generated-base.md#the-generated-base), point 6) |
| **A chart** | A chart section = **a reading + which of its columns are the category, the value, and the series** — content of the view; **its kind** from the closed list of the vocabulary (part J) |

### Pointing and conditions

*(D-255)* Root question: **how does a view point to its content and give it parameters without writing a formula — with the condition for showing the one exception?**

**Items and how each points** — a pointer is an address, never a formula:

| Item | Points to | Note |
|---|---|---|
| **Property** | A property of the subject by its address, **or a path of references** — claim → policy → holder → name | **A path follows only references with one value** — pointing, not logic. Every step must be readable by the reader. A reference with many values goes through a reading |
| **Computed value** | Its address + its parameters | |
| **Reading, work list** | Its address + its parameters | |
| **Kind of action** | Its address + the entity it acts on + first values | Shown as a button, or a form in place |
| **Link** | Another view's address + its parameters | |
| **Field of prose** — *D-272* | A name; filled by the action "issue" | In a document only |
| **Chart** — *D-282* | A reading + its category, value, and series columns | Bars, lines, or one number |
| **Citation** — *D-262* | A computed value's address + its parameters | **The clauses of the rules on the path of the trace that decided it** — see [a rule and its clause](03-text.md#a-rule-and-its-clause) |
| **Fixed text** | The view's own text, by language | Formatted (D-259) |
| **Group, tab** | A labelled container | |
| **Published section** | The address of a section of another view module | Details in [addresses of parts](#addresses-of-parts-and-extending) |

**Where a parameter or a first value may come from** — a closed list, no formula:

| Source | Example |
|---|---|
| A parameter of the page | The period chosen |
| The subject of the page, or a path of references from it | "The claims of this policy" |
| The row shown — in a list or on a board | The action "approve" for this row |
| **The reader** — `{"op": "reader"}`, as in a read rule and a named reading ([C6](../c6-doors-in.md)) | A work list "mine" |
| **A relative time from a closed list** | "The end of last month" |
| A fixed value | The status "new" |

- **A relative time:** rules never read the clock, so **the door** gives "now" and resolves one name from a closed list — today; the start or end of this week, month, quarter, or year; and the one before — **in the organisation's time zone** — *D-291:* a start the first instant of its period, an end its last; the names in [the format](../c2-model-store/12-module-text-format.md#the-view). The result is shown on the page as its *T* ("as of …"), so the page stays determined. **No formula of dates in a view**; a time more complex is a computed value in a logic module.
- **First values of a form** come only from the sources above. They are **a proposal**: a person may change them, and the write gate checks as always. A view cannot add a field the kind of action has not (D-254).

**The condition for showing** — the one formula a view may hold (D-253):

- Written in the standard's formulas, with the reader added; it gives **yes or no**; set on an item or a region.
- **It may read:** the subject, the parameters, the row shown, the reader, and other facts readable by the reader. It is judged as **a free question for the reader** (D-249; D-101).
- **Three results, never a silent gap:**

| Result | What the page shows |
|---|---|
| Yes | The part is shown |
| No | The part is not shown — normal |
| **Refused** — it read something closed — **or cannot be computed** | **A mark with a locked signal** — "closed to you", "cannot be computed": the reader knows a part is there, never the value that closed it |

- **Hiding a button is not security:** the write gate still checks, and the signal "would be refused now" still holds.

**Labels and language:**

- A view's own text — its title, help, contextual labels — is written **by language**, in the same shape as the labels of a card.
- **A label may be changed for its context** — a clinic shows "Customer" as "Patient". **The concept's own label and definition can always be opened** through a locked signal, so that meaning is never hidden. A "patient" that is a concept of its own goes through a logic module.

**Settled for pointing:**

| Matter | Answer |
|---|---|
| **A label changed in a view** | Allowed for its context; the card's label and definition always open |
| **A view's default time** | A relative time from a closed list, resolved by the door in the organisation's time zone — *D-354:* door 1 of [its doors](01-concept.md#its-doors), as part of composing —, shown as the page's *T* |
| **The first values of a form** | From the closed list of sources; a proposal the person may change |
| **"Me"** | The reader, `{"op": "reader"}`, as read rules and named readings already have it |
| **The language of a view's own text** | By language, as a card's labels; formatted text: [formatted text](03-text.md#formatted-text) (D-259) |

**Checked against the cases:**

| Case | What it uses |
|---|---|
| The receptionist | First values "today" and the subject; side information through a path of references |
| The claims handler | A work list with the reader as parameter; the holder's name through a path; an action per row |
| A report "as of the end of last month" | A relative time |
| A dashboard over three modules | Readings and computed values with the period as parameter |
| A VIP section with a condition on salary, opened by someone with no right to salaries | The condition refused → the mark "closed to you"; the salary does not leak |
| Onboarding | "Done when" points to a computed value; steps carry the reader |
| The policy, the monthly report | Slots of properties and readings, through paths of references |
| The letter rejecting a claim | Citing a clause — parts C and G |

*Risk, stated openly:* a path of references makes a view depend on **the shape of the model** along it. A reference never changes at its address (CHANGE-7), so a path breaks only when a module along it leaves the set (D-291; [E](05-composition-and-life-cycle.md#composition-and-life-cycle)). Kept, since without paths almost every list needs a reading of its own; **held in [part E](05-composition-and-life-cycle.md#composition-and-life-cycle)** — a view judged at installation, its effects shown before installing.

### Addresses of parts and extending

*(D-256)* Root question: **how can another owner change a view — without its owner's leave, without breaking when the view changes, and without breaking the view?**

**The lesson of Odoo** *(general knowledge, not from the sources)*: an extension points to **a place in the structure** of another view — "after the third element of this group"; when the base view is updated, the extension breaks or lands in the wrong place, silently. The answer here: **names, not places**; **closed operations**; **checked at installation**.

**The addresses of parts:**

- The parts that can be pointed to — **sections, groups, tabs, steps, items** — **are named by their author**. An item with no name of its own is named by what it points to, its property for example.
- A part's address is **the view's address + the part's name**; its spelling in [the written form](#the-written-form-and-its-proof).
- **A name frozen in a version is never used again for another meaning**, as an address is not (ADDRESS-8).

**The operations of extending — a closed list:**

| Operation | Example |
|---|---|
| **Add** — into a named container, before or after a named part, or at its end | A loyalty module adds a section "points" to a customer's detail |
| **Hide** | An organisation hides the field "fax" |
| **Move** | "Address" moved to another tab |
| **Relabel** (D-255) | "Customer" shown as "Patient" |
| **Add a condition** — joined by "and" to the owner's | Shown only for one branch |

**Not allowed:** changing the pattern, the subject, or the frame; removing the owner's condition. A change beyond these operations is made by **copying**.

**Published parts — a promise:**

- An owner may **publish** a section or a container: **a promise that it stays, with the same meaning, in the next versions** — as the public interface of a library.
- **A published section may be used again** in other views (D-254).
- **A published container is "an open region"** — a safe place to add into. **One mechanism, not two:** a view declares a region open, and other view modules contribute sections into it when installed — as contributions to an open computed property — by the operation "add" into a published container.
- A part **not published** may still be extended, but **may break in a new version**; the break is shown at installation (part E).

**Who extends, and in what order:**

- **Any view module may extend any view installed** (D-249).
- The order of layers stays: generated → the community's → the organisation's → preferences.
- **Inside one layer:**
  - several additions are **ordered by the address of their module**, so that the result is determined;
  - **two relabellings or two moves of the same part conflict**: refused at installation, and the application chooses one, as the mark "at most one contribution" (D-166).

**The compiler's checks:**

| Check | Why |
|---|---|
| **A required field with no first value cannot be hidden** | The form could never be sent |
| **A step of a flow cannot be hidden** | The flow stops at its first step not done, so a person would be stuck at a step they cannot see |
| **Using sections again makes no loop** | D-254 |
| **An extension of a published section holds wherever the section is used** in the application | One section, one form. Two places that need different content use two sections, or a condition for showing |

**Copying and preferences:**

- **A copy** takes addresses under its copier's own name (ADDRESS-6) and records **"copied from"**, with the address and version.
- Updates of the original **do not flow** into a copy; the Studio shows that the original has a new version.
- **Preferences** — hiding, ordering, pinning — point to **the same addresses of parts**: one system of addresses for all.

**Checked against the cases:**

| Case | Result |
|---|---|
| A clinic shows "Customer" as "Patient" in a community CRM detail | Relabel |
| A loyalty module adds "points" into a published container of a customer's detail | Add, stable |
| An organisation hides "fax", then tries to hide "date of birth", which is required | The first allowed; the second refused |
| Two community modules relabel the same part | A conflict at installation; the application chooses |
| A page for triage uses a patient's card published by the clinic's module | Used again |
| CRM version 2 removes a group not published, which an organisation had moved | The break shown at installation (part E) |
| An organisation needs a customer's view as a board | Copy |

### The written form and its proof

*(D-257)* Root question: **how is a view written, so that the compiler can check it, an agent can make it, and its examples prove what it shows?**

**One example per page pattern** is in [the module text format](../c2-model-store/12-module-text-format.md#the-forms-of-presentation), with the forms of presentation (D-287).

**The form:**

- **A view module is an ordinary module document** — the same head, the forms it uses stated, its version, its fingerprint. No second path (D-249).
- **Two forms of the system's own:** **`view`** — one card, one page; **`view_extension`** — the operations on another view (D-256).
- *D-375:* **A view module holds views and view extensions, with their examples, and no card of logic**; an application holds no view (`module.7`). **The card `navigation` is the application's**, at most one (`navigation.1`). Both are checked at freezing ([the format](../c2-model-store/12-module-text-format.md#the-checks-of-the-format)).
- **One kind of example: `shows`**, a sibling of the read rule's `sees`.
- **The mark `published`** is written only as `true` ([principle 9](../c2-model-store/12-module-text-format.md#principles)).
- **Sources of values are nodes of the formula family**, so that a condition for showing reads them with no second language:

| Node | Meaning |
|---|---|
| `this` | The subject of the page — as in a read rule |
| `row` | The row shown |
| `parameter` | A parameter of the page |
| `reader` | The reader (D-255) |
| `relative_time` | A relative time from its closed list (D-255) |
| A fixed value | Written as it is |

**A sketch** — its keys are written in [the module text format](../c2-model-store/12-module-text-format.md#the-view) (D-287):

```json
"claims_for_me_to_approve": {
  "form": "view",
  "label": {"en": "Claims to approve", "id": "Klaim untuk disetujui"},
  "pattern": "list",
  "subject": {"reading": "claims/waiting_for_approval",
              "with": {"approver": {"op": "reader"}}},
  "regions": {
    "columns": [
      {"column": "number"},
      {"name": "holder", "path": ["policy", "holder", "name"],
       "label": {"en": "Holder", "id": "Pemegang"}},
      {"column": "amount"}],
    "row_actions": [
      {"action": "claims/approve", "on": {"op": "row"}},
      {"name": "vip_review", "action": "claims/send_to_review",
       "on": {"op": "row"}, "when": { … yes or no … }}]
  }
}
```

**The example `shows` — the layer of meaning:**

```json
"hana_sees_two_claims": {
  "form": "example", "kind": "shows",
  "facts": { … }, "reader": "hana", "read_at": "2026-12-07",
  "view": "claims_for_me_to_approve",
  "expect": {
    "rows": ["c1", "c2"],
    "parts": {"vip_review": {"shown_for": ["c2"]},
              "amount": {"closed": "no_opening"}}
  }
}
```

- **It states structure only:** which rows appear; which parts are shown, not shown, closed, or not computable; the first values of a form. **Never a computed value** — values are proved by the examples of logic modules, so a view's proof does not break when a formula changes.
- **A part closed always states why**, as in `sees` (D-181): closed for another reason than the author meant, the example fails.
- **The visual layer is not written:** the same example is rendered through "show a page" over its example kernel, for people to look at, in the Studio and in an agent's session — door 4 of [its doors](01-concept.md#its-doors). **Shown before freezing, never required:** the system cannot prove that someone looked, and the layer of meaning keeps the results right. The layer of meaning is checked through door 5.
- **Required where a view holds logic:** **a view with a condition for showing has at least one example `shows`**, since the condition is the one formula a view may hold (D-253). Elsewhere an example is not required; **a view no example shows is a measure of health** in the Studio, as a read rule no example sees ([the read rule](../c2-model-store/12-module-text-format.md#the-read-rule)); a condition no example covers is advised.

**The numbered checks** are in [the module text format](../c2-model-store/12-module-text-format.md#the-checks-of-the-format) (D-287), one fact in one place.

**Draft operations:** none written by hand. The closed list **is derived from the forms** — add, change, remove per kind of card ([C10](../c10-module-lifecycle.md), D-164) — so an agent makes a view as it makes a logic module.
