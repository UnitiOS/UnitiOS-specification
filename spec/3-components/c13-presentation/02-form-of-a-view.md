# C13 — Presentation: the form of a view

Part B of the [discussion plan](README.md#discussion-plan), in five steps: B1 the inventory; B2 page patterns and their regions; B3 pointing and conditions; B4 the addresses of a view's parts and extending; B5 the written form and its proof.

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

**The parts of the form** — candidates:

| # | Part | Decided in |
|---|---|---|
| 1 | **The head:** address, label by language, pattern, subject, parameters | B2, B3 |
| 2 | **Regions**, per pattern | B2 |
| 3 | **Items** in a region: a property, a computed value, a reading, a kind of action, a work list, a link, fixed text, a group or a tab | B3 |
| 4 | **Arrangement:** order, groups, the size of tiles on a dashboard | B2 |
| 5 | **Conditions for showing**, on an item or a region | B3 |
| 6 | **Links** between views, with parameters | B3 |
| 7 | **The addresses of parts**, and the operations of extending | B4 |
| 8 | **Examples** — the layer of meaning and the visual layer | B5 |
| 9 | **The pattern "a document":** sections, fixed formatted text, slots, fields of prose | B2; part C |

**Holes found, and where they go:**

| # | Hole | To |
|---|---|---|
| 1 | **Moving a card on a board, or dropping on a calendar, is which action?** It must map to a kind of action — "change the status" | B2 |
| 2 | **Nested pages:** a customer's detail holds a list of their claims — another view embedded, or an ordinary item? | B2 |
| 3 | **A home with no subject** (a dashboard) against a page about one entity | B2 |
| 4 | **A label changed in a view:** in a clinic, "Customer" shown as "Patient" — allowed, or only through the concept's card? | B3 |
| 5 | **A view's default time** — a report "as of the end of last month": rules never read the clock, so "the end of last month" is worked out from the time the door gives, not by the view | B3 |
| 6 | **The first values of a form** — today, or the page's subject: placing a value, not computing, but it needs a rule | B3 |
| 7 | **"Me" in a condition or a parameter** — "the claims assigned to me": the rule language has no "reader"; perhaps a parameter the door fills, as it fills the time | B3 |
| 8 | **The language of a view's own text**, and whether help text is plain or formatted | B3; part C |
| 9 | **A chart on a dashboard:** which columns are its axes is content of the view; its kind of chart is the vocabulary | B2; part J |
| 10 | **A view when a logic module moves to a new version** | Part E |

**Checked against the cases:** every case approved for part B can be said with these parts, **once holes 1, 2, 5, and 7 are answered** — the receptionist (a form, its first values); the claims handler (a work list and its detail, "mine"); a report "as we knew it on …" (a parameter of time); a dashboard over three modules (tiles, charts); onboarding (a flow of steps, its state read from facts); the policy, the monthly report, the letter (the pattern "a document").
