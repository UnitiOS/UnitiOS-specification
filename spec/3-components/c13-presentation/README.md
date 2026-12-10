# C13 — Presentation

*In short:* presentation **gives meaning its form for people**: it composes a page for one reader at (*T*, *R*) from the generated base, view modules, and preferences, asking every content of the read gate as that reader, and issues documents as frozen files whose recorded fingerprint makes them the legal copy (D-250, D-252). A view says its page pattern, points to its content by address, and holds at most one formula, a condition for showing; every module is usable through the generated base, and views are extended by named parts and closed operations, checked at installation (D-253 – D-257, D-266 – D-269). Text of meaning lives in clauses that rules point to, formatted text in one closed model, and one page description serves the web shell, MCP Apps, and documents issued (D-258 – D-265, D-281). Its place: [§2 Components](../../2-architecture.md#components) (D-250); the layer as a whole: [§2 Presentation](../../2-architecture.md#presentation) (D-249); the scope of v1: [§1 The shell](../../1-scope.md#the-shell) (D-246) and [§1 Documents](../../1-scope.md#documents) (D-248); its partner in the browser: [C14 Web shell](../c14-web-shell.md); its build sheet: [concept](01-concept.md#build-sheet).

## Contents

The specification of the component, one file per part, in reading order. What a part decides for another component is written in that component's file; the new forms are in [the module text format](../c2-model-store/12-module-text-format.md#the-forms-of-presentation).

| Part | File | Sections |
|---|---|---|
| A | [`01-concept.md`](01-concept.md) | [Concept and boundaries](01-concept.md#concept-and-boundaries); [Two paths](01-concept.md#two-paths); [The four roles of a document as mechanisms](01-concept.md#the-four-roles-of-a-document-as-mechanisms); [Build sheet](01-concept.md#build-sheet), with [its doors](01-concept.md#its-doors) |
| B | [`02-form-of-a-view.md`](02-form-of-a-view.md) | [The inventory](02-form-of-a-view.md#the-inventory); [Page patterns and their regions](02-form-of-a-view.md#page-patterns-and-their-regions); [Pointing and conditions](02-form-of-a-view.md#pointing-and-conditions); [Addresses of parts and extending](02-form-of-a-view.md#addresses-of-parts-and-extending); [The written form and its proof](02-form-of-a-view.md#the-written-form-and-its-proof) |
| C | [`03-text.md`](03-text.md) | [The inventory](03-text.md#the-inventory); [Formatted text](03-text.md#formatted-text); [The clause](03-text.md#the-clause); [A rule and its clause](03-text.md#a-rule-and-its-clause); [Import and proof](03-text.md#import-and-proof) |
| D | [`04-generated-base.md`](04-generated-base.md) | [The generated base](04-generated-base.md#the-generated-base) |
| E | [`05-composition-and-life-cycle.md`](05-composition-and-life-cycle.md) | [Composition and life cycle](05-composition-and-life-cycle.md#composition-and-life-cycle) |
| F | [`06-preferences-and-signals.md`](06-preferences-and-signals.md) | [Preferences and locked signals](06-preferences-and-signals.md#preferences-and-locked-signals) |
| G | [`07-documents-issued.md`](07-documents-issued.md) | [The action "issue" and its reader](07-documents-issued.md#the-action-issue-and-its-reader); [Evidence](07-documents-issued.md#evidence); [Erasing within a document issued, and discussion as facts](07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts) |
| H | [`08-meeting-the-gates.md`](08-meeting-the-gates.md) | [Meeting the gates](08-meeting-the-gates.md#meeting-the-gates) |
| I | [`09-channels.md`](09-channels.md) | [Channels](09-channels.md#channels) |
| J | [`10-design-system.md`](10-design-system.md) | [The design system](10-design-system.md#the-design-system) |
| After v1 | [`11-after-v1.md`](11-after-v1.md) | [After v1 — the sketch, and what v1 guards now](11-after-v1.md#after-v1--the-sketch-and-what-v1-guards-now) |

**The closing** *(D-287 – D-291)*. Closed in four steps: the sketch after v1 and the guards that bind v1 now (D-284 – D-286, [after v1](11-after-v1.md#after-v1--the-sketch-and-what-v1-guards-now)); the new forms entered in [the module text format](../c2-model-store/12-module-text-format.md#the-forms-of-presentation), with one example per page pattern and the candidates for the standard CF-56 – CF-58 (D-287); a consistency check (D-288); and a blind paper test of twelve cases from the interface and from documents, traced by a fresh session ([the appendix](../../../appendix/presentation-blind-test.md)) — eleven as expected, one premise wrong: a new version cannot remove a property. The gaps it found are decided in the parts above, marked D-289 – D-291.

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of presentation were decided outside this folder. Not new decisions.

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
