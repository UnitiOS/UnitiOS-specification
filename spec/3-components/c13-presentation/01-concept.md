# C13 — Presentation: concept and boundaries

*In short:* presentation asks every content of a page or a document as its reader, through the read gate, with no new judge; this part sets what it does and does not, its two paths — "show a page" and "issue a document" —, the four roles of a document as mechanisms, and its doors.

## Specification

### Concept and boundaries

*(D-252)* Root question: **how does meaning reach a person as a page, and leave as the file of a document, with no new judge and no logic outside the graph?** Its role in one sentence (D-250): **presentation gives meaning its form for people.**

**Four points**

1. **No new crossing, no new judge.** The system's three crossings stay as they are ([§2 Main paths](../../2-architecture.md#main-paths)); presentation lives wholly inside **meaning out**, judged by the read gate.
2. **Presentation asks as the reader.** Every value, label, row, and file that enters a page is asked of the read gate **with the identity of the reader** the page is for. So presentation **never holds meaning its reader may not see**: composing a page on the server is as safe as a browser calling the doors itself — and faster, and the same for every channel. It never calls the evaluator for content (D-107, D-250) — *D-354:* only its door 13, for the decisions to issue ([door 2](#its-doors)).
3. **The page description is the one contract** between presentation and its channels: **declarative**, in **the closed vocabulary of components**, **versioned with the shell**, carrying **the locked signals** (D-249). The same description serves the web shell and MCP Apps — for MCP Apps, the shell's renderer goes with it inside the isolated frame; **the file of a document issued is rendered from the same description**. *Principle:* one vocabulary, one visual result. Whether the browser's renderer is used again on the server is decided in [§5](../../5-technology.md).
4. **Deterministic.** A page is a function of the module set, the facts — preferences among them —, the reader, the view, its parameters, and (*T*, *R*). No new source that is not fixed enters ([§2 Main paths](../../2-architecture.md#main-paths), determinism). Only the reader's rights may differ if they change later; **that is why the file frozen at issue is the legal copy** (D-249).

| Presentation does | It does not (whose it is) |
|---|---|
| Generates the base from the model, by its rules | Compute (C3) |
| Chooses the view for a reader — the application's navigation, view modules, preferences — reading the structure of views from the model store | Judge what may be read (C12): every content it shows is released by the read gate |
| Composes the page description, the locked signals always in it | Record facts (C4): an issue is recorded by the write gate |
| Renders the file of a document issued and computes its fingerprint; wraps a page for MCP Apps | Keep files (C1); confirm an act of will (C7, D-173) |
| Calls only the model store, for the structure of views ([C2](../c2-model-store/03-doors.md#doors), door 48), and the read gate, for every content ([C12](../c12-read-gate.md#its-doors), doors 1, 3, 12, 14) — *D-354:* and, to issue a document, the evaluator's door 13 for the decisions to issue, the kernel's door 7 to store the file, and the write gate for the fact of result | Hold the design system or render in the browser (C14) |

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
| Evidence | Write — an upload, an action with its attachment, a pointer to a place in the file | No; the write gate widened — *D-274:* its check in [meeting the gates](08-meeting-the-gates.md#meeting-the-gates), point 7 ([evidence](07-documents-issued.md#evidence)) |
| A view issued | **Issue a document** | **Yes — the one new path of documents** |
| A source of meaning | The model in — clauses are content of modules | No |
| Work in progress | Write, for a shared discussion; private drafts after v1 | No |

**Checked on six cases:** a clinic's receptionist registering a patient (show a page, then write); a claims handler opening the work list (show a page; claims closed to them absent or marked); a dashboard with a part shown when the salary passes a limit, opened by someone with no right to salaries (the condition judged as a free question, refused before computing — no leak); a card for approving a claim through MCP Apps (the same description; the agent sees only what it may; approving leads to the confirmation page); a monthly report issued by a manager (a preview, "issue" with commentary, the file and its fingerprint); a reaction issuing a monthly invoice (the decision, then the file; its reader as [part G](07-documents-issued.md#the-action-issue-and-its-reader) decides, D-273).

### Its doors

*(D-352)* What presentation offers to other components, written from the decided texts; no new behaviour. As the doors of the kernel, the graph, and the evaluator: logical, each with its callers. Every door answers **as a reader** — the one its caller names — since presentation reads only the structure of views from the model store and every content through the read gate, and never calls the evaluator for content — only its door 13, for the decisions to issue (D-354) ([concept and boundaries](#concept-and-boundaries), point 2).

| # | Door | Callers | Given → answered | From |
|---|---|---|---|---|
| | ***Pages*** | | | |
| 1 | **Compose a page** | The doors in (C6) only: through the API for the web shell, through a tool of the MCP server for MCP Apps ([C6, reading out](../c6-doors-in.md#reading-out), point 1). The shell reaches it only through them (I-B5) | The view's address — a view of a view module, or a part of the generated base by its model address ([D](04-generated-base.md#the-generated-base)) —, its parameters, the points of asking (*T*, *R*) as at every door for reading, and **the reader** recognised by identity (C7) — for MCP Apps, **the agent's session**, never the person alone (D-281) → **the page description** ([point 3](#concept-and-boundaries)), composed as [§2](../../2-architecture.md#main-paths), path 7, steps 3 – 5: the view chosen, every content asked of the read gate as the reader, a condition for showing judged as a free question, closed parts "closed to you", the locked signals always in it; for MCP Apps, wrapped with the shell's renderer for the isolated frame. **Its exact form is not fixed by this specification** ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification), D-347). Also the issuer's preview before issuing ([G1](07-documents-issued.md#the-action-issue-and-its-reader), point 4). A relative time among the parameters is resolved "by the door", in the organisation's time zone ([B3](02-form-of-a-view.md#pointing-and-conditions)) — *D-354:* by this door, as part of composing. *D-354:* the navigation of the frame comes with every page | §2, path 7; D-252, D-255, D-266, D-281, D-291, D-354 |
| | ***Documents issued*** | | | |
| 2 | **Issue a recorded document** | *D-354:* **not called — read from the facts**, following the pattern of the doors out: presentation reads the decisions to issue recorded, and those with no result, through the evaluator's door 13, widened to them ([C3](../c3-evaluator.md#the-evaluators-doors)) | The action "issue" recorded — the view and its version, its parameters, (*T*, *R*), the fields of prose, the recipient, the language ([G1](07-documents-issued.md#the-action-issue-and-its-reader), point 1) → its content asked of the read gate **at the position of the decision**, as a frozen rule, never cut, **as the reader of D-273** — the recipient; with none, the issuer; for a reaction with none, its responsible person; then **the file**, rendered from the same description as PDF/A by Typst ([§5](../../5-technology.md#specification), D-302), **its fingerprint**, and the renderer's version (D-309); or **"not issued"**, naming the parts closed, never their values (D-298). *D-354:* the content asked through the read gate's door 12; **presentation stores the file through the kernel's door 7 and submits the fact of result through the write gate** | §2, path 8; D-252, D-272, D-273, D-291, D-298, D-302, D-309, D-354 |
| 3 | **Produce a document again** | *D-354:* the doors in (C6), at a person's request | An issue recorded → its file rendered again from the action's parts: **the same content exactly, the pixels not promised**; a fault of the system fixed since (D-234) shown. The version of its view stays in the store while it is referred to ([E](05-composition-and-life-cycle.md#composition-and-life-cycle), point 5) | D-269, D-272, D-309, D-354 |
| | ***Modules*** | | | |
| 4 | **Render a view's examples** | The Studio's preview, in the shell ([E](05-composition-and-life-cycle.md#composition-and-life-cycle), point 6); an agent building a view, in its session through MCP Apps ([I](09-channels.md#channels), point 5) — *D-354:* through the doors in, for the Studio and for MCP Apps | A view and one of its examples `shows` → the page description of **the same example**, composed through "show a page" over its example kernel — its facts, `reader`, `read_at`, and parameters `with` ([B5](02-form-of-a-view.md#the-written-form-and-its-proof)): the visual layer, for people to look at; **shown before freezing, never required**. *D-354:* the example kernel made by the module lifecycle's door "the birth of a kernel" (D-353) | D-257, D-269, D-281, D-354 |
| 5 | **Check a view's examples `shows`** | C10: at installing, stage 3 of the freeze gate (D-268); at freezing, stage 5 runs every example of a module ([C10](../c10-module-lifecycle.md#freezing)). *D-354:* **called by the module lifecycle's runner of examples**; the evaluator's door 6 runs only examples that compute, accept, and reject | A view, its example `shows`, a module set → each expectation met or not: the rows; each part shown, not shown, shown for which rows, closed with its reason, or not computable; the first values of a form — never a computed value ([the format](../c2-model-store/12-module-text-format.md#the-example-of-a-view-shows)). A break is refused by C10, naming the view and the part ([E](05-composition-and-life-cycle.md#composition-and-life-cycle), point 2) | D-257, D-268, D-269, D-354 |

**Not doors of presentation:**

- **The door pushing "this page changed"** is the doors in's (D-279); what tells them that a page changed is not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification), D-354).
- **Writing from a page** is path 1; an approval is a link to identity's confirmation page (D-173). Preferences are recorded by kinds of action through the write gate (D-270, D-271), and read through the read gate.
- **Identity's pages** — login, "allow this application or agent", the confirmation page — are identity's own, what they show released by the read gate ([C7](../c7-identity.md#a-persons-own-door), D-173); presentation composes none.
- **The checks of installation of a view** (`view.3`, `view.4`, `view.7`, `view.8`, `view.10`, `view.11`, `view_extension.1` – `view_extension.3`) are the compiler's ([the format](../c2-model-store/12-module-text-format.md#the-checks-of-the-format)).
- **Fetching the file of a document issued** is the doors in's fetching a file, through the read gate ([C12](../c12-read-gate.md#its-doors), door 3).

*For building* — the build sheet of presentation, when each door is first built, the prototype, and the matters left to implementation: [C13 — for building](../../../implementation/components/c13-presentation.md).
