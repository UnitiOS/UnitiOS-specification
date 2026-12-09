# C14 — Web shell

*Component file, started 6 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-250) — **shows pages to people in the browser**, through the doors only (I-B5). Its partner on the server: [C13 Presentation](c13-presentation/README.md).*

## Specification

What is decided of the web shell stays where it was decided — [§1 The shell](../1-scope.md#the-shell) (D-246), [§2 Presentation](../2-architecture.md#presentation) (D-249), [§2 Components](../2-architecture.md#components) (D-250) — until its part of the discussion plan takes it up.

| The web shell does | It does not (whose it is) |
|---|---|
| Shows the pages that C13 composes, in the browser, served by the core — *D-252:* renders **the page description**, the one contract with C13, never omitting a locked signal; for MCP Apps, its renderer goes with the page inside the isolated frame — *D-281:* the content there read as the agent's session ([C13](c13-presentation/09-channels.md#channels)) | Compose a view, generate the base, choose the view, or produce a document issued (C13) |
| Holds the vocabulary of components and the locked style — the design system; applies a person's preferences of accessibility — *D-271:* facts marked personal, read through the doors ([C13](c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)); keeps a form's input not yet sent — not testimony (D-252) | Hold meaning beyond the page descriptions it receives; hold logic; compute, or judge what may be read (C3, C12) |
| Reaches the system only through the doors, as any client does | Confirm an act of will — that is identity's own page (C7, D-173) |

## Open

**Its design is part J of [C13's discussion plan](c13-presentation/README.md#discussion-plan)** — *decided by D-282 and D-283* ([the design system](c13-presentation/10-design-system.md#the-design-system)): the vocabulary of v1 and how each component behaves, the locked signals, the patterns of interaction, **WCAG 2.2 AA**, every pattern usable in a phone's browser. **Still open:** the visual design and the details of interaction, made through a prototype in [`test/`](../../test/README.md) and approved by Fareza by looking, before implementation. Its technology in the browser: [§5](../5-technology.md#specification), step 6 of the order of work — *decided by D-301:* TypeScript and React, with React Aria.

## Notes

- From prior work surveyed on 6 Dec 2026: the catalogue of components as the boundary of security and quality (A2UI); the author owns the content, the host the look (Adaptive Cards).
