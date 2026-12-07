# C13 — Presentation

*Component file, started 6 Dec 2026. Its place in the system: [§2 Components](../../2-architecture.md#components) (D-250) — **gives meaning its form for people**: composes a view for one reader at (*T*, *R*) from the generated base, view modules, and preferences, and produces documents issued and views for MCP Apps. Its partner in the browser: [C14 Web shell](../c14-web-shell.md). The scope of v1: [§1 The shell](../../1-scope.md#the-shell) (D-246) and [§1 Documents](../../1-scope.md#documents) (D-248); the layer as a whole: [§2 Presentation](../../2-architecture.md#presentation) (D-249).*

**Step 5 of the [order of work](../../../README.md)** is discussed here: the full design of the new components, **with the shell, presentation, and documents**, and the widening they ask of the components already closed ([§2 Widening to come](../../2-architecture.md#widening-to-come)).

## Contents

The specification of the component, one file per part, in reading order; a part file is added when its part is decided ([`CLAUDE.md`](../../../CLAUDE.md) §5). What a part decides for another component is written in that component's file, marked as widening.

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Concept and boundaries](01-concept.md#concept-and-boundaries); [Two paths](01-concept.md#two-paths); [The four roles of a document as mechanisms](01-concept.md#the-four-roles-of-a-document-as-mechanisms) |
| [`02-form-of-a-view.md`](02-form-of-a-view.md) | [The inventory](02-form-of-a-view.md#the-inventory) |

## Open

### Discussion plan

Agreed by Fareza on 6 Dec 2026. One part at a time, closed with a clear list of decisions and recorded once approved; every proposal checked against the standard and earlier decisions, facts and assumptions marked; from first principles, tested on cases from several domains ([`CLAUDE.md`](../../../CLAUDE.md) §8); a consistency check at the end of each part.

**Brakes on scale:** the scope of v1 is fixed by the tables of [§1 The shell](../../1-scope.md#the-shell) and [§1 Documents](../../1-scope.md#documents). A surface beyond the nine, a page pattern beyond the list of part B, or a behaviour beyond those tables is **named openly as widening** and needs Fareza's approval. Components already closed are widened only in part H, or in a part whose row below names them.

**Where things are recorded:** this component's parts in part files of this folder; [C14](../c14-web-shell.md) in its own file; **the new forms** — a view, a clause, formatted text, a rule's pointer to its clause — in [the module text format](../c2-model-store/12-module-text-format.md), as the system's other forms are; **the widening** in the files of the components widened.

| Part | Main question | Touches |
|---|---|---|
| **A. Concept and boundaries** | **Decided (D-252)**; see [concept](01-concept.md). Before: what C13 owns and what C14 owns; the path of one page — the shell → the doors → C13 → the read gate → the evaluator; two new paths, "show a page" and "issue a document", and their place among [the main paths](../../2-architecture.md#main-paths); the four roles of a document as mechanisms | C13, C14; §2 |
| **B. The form of a view** — **the heart** | **B1 decided (D-253)**, see [the inventory](02-form-of-a-view.md#the-inventory); B2 – B5 open. The closed list of page patterns — list, detail, form, board, calendar, timeline, dashboard, flow of steps, document; regions; pointing by address; a condition for showing as a free question; the addresses of a view's parts; examples; the compiler's checks; draft operations. **In five steps** (agreed 7 Dec 2026): **B1** the inventory — what a view must say and must not, from the nine surfaces and the cases; the holes handed to B2 – B5; **B2** page patterns and their regions — for each, what can be arranged and what is locked; **B3** pointing and conditions — properties, computed values, readings, kinds of action, work lists, fixed text; moving between views with parameters; a condition for showing and what it may read; labels and language; **B4** the addresses of a view's parts and extending — the operations allowed, copying, the lesson of Odoo; **B5** the written form and its proof — one example per pattern, numbered checks, draft operations, a consistency check. **An example of a view has two layers from one source** (agreed): **meaning** — "with these facts and this reader, the region *open claims* holds c1 and c2, the cell *salary* is closed to you, the part *VIP* is not shown" — **the proof checked by the machine**, independent of the vocabulary of part J; and **visual** — the same example rendered by the path "show a page" over its example kernel, **for people to look at**, in an agent's session and in the shell. **Shown before freezing, never required:** the system cannot prove that someone looked, and the meaning keeps the results right. **Not here:** formatted text (C); the shape of the page description (J); generating the patterns (D); the Studio's preview (E); delivery to an agent's session (I). **Cases:** the ten of the interface and three of documents — the policy, the monthly report, the letter rejecting a claim | C2 (the module text format) |
| **C. Text of meaning and formatted text** | The form of a clause — a stable address, its number a label, order, parent; a rule's pointer to its clause; the closed list of formatted text, how it is kept and redacted; texts from outside as modules of their own; review when a clause changes; import through the Studio | C2, C1, C10 |
| **D. The generated base** | How each page pattern is generated from the model — a concept into a list and a detail, a kind of action into a form, a reading into a table, a work list into things to handle; default order and labels | C13 |
| **E. Composition and life cycle** | View modules using logic modules; navigation by the application; extending and copying; judged at installation (gap 3 of the interface); orphaned preferences; removal; the preview in the Studio — **the rendered examples of a view** (part B), the Studio's own views a view module of the birth package; **the door to fetch a module package from its home** (D-247) | C10 |
| **F. Preferences and locked signals** | Preferences as facts — their kinds of action and read rules; the list of locked signals; the parameter of brand and its test of contrast; preferences of accessibility; the stale-text signal | C13, C1 |
| **G. Evidence and documents issued** | **Who the reader is at issue** — the issuer, or a recipient as in effect out; for a reaction, who (handed by D-252); a pointer to a place in a file; a document's text searchable; the path from a document to facts as a named form; the action "issue" — freezing, fingerprint, producing again, fields of prose, the record of releases; discussion as facts. **A question:** a concept "a comment on any entity" in a base module, or in Community OS only? | C4, C12 |
| **H. Meeting the gates** — widening | A refusal pointing to its part (gap 1); approving several with one confirmation (gap 2); the official shell a person's own application (gap 4); "check only" while typing; a door that pushes changes to the shell (gap 5) | C4, C7, C6, [§4](../../4-cross-cutting.md) |
| **I. Channels** | The web shell served by the core; MCP Apps — the same view, **the rendered examples of a view in an agent's session while it builds** (part B), the rule of confirmation, what the agent may see; the reader's language; notices; targets of speed for a view | C6, [§6](../../6-implementation.md) |
| **J. The design system and patterns of interaction** | The vocabulary of components of v1 and how each behaves; how the locked signals show; patterns for the two times, proposals, and the explanation of a number; forms that put the keyboard first; the level of accessibility (for example a WCAG level). **Behaviour only:** the visual design is made apart and approved by Fareza by looking, before implementation | C14 |
| **Closing** | A sketch of what comes after v1 — private drafts, writing together, search by meaning, sending files — so that v1 does not block it; **a blind paper test by a fresh session** on the cases already approved — the ten of the interface and the ten of documents, cut to about twelve if too many; a consistency check; the new forms entered in the module text format with their examples; candidates for [`standard-findings.md`](../../../standard-findings.md); the rest of the explorations' files removed | All |

**Why this order:** A is the ground of every part; B comes before D and E, which rest on the form of a view; C follows B, since the pattern "a document" needs formatted text; H gathers the widening of closed components so that each is **opened once**; J comes last, resting on every other part.

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| v1 has its own shell, a client of the same doors; its users, what v1 holds and what comes later; views through MCP Apps a required capability; no conversation with an agent inside it | [§1 The shell](../../1-scope.md#the-shell) (D-246); I-B5 in [§2](../../2-architecture.md#principles-and-invariants) |
| One layer, two outputs; views in modules over a generated base; no logic in a view; a condition for showing a free question; closed page patterns, free arrangement inside; styling locked, two exceptions; a closed vocabulary growing centrally; the same life cycle as a logic module; navigation by the application; extending by addresses or copying; preferences as facts at two levels; locked signals; the page pattern "a document", prose a field of "issue", the frozen file the legal copy | [§2 Presentation](../../2-architecture.md#presentation) (D-249) |
| Documents: four roles; slow in the graph, fast in the kernel; what v1 holds | [§1 Documents](../../1-scope.md#documents) (D-248) |
| C13's content comes released by the read gate, never from the evaluator directly | [§2 Components](../../2-architecture.md#components) (D-250); D-107 |
| The confirmation of will happens only on identity's own page, never inside a client | [C7](../c7-identity.md#a-persons-own-door) (D-173) |
| A question may have several points of asking; a free question is judged for its reader | [C3](../c3-evaluator.md) (D-101); [C6](../c6-doors-in.md) (D-195) |
| The application assembles only what changes no computed result | [C2 base modules](../c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-87) |
| The record of releases of personal values | [C12](../c12-read-gate.md) (D-179); [§4](../../4-cross-cutting.md) (D-228) |
| The system's forms tested to the same bar as the standard's | [§6](../../6-implementation.md#testing) (D-132) |
