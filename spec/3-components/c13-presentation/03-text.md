# C13 — Presentation: text of meaning and formatted text

*In short:* text is meaning for people and never computes; this part sets where text appears, the one closed model of formatted text — a tree in the graph, the standard's text marked `formatted` in the kernel —, the form `clause` with its number a label and one language that holds, a rule's pointer to its clauses with a review required when a clause's text changes, and import through the Studio's draft operations.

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
| 7 | Comments and discussion | The kernel, as facts | **No new mechanism** (D-248): the standard's text — formatted where the property is marked `formatted` (D-259) | D-248 |
| 8 | The text of a document of evidence, for search | The kernel | Plain | D-248 |
| 9 | Sentences of the mechanical explanation | Made by the system | Plain | D-103 |
| 10 | The text of an e-mail in an outgoing mapping — subject and text | The graph; its values from properties | Plain | D-214; `outgoing_mapping.4` |
| 11 | The reason of an action or a proposal | The kernel | Plain | D-35 |
| 12 | The brief of an agent workflow | The graph | Plain, by language | `agent_workflow.11` |

**A fact of the standard:** its value types are **a closed list of seven**, and "text" is a sequence of letters that may come with a language code (`form/03` §2.1, §2.5; VALUE-1); **content may not add a value type**, and must use the existing types, units, choice lists, or concepts (VALUE-3). Formatted text in the graph (places 3, 4) is a form of the system's module documents; **in the kernel (place 5) it becomes the value of a fact** — see [formatted text](#formatted-text).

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

**Checked against the cases:**

| Case | Where its text is |
|---|---|
| A policy's wording | Clauses; fixed text in the document; the table of benefits as **data** |
| A procedure for claims | Clauses, some pointed to by rules, the rest guidance |
| A monthly report | Prose at issue, as facts |
| A letter rejecting a claim | Fixed text with a slot inside a sentence; a clause cited |
| A regulator's circular | Clauses owned outside |
| Community OS's guide for contributing, and a discussion | Clauses; comments as facts |

### Formatted text

*(D-259)* Root question: **how is formatted text written and kept, so that the standard stays whole, the kernel does not change, text holds no logic, and it can still be searched and its personal parts erased?**

**One model — a closed list:**

| Element | Note |
|---|---|
| Paragraph | |
| Heading, **three levels** | |
| Bulleted list, numbered list | **May be nested** — legal text uses (a), (i) |
| Emphasis, **strong emphasis** | |
| A line break inside a paragraph | For the address of a letter |

The list of v1 — "paragraphs, headings, lists, emphasis" ([§1](../../1-scope.md#documents), D-248) — **made precise, named openly:** the levels of heading, two strengths of emphasis, the line break. **The style of numbering** — 1, a, i — is style, locked by the shell (D-249).

**Two places, two writings, one model:**

| | **The graph** — clauses, fixed text in views | **The kernel** — fields of prose, comments |
|---|---|---|
| Writing | **A JSON tree**, as [principle 4](../c2-model-store/12-module-text-format.md#principles) of the module text asks — structure, not a small language inside text | **The standard's text**, with a small writing inside it |
| A slot inside a sentence | **Yes**, as a node that points | **No** — prose written by a person has none |
| A reference between clauses | Yes, as a node that points (D-261; [the clause](#the-clause)) | No |
| Mapped both ways exactly | Yes, for a tree with no slot and no reference | Yes |

**Why a tree in the graph:** a slot inside a sentence must be **a node that points**; written as `{name}` inside text, it would be a language of templates, refused by [the inventory](#the-inventory) (D-258).

**Prose as the value of a fact** — five ways compared:

| Way | Keeps the standard | Kernel changed | Readable by a reader of the standard | Cost |
|---|---|---|---|---|
| **A. The standard's text + a mark "formatted" on the property card + a small writing** | ✓ | **No** | ✓ As ordinary text | A small language inside text |
| B. A JSON tree kept as text | ✓ | No | ✗ | Operations on text mean nothing |
| C. Every paragraph an entity | ✓ The purest | No | In part | **Very heavy**; emphasis inside a sentence impossible |
| D. Prose as an attached file | ✓ | No | ✗ | Prose is testimony, not evidence; an upload for every text |
| E. Plain text only | ✓ | No | ✓ | Fails the need for lists and emphasis in a report (finding D of documents) |

**Chosen: A.**

- **The mark `formatted`** on a property card of type text — a mark of the system's own, as `searchable` (D-198) and `named_only` (D-181). The kernel still checks only the standard's value types (D-34; [C1](../c1-kernel/01-concept.md#a-small-kernel)), and an export to the standard stays valid.
- **Its writing: a small strict part of CommonMark**, few marks:

| Mark | Meaning |
|---|---|
| A blank line | A new paragraph |
| `#`, `##`, `###` at the start of a line | A heading |
| `- ` or `1. ` at the start of a line | A list |
| `*…*` and `**…**` | Emphasis |
| `\` | Makes a mark an ordinary letter |

- **Every other character is an ordinary letter**: Markdown beyond these — tables, links, underscores — **is not refused, it shows as written**. So refusals are rare.
- **One meaning, one writing.**
- **What does not parse is refused by the write gate** — a star with no pair, for example ([meeting the gates](08-meeting-the-gates.md#meeting-the-gates), point 5). The exact grammar is not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)).
- **An exception to principle 4, named openly:** a second small language, held by its few marks, every other character a letter, and testing to the bar of the system's forms (D-132).
- **Rules read the value as written** — text, as the standard reads it — so the evaluator does not change and every result of the standard stays identical; the Studio advises against computing on prose.

**A plain form**, defined exactly — the marks removed, paragraphs apart by a blank line — **for the index of search** ([meeting the gates](08-meeting-the-gates.md#meeting-the-gates), point 5), so that searching does not stumble on a star, and wherever only plain text can go.

**Personal data inside prose:**

- The standard erases **one whole value**, and only of a property marked personal (FACT-23, FACT-25). Erasing one name inside a paragraph is **not possible in the standard**.
- So **a formatted property that may hold people is marked personal**, and erasing erases the whole prose.
- **The Studio asks explicitly** for every formatted property: personal or not — **never a default in silence**.
- Free text naming a person in a property not marked personal stays **the limit stated openly** (D-228).

**A slot inside a sentence** (the graph):

| Matter | Rule |
|---|---|
| The source of its value | The closed list of B3 (D-255) |
| A value closed or not computable | **The locked signal shown inside the sentence**, never empty in silence |
| The format of numbers and dates | The shell's, by the reader's language |
| A slot holding formatted prose | Only as **a whole section**, never inside a sentence |

**A limit of size:** no limit exists yet on **any** value of text in the system — not only formatted text. **One limit for every value of text**: checked by the write gate (D-279), its number not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)).

**Checked against the cases:**

| Case | Result |
|---|---|
| The commentary of a monthly report, with lists and emphasis | A formatted field of prose ✓ |
| A letter: "Dear {the holder's name}," | A slot in the graph's tree ✓ |
| A policy's wording with a table of benefits | Clauses as a tree; the table a slot of data ✓ |
| A comment in Community OS | A text property marked formatted, no new mechanism ✓ |
| An agent writes Markdown with a table | Not refused; the table shows as text ✓ |
| Erasing a claimant whose name is in a letter's prose | The whole prose erased ✓. **The frozen file of the letter holds the name too**: its content destroyed, its fingerprint kept (D-277; [G3](07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts)) |

**Toward the standard:** the mark "formatted" with its writing, a candidate (CF-56).

### The clause

*(D-260, D-261)* Root question: **what is the shape of a clause, so that its address stays when its number changes, and its text can be arranged, read, and searched?**

**The form** — *D-260* (following from D-248, the standard's addresses, and earlier decisions):

| # | Decision | From |
|---|---|---|
| 1 | **A card of the form `clause`:** a name — its address the module's address + the name, **never used again**; a number; a title by language; formatted text, a tree (D-259); a parent. **The order of its parts is a list on the parent.** **A clause with no parent is a whole text** — "Policy wording". One form | D-248; ADDRESS-1, ADDRESS-8 |
| 2 | **The number is written by the author, never derived from order** — legal texts keep their numbers, as "4.2a" inserted. The Studio may propose renumbering | The lesson of Akoma Ntoso (D-248) |
| 3 | **The size of a clause is the author's.** Every node has an address; **a rule that must point to part of a clause splits it into parts** — cheap, since a number is a label | Point 1 |
| 4 | **A clause that guides:** one no rule points to. Its author may mark it **"guidance only"**, written only as `true` ([principle 9](../c2-model-store/12-module-text-format.md#principles)), so that the Studio stops advising to formalise it | The lowest path (D-258) |
| 5 | **Versions with its module.** A meaning changed at its root takes a new name, as a concept does. *D-296:* **a clause's name names the provision — "article 5" — not its wording**; a wording changed keeps the name and **forces the review** of every rule pointing to it (D-263); a new name only when the provision becomes another | ADDRESS-9 |
| 6 | **Where it lives is free:** in the module of its rules, or in a module of text of its own. **Text from outside, and text used by several modules, live in a module of their own.** *Consequence:* a text changed in another module makes every module pointing to it take a new version — **and that is its review** ([a rule and its clause](#a-rule-and-its-clause)) | A version used is exact (ADDRESS-11; `module.6`) |
| 7 | **Who may read it:** read rules over the meta view, with their defaults — community modules open to everyone, private ones to the organisation's members; a confidential procedure closed by a read rule | D-82, point 7; D-203 |
| 8 | **Searching clauses:** through the plain form of their text (D-259), in the meta view, by the same search (D-122); **the door widened** (D-279; [meeting the gates](08-meeting-the-gates.md#meeting-the-gates), point 6) | D-259; D-198 |

**The language that holds** — *D-261:* **every whole text names one language that holds; the others are marked as translations.** A reader of a translation sees the signal **"translation — the text that holds is in Indonesian"**; when the text that holds changes and a translation has not, the signal **"translation behind"**. *Not chosen:* every language equal — simpler, but nothing decides when two versions differ in meaning. *An example only, not checked against a source:* Indonesian law is understood to ask for Indonesian in agreements with Indonesian parties.

**A reference between clauses** — *D-261:* **widening of v1, named openly** ([§1](../../1-scope.md#documents)). **A node inside a clause's text that points to the address of another clause** — in the same module, or in a module it uses — **shown with that clause's number of now**; the compiler checks that it exists. **Only to a clause:** never to an entity, never to an address on the web. *Not chosen:* "see clause 5" as plain text — renumbering would make it wrong in silence, the very fault stable addresses close.

**Checked against the cases:**

| Case | Result |
|---|---|
| A policy's wording: clause 4.2a inserted; Indonesian holds, English a translation | ✓ The address stays; the signal of translation |
| A procedure for claims: step 3 split, so that one rule points to one part | ✓ Split into parts |
| A regulator's new circular; its translation not yet updated | ✓ "Translation behind" |
| Community OS's guide for contributing, read by anyone | ✓ A community module, open |
| A procedure for detecting fraud, confidential | ✓ Closed by a read rule |

### A rule and its clause

*(D-262, D-263)* Root question: **how does a rule point to the clause it formalises, so that a number can name its ground — "under clause 4.2" — and a change of the text forces a review of its rules?**

**The pointer and what follows from it** — *D-262* (following from D-248, D-260, the trace, and the freeze gate):

| # | Decision | From |
|---|---|---|
| 1 | **A pointer `clauses` on every card of a rule** — computed, helper, constraint, contribution, read rule, reaction, kind of action, agent workflow, hold: **a list of clause addresses. Never required** — many rules of business have no text. Many to many; a finer pointing goes through a helper, or by splitting the clause (D-260, point 3) | D-248: every rule points to the clause it formalises; the finding "a general rule, except …" |
| 2 | **The compiler checks** that every clause pointed to exists — in the module itself, or in a module it uses. **A rule pointing to a clause marked "guidance only"**: the Studio advises, since the two contradict | The pattern of the existing checks; D-260, point 4 |
| 3 | **A new item, "citation"**, in views and documents: it shows the clauses behind a value. **Only the rules on the path of the trace that decided the value** — the branch taken — are cited, never every rule read. A constraint's refusal cites the constraint's clauses the same way | The finding "the explanation carries the clause into a document" (D-248); the trace (D-103) |
| 4 | **The number and title cited are those of the module set at the *R* of the computation** — so a citation is produced again exactly, and **frozen when its document is issued** | Two times; producing again exactly |
| 5 | **What starts a review:** only a change of a clause's **text in the language that holds**, or of **its place among its parts** (parent, order). A number, a title, or a translation changed starts none | D-260, D-261 |
| 6 | **The behaviour-change report before installing** names the clauses changed and the rules pointing to them | The behaviour-change report (D-23) |
| 7 | **The Studio shows the coverage of every whole text:** clauses formalised, clauses "guidance only", clauses neither — a measure of health | The lowest path (D-258); health |

**The mechanical explanation** ([C6](../c6-doors-in.md), door "explain") names the clauses of the rules on its path — point 3 applied to it.

**Text from outside** — *D-263:* **whoever copies it publishes it under its own name, marked as a copy of text from outside**, with its source — the issuer, its number, its date, and **the fingerprint of the original file as evidence**. An association, an organisation, or Community OS as shared vocabulary may be the one who copies. **Never presented as the regulator's own:** a reader sees "copied by X from the OJK circular number …". **An organisation chooses which copy it trusts** — by the module it uses; an organisation copying for itself alone is the same path. **If the issuer joins Uniti later**, rules move to its own addresses by a new version — and that is their review. How the original file travels with the module: [import and proof](#import-and-proof) (D-265). *Not chosen:* Uniti holding the issuer's name in trust — it breaks "only an owner creates addresses under its name" (ADDRESS-6) and could mislead as official; every organisation copying alone — safe, but the work doubled and never shared. *An opportunity, noted:* copies of regulations as shared vocabulary in Community OS.

**Made clear** — *D-291* ([the blind paper test](../../../appendix/presentation-blind-test.md)):

1. **A provision changed keeps its clause's name**, its new text starting review; a new provision takes a new name (`clause.8`). *D-296* ([the second run of the paper test across the main paths](../../../appendix/main-paths-paper-test.md#second-run--the-whole-system-step-5a)): **a difference from the standard, stated openly** — an address whose meaning changes takes a new one (CHANGE-7); a clause is the system's form, and **the forced review guards those who point to it** in place of a new address. *Why:* the citation "article 5" stays continuous. *Not chosen:* a new name for every wording — one rule with the standard, but rules pointing to the old name would not be forced to review and would cite the old wording in silence.
2. **"Translation behind" is computed at freezing:** a translation whose text has not changed since the version in which the text that holds last changed; it clears when the translation changes.
3. **The mark of a copy and its fingerprint describe the text that holds.** A translation is the copier's own — even one the issuer published — and is never marked a copy.
4. *D-377:* **a copy kept by an association for its members is the association's own module** — under its owner name, frozen at its home, **opened to all by its read rules** (D-82, point 7), and shared through Community OS; never Community OS's (D-263). The text of a regulation is public; sharing with named organisations only is not in v1.
5. **Nothing in v1 watches an issuer outside the system:** a new circular reaches the copy only when a person of the copier brings it in — a limit stated openly.
6. **A constraint's refusal cites its clauses in the refusal itself** (D-262, point 3); the item "citation" of a view points to a computed value (`view.14`).

**Review when a clause changes** — *D-263:* **required.** At freezing, **every rule pointing to a clause whose text in the language that holds, or whose place, differs** — between the draft's base and the draft, for a clause of the module itself; between the version used before and after, for a clause of a module used — **is changed in the draft, or confirmed "still right" by a person.** An agent only proposes. The confirmation is a stage of the [freeze gate](../c10-module-lifecycle.md#freezing): accepted only from a door the person uses directly, as the confirmation of an expected result (D-165, D-169), and **kept in the freeze record** — who, against which version of the clause, when. A rule changed in the draft is seen by the person who freezes among the differences. *So compliance can be shown:* "this rule was reviewed against version 2 of the circular, by X, on Y." *The cost:* one confirmation per rule pointing to a changed clause, even for a typo — **several confirmed at once, as one list** (D-280; [meeting the gates](08-meeting-the-gates.md#meeting-the-gates)). *Not chosen:* advice only — quick, but a rule could drift from its text in silence, the very fault the pointer exists to close. *Noted:* for a clause in another module, a review is already forced by the exact version used (ADDRESS-11); this decision matters most for a clause in the same module.

**A letter to a customer citing a clause of a private module** — private clauses closed to outsiders by default (D-82, point 7) — follows who the reader is at issue: the clause must be opened to the recipient by a read rule (D-273; [G1](07-documents-issued.md#the-action-issue-and-its-reader)). The confirmation in the freeze record and the stage of the freeze gate are in [C10](../c10-module-lifecycle.md) (D-269); the key `clauses` and its numbered checks in [the module text format](../c2-model-store/12-module-text-format.md#the-checks-of-the-format) (D-264, D-287).

**Checked against the cases:**

| Case | Result |
|---|---|
| A letter refusing a claim: "under clause 4.2 of the policy wording" | ✓ Cited from the path of the trace, the version of the computation, frozen at issue |
| The policy's clauses renumbered | ✓ Citations already issued stay right; no review |
| A new version of an OJK circular changes a limit | ✓ The modules using it must take a new version; every rule pointing to the changed clause confirmed by a person |
| A typo fixed in an internal procedure | One confirmation per rule pointing to it — a cost accepted |
| A rule of discount with no text | ✓ No pointer; no advice |
| A rule pointing to a clause marked "guidance only" | ✓ The Studio advises |
| An association copies a regulation; two insurers use its copy | ✓ "Copied by the association from …"; each chooses to trust it by using it |

### Import and proof

*(D-264, D-265)* Root question: **how does text that already exists — a policy in Word, a circular in PDF — come in as clauses, and what proves that all of this part holds?**

**Import and checks** — *D-264* (following from the draft operations, D-258 – D-263, and the pattern of the numbered checks):

| # | Decision | From |
|---|---|---|
| 1 | **Import needs no mechanism of its own.** The Studio's agent turns a file into draft operations — add a clause, and the rest, derived from the forms; a person sees the cards beside the original file, and freezes. **How a file is split into clauses is a heuristic — not fixed by this specification** ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)) | D-164 |
| 2 | **Numbered checks for a clause** — the table below. **Two clauses under one parent never share a number**, since a citation would be ambiguous | D-260, D-261, D-263; the pattern of `view.9` |
| 3 | **No slot in a clause.** A clause has no subject, so a slot would have nothing to point to; slots live in views and documents | D-259, D-260 |
| 4 | **Checks for the pointer `clauses` and for the item "citation"** | D-262 |
| 5 | **The review of a changed clause** a numbered stage of the freeze gate | D-263 |
| 6 | **An example proves a citation:** a question of an example `compute` may state **`cites`** — the clauses expected on the path. **Optional**, so every example already written stays valid | The pattern `questions` → `result` |
| 7 | **The forms are in [the module text format](../c2-model-store/12-module-text-format.md)**, with their examples, as the form of a view is (D-287) | D-257 |

**The numbered checks** are in [the module text format](../c2-model-store/12-module-text-format.md#the-checks-of-the-format) (D-287), one fact in one place.

*Advice, never a refusal:* a rule pointing to a clause "guidance only"; the coverage of a whole text (D-262).

**The original file of a text from outside** — *D-265:* **the module holds only its fingerprint; the file is kept as an attachment** ([D-34](../c1-kernel/01-concept.md)) **in the kernel of the one who copies**, carried by an action of theirs, and read through the read gate. **The shape of a module package does not change** ([C10](../c10-module-lifecycle.md), D-218). Anyone holding the issuer's official file can check that it matches; a copier who does not share the file leaves the reader to fetch it from the issuer. *Not chosen:* the package carrying the file — complete even for an organisation with no connection, but it changes the package's shape, kept for ever and signed, makes it heavier, and opens which files may travel.

**Checked against the cases:**

| Case | Result |
|---|---|
| A policy in Word, forty pages, imported | ✓ The agent proposes clauses; a person checks them beside the original, and freezes |
| Two clauses "4.2" under one chapter | ✓ Refused at freezing, naming both (`clause.4`) |
| An author writes "{the holder's name}" into a clause | ✓ Refused (`clause.5`) — a slot belongs to a view or a document |
| An example: a claim refused, the citation expected "4.2" | ✓ Proved by `cites` |
| An auditor doubts a copy of a circular | ✓ The fingerprint checked against the regulator's file |
