# C13 — Presentation: text of meaning and formatted text

Part C of the [discussion plan](README.md#discussion-plan), in five steps: C1 the inventory; C2 formatted text; C3 the clause; C4 a rule and its clause; C5 import and proof.

## Specification

### The inventory

*(D-258)* Root question: **where does text appear in the system, what may it say, and what must it not say?**

**Where text appears** — twelve places:

| # | Place | Lives in | Plain or formatted | Where decided |
|---|---|---|---|---|
| 1 | Labels and definitions of cards; the rejection message of a constraint | The graph | Plain, by language | The standard (CONCEPT-1, CONCEPT-3, CALC-37) |
| 2 | A view's own text — title, help, contextual labels | The graph, a view module | Plain; help perhaps formatted | D-255 |
| 3 | **Fixed text in a section of a document** — a policy's wording, a letter's head | The graph, a view module | **Formatted** | D-254; its shape here |
| 4 | **Clauses** — text of meaning: procedures, policy wording, regulations | The graph | **Formatted**, by language | D-248; its form here |
| 5 | **Fields of prose filled at issue** — the commentary of a monthly report | **The kernel, as facts** | **Formatted** | D-249; its shape here |
| 6 | Ordinary properties of text — a description, a note | The kernel | Plain, the standard's text | The standard |
| 7 | Comments and discussion | The kernel, as facts | **No new mechanism** (D-248): the standard's text — formatted only if the mark of C2 exists | D-248 |
| 8 | The text of a document of evidence, for search | The kernel | Plain | D-248 |
| 9 | Sentences of the mechanical explanation | Made by the system | Plain | D-103 |
| 10 | The text of an e-mail in an outgoing mapping — subject and text | The graph; its values from properties | Plain | D-214; `outgoing_mapping.4` |
| 11 | The reason of an action or a proposal | The kernel | Plain | D-35 |
| 12 | The brief of an agent workflow | The graph | Plain, by language | `agent_workflow.11` |

**A fact of the standard:** its value types are **a closed list of seven**, and "text" is a sequence of letters that may come with a language code (`form/03` §2.1, §2.5; VALUE-1); **content may not add a value type**, and must use the existing types, units, choice lists, or concepts (VALUE-3). Formatted text in the graph (places 3, 4) is a form of the system's module documents; **in the kernel (place 5) it becomes the value of a fact** — the question of C2.

**What text says, and what it does not:**

| Text **says** | Text **does not say** (whose it is) |
|---|---|
| Meaning for people — a rule in words, guidance, an explanation | **A calculation or a condition** — "if VIP, add this paragraph" is **a section with a condition for showing** (D-255), never logic inside text |
| Structure — paragraphs, headings, lists, emphasis | **Style** — fonts, colours, sizes are locked by the shell (D-249) |
| **The place of a value inside a sentence** — "Dear {name}": **a slot that points**, its source from the closed list (D-255) | **A formula inside text** — there is no language of templates |
| | **Data used by rules** — a table of benefits in a policy's wording is **data**, facts or settings, shown through a slot; written as text, no rule could read it. As the terms of one case are facts (D-248) |
| | **Personal data in text of the graph** — a template, a clause: personal data always comes through a slot. The compiler cannot check it; **the Studio advises** |

**Costs, stated openly:**

| Cost | From | Taken |
|---|---|---|
| **No grammar made for a value** — "1 claim" against "2 claims", forms of address: sentences are written neutrally — "Claims: 2" | Text does not compute | Accepted |
| **The format of a number or a date inside a sentence** — Rp 1.500.000, a date in Indonesian | Behaviour of the shell, by the reader's language | Parts I and J, not the author's |
| **A typing error in a handbook needs a new version of its module** — general text lives in the graph, so a change goes through freezing and installing | "What is slow in the graph" (D-248) | Accepted: a procedure should be versioned and approved; **the Studio must make it light** |

**The lowest path — always allowed** (the tension "not formalising too much"):

- A module holding only clauses, **with no rule pointing to them** — a procedure kept as guidance. **The Studio advises; it never refuses.**
- A document of text in sections only, **with no slot**.

So an organisation may start from text and formalise a little at a time.

**Holes found, and where they go:**

| # | Hole | To |
|---|---|---|
| 1 | **Formatted text as the value of a fact.** *Direction, agreed for C2:* **no new value type** — the kernel checks only the standard's value types, and the design of files chose no new value type for the same reason (D-34); **the standard's text, with a mark of the system's own on the property card, "formatted"**, as the marks "searchable" (D-198) and "opened only when named" (D-181); the write gate checks its writing (part H). *Cost:* a small language inside text — an exception to [principle 4](../c2-model-store/12-module-text-format.md#principles) of the module text, to be named openly, with one way of writing | C2 |
| 2 | **A slot inside a sentence**, not only a section — the letter | C2 |
| 3 | **Links, tables, and pictures inside text** — **not open: widening beyond v1**, since v1's list is decided — paragraphs, headings, lists, emphasis; a closed list ([§1](../../1-scope.md#documents), D-248) — its answer by default no. **One exception to weigh:** a reference from one clause to another — "see clause 5" — common in legal text | C3 |
| 4 | **Search and redaction of personal data inside prose** — the whole value, or a part | C2 |
| 5 | **The size of a clause** — an article, a paragraph, a sentence; a rule pointing to part of a clause | C3 |
| 6 | **The number of a clause** — a label written by its author, or derived from order; legal texts keep their numbers | C3 |
| 7 | **Language** — every translation equal, or one language authoritative, as legal text needs | C3 |
| 8 | **Searching text of meaning** — the door "search" reads the kernel only; "the clause about leave" in the graph has no way yet | C3 |
| 9 | Clauses **in the logic module** whose rules point to them, or **in a module of text of their own** | C3, C4 |
| 10 | **Citing a clause in a letter** — "under clause 4.2 of your policy": which label, which version | C4 |
| 11 | **Text from outside** — a regulator not on Uniti: who owns its addresses, since only an owner may create addresses under its name (ADDRESS-6) | C4 |
| 12 | Review when a clause changes | C4 |

**Checked against the cases:**

| Case | Where its text is | Holes it raises |
|---|---|---|
| A policy's wording | Clauses; fixed text in the document; the table of benefits as **data** | 3, 5, 7 |
| A procedure for claims | Clauses, some pointed to by rules, the rest guidance | 5, 9 |
| A monthly report | Prose at issue, as facts | **1**, 4 |
| A letter rejecting a claim | Fixed text with a slot inside a sentence; a clause cited | **2**, 10 |
| A regulator's circular | Clauses owned outside | **11**, 12 |
| Community OS's guide for contributing, and a discussion | Clauses; comments as facts | 3, 7 (place 7) |
