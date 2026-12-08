# C13 — Presentation: concept and boundaries

Part A of the [discussion plan](README.md#discussion-plan).

## Specification

### Concept and boundaries

*(D-252)* Root question: **how does meaning reach a person as a page, and leave as the file of a document, with no new judge and no logic outside the graph?** Its role in one sentence (D-250): **presentation gives meaning its form for people.**

**Four points**

1. **No new crossing, no new judge.** The system's three crossings stay as they are ([§2 Main paths](../../2-architecture.md#main-paths)); presentation lives wholly inside **meaning out**, judged by the read gate.
2. **Presentation asks as the reader.** Every value, label, row, and file that enters a page is asked of the read gate **with the identity of the reader** the page is for. So presentation **never holds meaning its reader may not see**: composing a page on the server is as safe as a browser calling the doors itself — and faster, and the same for every channel. It never calls the evaluator (D-107, D-250).
3. **The page description is the one contract** between presentation and its channels: **declarative**, in **the closed vocabulary of components**, **versioned with the shell**, carrying **the locked signals** (D-249). The same description serves the web shell and MCP Apps — for MCP Apps, the shell's renderer goes with it inside the isolated frame; **the file of a document issued is rendered from the same description**. *Principle:* one vocabulary, one visual result. Whether the browser's renderer is used again on the server is decided in [§5](../../5-technology.md).
4. **Deterministic.** A page is a function of the module set, the facts — preferences among them —, the reader, the view, its parameters, and (*T*, *R*). No new source that is not fixed enters ([§2 Main paths](../../2-architecture.md#main-paths), determinism). Only the reader's rights may differ if they change later; **that is why the file frozen at issue is the legal copy** (D-249).

| Presentation does | It does not (whose it is) |
|---|---|
| Generates the base from the model, by its rules | Compute (C3) |
| Chooses the view for a reader — the application's navigation, view modules, preferences — reading the structure of views from the model store | Judge what may be read (C12): every content it shows is released by the read gate |
| Composes the page description, the locked signals always in it | Record facts (C4): an issue is recorded by the write gate |
| Renders the file of a document issued and computes its fingerprint; wraps a page for MCP Apps | Keep files (C1); confirm an act of will (C7, D-173) |
| Calls only the model store, for the structure of views, and the read gate, for every content | Hold the design system or render in the browser (C14) |

**The web shell** ([C14](../c14-web-shell.md)) holds the design system, renders page descriptions, keeps a form's input not yet sent — not testimony —, applies preferences of accessibility, and calls only the doors.

### Two paths

**Named openly as widening** — a new path comes only with a new form of the system ([§2 Main paths](../../2-architecture.md#main-paths), rule 5); the form of a view is new (D-249). Both are derived from paths that exist; their steps are in [§2 Main paths](../../2-architecture.md#main-paths), paths 7 and 8.

| Path | Derived from | In short |
|---|---|---|
| **Show a page** | Read, in the shape of a page | A request for a view → the reader recognised → presentation chooses the view and asks every content as the reader; **a condition for showing judged as a free question** → the page description → the channel renders |
| **Issue a document** | **The decision first, the result after** — as effect out | The action "issue" recorded — the view and its version, parameters, the position (*T*, *R*), fields of prose —, by a person after a preview or by a reaction → its content computed **at the position of the decision**, as a frozen rule, never cut, and released → the file rendered, its fingerprint computed → **a fact of result** attaches the file to the decision |

- **Writing from the shell is not a new path:** a form sends an action by the path of writing; an approval leads to identity's confirmation page (D-173).
- **Why the decision first:** the file must come from a decision recorded, not the reverse — the system's own initiative is recorded first (rule 4), and a reaction may issue, for example a monthly invoice. The content can always be produced again; **the legal copy is the file whose fingerprint is recorded**.
- **Who the reader is at issue** — *D-273:* **the recipient**, as in effect out; with none, the issuer; for a reaction with none, its responsible person ([part G](07-documents-issued.md#the-action-issue-and-its-reader)).

### The four roles of a document as mechanisms

| Role ([§1 Documents](../../1-scope.md#documents), D-248) | Path | New? |
|---|---|---|
| Evidence | Write — an upload, an action with its attachment, a pointer to a place in the file | No; the write gate widened — *D-274:* its check in part H ([evidence](07-documents-issued.md#evidence)) |
| A view issued | **Issue a document** | **Yes — the one new path of documents** |
| A source of meaning | The model in — clauses are content of modules | No |
| Work in progress | Write, for a shared discussion; private drafts after v1 | No |

**Checked on six cases:** a clinic's receptionist registering a patient (show a page, then write); a claims handler opening the work list (show a page; claims closed to them absent or marked); a dashboard with a part shown when the salary passes a limit, opened by someone with no right to salaries (the condition judged as a free question, refused before computing — no leak); a card for approving a claim through MCP Apps (the same description; the agent sees only what it may; approving leads to the confirmation page); a monthly report issued by a manager (a preview, "issue" with commentary, the file and its fingerprint); a reaction issuing a monthly invoice (the decision, then the file — **its reader left to part G** — *decided, D-273*).
