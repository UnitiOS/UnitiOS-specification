# C14 — Web shell

*In short:* the web shell **shows pages to people in the browser**, served by the core, and reaches the system **only through the doors, as any client does** (I-B5). It renders **the page description** that C13 composes — the one contract between them, never omitting a locked signal — and its renderer goes with the page into MCP Apps (D-252). It holds **the design system** — the closed vocabulary of components and the locked style, WCAG 2.2 AA, every pattern usable in a phone's browser (D-282, D-283) — applies a person's preferences of accessibility, and keeps only a form's input not yet sent; it holds no logic, judges nothing, and confirms no act of will, which is identity's page. It is built in TypeScript and React, with React Aria (D-301). Its place: [§2 Components](../2-architecture.md#components) (D-250); its partner on the server: [C13 Presentation](c13-presentation/README.md).

## Specification

Duties of the web shell decided in other files: [§1 The shell](../1-scope.md#the-shell) (D-246), [§2 Presentation](../2-architecture.md#presentation) (D-249), [§2 Components](../2-architecture.md#components) (D-250).

| The web shell does | It does not (whose it is) |
|---|---|
| Shows the pages that C13 composes, in the browser, served by the core: renders **the page description**, the one contract with C13, never omitting a locked signal (D-252); for MCP Apps, its renderer goes with the page inside the isolated frame (D-252), the content there read as the agent's session (D-281, [C13](c13-presentation/09-channels.md#channels)) | Compose a view, generate the base, choose the view, or produce a document issued (C13) |
| Holds the vocabulary of components and the locked style — the design system; applies a person's preferences of accessibility — facts marked personal, read through the doors (D-271, [C13](c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)); keeps a form's input not yet sent — not testimony (D-252) | Hold meaning beyond the page descriptions it receives; hold logic; compute, or judge what may be read (C3, C12) |
| Reaches the system only through the doors, as any client does | Confirm an act of will — that is identity's own page (C7, D-173) |

**The design system** (D-282, D-283; [C13, the design system](c13-presentation/10-design-system.md#the-design-system)): the vocabulary of v1 and how each component behaves, the locked signals, the patterns of interaction, **WCAG 2.2 AA**, every pattern usable in a phone's browser.

**Its technology in the browser** (D-301; [§5](../5-technology.md#specification)): TypeScript and React, with React Aria.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | No doors to other components stated. **To people:** the pages of the shell in the browser — the surfaces of v1 in [§1](../1-scope.md#the-shell) (D-246), signing in excepted, which is identity's pages, served apart ([C7](c7-identity.md#a-persons-own-door), D-173). **To MCP Apps:** its renderer, carried with the page description inside the isolated frame (D-252, D-281) |
| **Doors it uses** | **Only the doors in (C6), as any client** (I-B5), never server code ([§6](../6-implementation.md#component-manifests), D-323); **an OAuth client like any other** of identity's door 7, registered as a person's own application from birth ([C7](c7-identity.md#who-comes), points 6 and 9; [C7 doors](c7-identity.md#its-doors); D-279, D-343). Through them: **a request for a page** — the view's address, its parameters, (*T*, *R*) — through the API, to presentation's door 1 ([§2](../2-architecture.md#main-paths), path 7; [C6](c6-doors-in.md#closing), D-291; [C13](c13-presentation/01-concept.md#its-doors)); **writing** — a form sends an action by the path of writing ([C13](c13-presentation/01-concept.md#two-paths)); **"check only" while typing** (D-98, D-279); **the door that pushes "this page changed"**, after which the shell asks again through the doors of reading — notices in the frame refreshed by it ([C13 meeting the gates](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279; [channels](c13-presentation/09-channels.md#channels), D-281); **a person's preferences of accessibility**, read through the doors (D-271), not applied in MCP Apps (D-309). **Approvals:** a link to identity's confirmation page (D-173) — identity's doors 11 and 12 ([C7](c7-identity.md#its-doors)) |
| **What it keeps** | **A form's input not yet sent** — not testimony (D-252). Its token in the browser, held as its security policy sets ([C7](c7-identity.md#who-comes), point 9; [§5](../5-technology.md#closing-of-the-technology-section), D-309); the exact way not stated. Preferences of accessibility are not its own: facts in the kernel; before a person signs in, the browser's own setting holds (D-271) |
| **Kinds of action or forms it owns** | Kinds of action: none stated. **The design system** — the closed vocabulary of components and the locked style (D-250, D-282); the locked signals, versioned with the shell ([C13](c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals), D-270). **The page description**, the contract with C13, versioned with the shell (D-252); its exact form not stated |
| **Codes of refusal** | None of its own in [§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes). It receives the codes of the doors it calls, as any client; a refusal of an action names the part at fault, so a form marks the field (D-279) |
| **Stages** ([§6](../6-implementation.md#stages)) | A layer of every stage, built only as far as its capability needs (D-320). **0** — the tool for the browser's libraries and the waiting period before a new version of a library ([§6 notes](../6-implementation.md#notes), D-304, D-309); **1** — the shell with the generated base ([C13 part D](c13-presentation/04-generated-base.md)), and the details of interaction and the visual design from then in every stage; **7** — the design system in full, MCP Apps (D-322) |
| **Tests** | The cases of [C13, the design system](c13-presentation/10-design-system.md#the-design-system); the prototype in [`test/`](../../test/README.md), judged by the system's owner by looking (D-282); stage 1 done when a person records and reads in the shell; stage 7, criteria 9 and 10 — the organisation's work done through the shell ([§6](../6-implementation.md#stages)); the checker in CI refuses the shell using server code, or a server address other than the doors ([§6](../6-implementation.md#component-manifests), D-325); the audit of the browser's libraries at every build (D-304). How WCAG 2.2 AA is tested: not stated |

## Open

No open question. The visual design and the details of interaction are decided at implementation, from a prototype judged by the system's owner by looking, from stage 1 ([§6, its list](../6-implementation.md#notes)).

## Notes

No notes.
