# C13 — Presentation: the generated base

*In short:* every module is usable the day it is installed through the generated base — a list and a detail for every concept, a form for every kind of action, a list for every named reading —, computed by the system's own rules, never stored, its every part named by its model address and published, a personal property never a column of a generated list except a concept's title.

## Specification

### The generated base

*(D-266, D-267)* Root question: **how does every module work with no view module of its own — usable the day it is installed — with no logic, and with addresses the layers above can extend?**

**What follows from the sources** — *D-266:*

| # | Decision | From |
|---|---|---|
| 1 | **Computed, never stored.** The generated base is a function of the module set; it is not a module and is never frozen. **Its rules are the system's own, versioned with the release** — as the sentence shapes of the mechanical explanation are ([C6](../c6-doors-in.md), point 6) | [Determinism](01-concept.md#concept-and-boundaries), point 4; "presentation generates the base from the model, by its rules" |
| 2 | **Three patterns only:** for every concept **a list and a detail**; for every kind of action **a form**; for every named reading **a list** — *D-298:* a work list stays in its own list, apart from "my list" ([§4](../../4-cross-cutting.md), D-239). **A board, a calendar, a timeline, a flow of steps, a composed page, a document — never generated:** each needs an intent the model does not state, such as which choice property is a workflow. The Studio may propose them as drafts | [Page patterns](02-form-of-a-view.md#page-patterns-and-their-regions) (D-254) |
| 3 | **The detail:** the head; **one section for every module that gives the concept properties** — a loyalty module appears by itself as a section "points"; a related list for every reference that points to the concept; the actions — the kinds of action on the concept | The model; [B4](02-form-of-a-view.md#addresses-of-parts-and-extending) (D-256) |
| 4 | **The form:** the kind of action's parts `given`, in their written order; help from the card's definition | The kind of action |
| 5 | **Labels and help always from the cards, by language** — never invented, by an AI or otherwise, while in use, since a page must be determined. A label missing in the reader's language is shown in a language it has, that language marked (D-281; [channels](09-channels.md#channels), point 6) | D-255; determinism |
| 6 | **The navigation by default** — where the application chooses none ([§2](../../2-architecture.md#presentation)) — *D-372:* no card `navigation`, or no role of it fitting the reader ([the format](../c2-model-store/12-module-text-format.md#the-navigation)): the lists of concepts grouped by module, the readings, and the list of things to handle; *D-378:* **then the views of the view modules installed, grouped by module**; **its entries follow the read rules of the meta view** (D-82, point 7); which, and in what order, a heuristic. *D-378:* **A card `navigation` replaces it** for every reader a role fits | §2; D-82 |
| 7 | **The read gate as for any view:** a part refused shows the locked signal | [B3](02-form-of-a-view.md#pointing-and-conditions) (D-255) |
| 8 | **Heuristics:** order, the columns shown, what goes in the head — not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)) | — |

**A promise of stability** — *D-267:* **every part of the generated base is named by the address in the model it points to** — a property, a module, a kind of action, a reference —, **every container by its pattern's region**; **all these names are published** ([B4](02-form-of-a-view.md#addresses-of-parts-and-extending)). A new release may change order, labels, placement, and the columns shown — **never a name**. So an extension of the generated base — the most common there will be — never breaks in silence. *Not chosen:* no promise — freer heuristics, but a release could break the extensions of many organisations.

**Personal data in a generated list** — *D-267:* **a property marked personal is never a column of a generated list.** *D-289:* except the title, below. It shows in the detail, where a person looks at one person. **An organisation that needs it adds it by one extension "add"** — the Studio can make it; a preference cannot, since preferences only hide, order, and pin ([§2](../../2-architecture.md#presentation)). **The read gate decides who may see; the generated base decides what shows unasked.** *Why:* a list shows many people at once — on a shared screen, in a screenshot, to an agent. *Not chosen:* every property alike, the read gate alone — simpler, but a list of patients or customers would show identity numbers and telephones by default.

**How an entity is named** — *D-289* ([the blind paper test](../../../appendix/presentation-blind-test.md)): **a concept card may mark one of its properties as its title** — a patient's name, a claim's number. **The title shows wherever an entity is shown** — the head of a detail, the first column of a generated list, a reference, a related list, a search result, an answer to an agent — **even when it is marked personal**, and **always through the read gate**: a reader it is closed to sees the concept's label and "closed to you". Every other personal property stays out of the columns of a generated list. A child takes its parent's title unless its card names its own. A concept with no title is shown by its label and the entity's identifier; **the Studio advises a title, and the least sensitive property that tells entities apart** — a record number before an identity number. A title released is a personal value released, as any other (D-179). Its written form in [the format](../c2-model-store/12-module-text-format.md#cards). *Why:* the names of persons are nearly always personal, so without it a generated list of patients would have no column that tells them apart, and no reference could be shown by a name. *Not chosen:* no title, each view choosing — the generated base could not show a reference well.

**Checked against the cases:**

| Case | Result |
|---|---|
| A new rental module installed with no view module | ✓ A list and a detail of Rental, a form for each kind of action, a menu per module |
| A loyalty module gives Customer "points" | ✓ A section "points" appears in Customer's detail by itself |
| An organisation hides "fax"; a new release orders the columns otherwise | ✓ The hiding holds — the name unchanged |
| A clinic's list of patients | ✓ Name and status shown; identity number and telephone only in the detail |
| A claim's status wanted as a board | ✓ Not generated; the Studio proposes a draft board |
