# C13 — Presentation — for building

*In short:* how presentation ([C13 — Presentation](../../spec/3-components/c13-presentation/README.md)) is built: the build sheet, what each stage builds of it, when each door is first built, the prototype judged by looking, and the matters left to implementation. What presentation does and promises — its doors among them — is in [its folder](../../spec/3-components/c13-presentation/README.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Five doors — compose a page; issue a recorded document, not called but read from the facts; produce a document again; render a view's examples; check a view's examples `shows` — to the doors in, the module lifecycle, the Studio, and agents: [its doors](../../spec/3-components/c13-presentation/01-concept.md#its-doors) (D-352) |
| **Doors it uses** | **The graph (C2)**, door 48: the structure of every view of a set ([C2 doors](../../spec/3-components/c2-model-store/03-doors.md#doors)). **The read gate (C12)**, doors 1, 3, 12, 14: every content of a page, a file in a page, the content of a document issued, and the record of releases for the recipients of a document ([C12](../../spec/3-components/c12-read-gate.md#its-doors); [G3](../../spec/3-components/c13-presentation/07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts), point 5). **Identity (C7):** the reader, recognised by it and named by the doors in ([door 1](../../spec/3-components/c13-presentation/01-concept.md#its-doors)). *D-354:* **the evaluator (C3)**, door 13: the decisions to issue recorded, and those with no result ([C3](../../spec/3-components/c3-evaluator.md#the-evaluators-doors)); **the kernel (C1)**, door 7: the file of a document issued stored ([C1 doors](../../spec/3-components/c1-kernel/04-doors.md#doors)); **the write gate (C4):** the fact of result submitted. **The module lifecycle (C10):** its door "the birth of a kernel" makes the example kernel a view's examples are rendered over (door 4, D-353) |
| **What it keeps** | Nothing stated of its own. The generated base is computed, never stored (D-266); preferences, the brand's settings, the action "issue" and its result are facts in the kernel, recorded through the write gate (D-270, D-272); the file of a document issued is stored through the kernel's door 7 (D-354); a version of a view stays in the module store while it is referred to ([E](../../spec/3-components/c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle), point 5) |
| **Kinds of action or forms it owns** | **Forms**, written in [the module text format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-forms-of-presentation) (D-287): `view` and `view_extension`, the example `shows` (D-257); formatted text — a tree in the graph, the mark `formatted` in the kernel (D-259); `clause` (D-260); the pointer `clauses` and `cites` (D-262, D-264); a concept's `title` (D-289). **The page description** — declarative, in the closed vocabulary, versioned with the shell ([point 3](../../spec/3-components/c13-presentation/01-concept.md#concept-and-boundaries)); its exact form decided at implementation ([§6, the list](../2-stages.md#matters-decided-at-implementation), D-347). **The rules of the generated base**, the system's own, versioned with the release (D-266). **The closed list of locked signals** (D-270, point 6). **In the configuration layer:** the base module "Presentation" — the concept of a preference, the kinds of action hide, order, pin, clear a preference, and set a preference of accessibility, the settings of brand (D-270, D-271, D-291); in the base module Documents, the kind of action "issue" (D-272) and the entity "document" with its pointer to a place (D-274, D-275, D-290) |
| **Codes of refusal** | None of its own in [§4, the catalogue of codes](../../spec/4-cross-cutting.md#the-catalogue-of-codes). A part closed or not computable shows as a locked signal, "closed to you" or "cannot be computed" ([B3](../../spec/3-components/c13-presentation/02-form-of-a-view.md#pointing-and-conditions)); a refusal of the write gate names its part (D-279). The result "not issued", naming the parts closed (D-298), and a view's break refused at installation by the module lifecycle, naming the view and the part (D-269): their codes not stated |
| **Stages** ([§6](../2-stages.md#stages)) | **1** — the shell with the generated base (door 1), the heuristics of the generated base and the exact form of the page description ([§6, the list](../2-stages.md#matters-decided-at-implementation)); **5** — what the Studio's own views need of view modules, doors 4 and 5 for them (D-354); **7** — view modules and extensions, formatted text, clauses and pointers, documents issued as PDF/A (doors 2, 3), evidence, preferences and locked signals, the design system in full, MCP Apps; the record of releases read by presentation from 7 (D-355); **8** — the targets of speed for a view measured ([§6, the list](../2-stages.md#matters-decided-at-implementation)); per door: [its doors](../../spec/3-components/c13-presentation/01-concept.md#its-doors) |
| **Tests** | The cases of every part of [presentation](../../spec/3-components/c13-presentation/README.md); the examples `shows` of every view, run through door 5 ([B5](../../spec/3-components/c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof)), and `cites` on examples `compute` ([C5](../../spec/3-components/c13-presentation/03-text.md#import-and-proof)); one example per page pattern in [the module text format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-forms-of-presentation) (D-287); the prototype in [`test/`](../../test/README.md), judged by the system's owner by looking ([J](../../spec/3-components/c13-presentation/10-design-system.md#the-design-system), point 9); stage 7's criteria 9 and 10 — the organisation's work done through the shell, a document issued and produced again exactly ([§6](../2-stages.md#stages)). A folder of view documents in [the system's conformance suite](../../spec/conformance/README.md): not stated |

## When each door is first built

From [its doors](../../spec/3-components/c13-presentation/01-concept.md#its-doors) (D-352); each stage as in [stages](../2-stages.md#stages).

| # | Door | First built in stage |
|---|---|---|
|  | ***Pages*** |  |
| 1 | **Compose a page** | **1** — the shell with the generated base; **7** — view modules and extensions, MCP Apps ([§6](../2-stages.md#stages)) |
|  | ***Documents issued*** |  |
| 2 | **Issue a recorded document** | **7** |
| 3 | **Produce a document again** | **7** — "a document issued and produced again exactly" |
|  | ***Modules*** |  |
| 4 | **Render a view's examples** | *D-354:* **5** for the Studio's own views; the rest of view modules, **7** |
| 5 | **Check a view's examples `shows`** | *D-354:* **5**; view modules in stage 7 |

## By stage

- *From [G3](../../spec/3-components/c13-presentation/07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts), point 5:* the recipients of a document are read from the record of releases from stage 7 (D-355).
- The stages of the freeze gate named in [C — import and proof](../../spec/3-components/c13-presentation/03-text.md#import-and-proof), [E](../../spec/3-components/c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle), and door 5 are behaviour, not stages of building.

## Other notes for building

Each matter below is decided at implementation, with its evidence and stage in [its list](../2-stages.md#matters-decided-at-implementation).

- *From [concept](../../spec/3-components/c13-presentation/01-concept.md#its-doors), door 1:* the exact form of the page description (D-347).
- *From [concept](../../spec/3-components/c13-presentation/01-concept.md#its-doors), not doors of presentation:* what tells the doors in that a page changed (D-354).
- *From [C — formatted text](../../spec/3-components/c13-presentation/03-text.md#formatted-text):* the exact grammar of the writing of formatted text; the number of the one limit of size for every value of text.
- *From [C — import and proof](../../spec/3-components/c13-presentation/03-text.md#import-and-proof), point 1:* how a file is split into clauses — a heuristic, decided at implementation.
- *From [D — the generated base](../../spec/3-components/c13-presentation/04-generated-base.md#the-generated-base), point 8:* heuristics at implementation — order, the columns shown, what goes in the head; decided at implementation, with a prototype.
- *From [G2 — evidence](../../spec/3-components/c13-presentation/07-documents-issued.md#evidence), point 4:* the one limit of size for text must fit a document's text.
- *From [H — meeting the gates](../../spec/3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates):* the limit of rate of "check only" while typing (point 3), a number at implementation; the limit of size for every value of text (point 5); the most items per list in one confirmation, a number at implementation.
- *From [I — channels](../../spec/3-components/c13-presentation/09-channels.md#channels), point 9:* targets of speed for a view measured at implementation — decided at implementation, with a measure.
- *From [J — the design system](../../spec/3-components/c13-presentation/10-design-system.md#the-design-system), point 8:* the shortcuts are set by the prototype.
- *From [J — the design system](../../spec/3-components/c13-presentation/10-design-system.md#the-design-system), point 9:* **The prototype in [`test/`](../../test/README.md):** sample pages of the nine patterns, the locked signals, and forms, judged by the system's owner by looking — a short check (D-03); its visual decisions recorded through [change control](../3-testing.md#change-control) — decided at implementation, with a prototype.
