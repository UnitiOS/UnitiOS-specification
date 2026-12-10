# C14 — Web shell

*In short:* the web shell **shows pages to people in the browser**, served by the core, and reaches the system **only through the doors, as any client does** (I-B5). It renders **the page description** that C13 composes — the one contract between them, never omitting a locked signal — and its renderer goes with the page into MCP Apps (D-252). It holds **the design system** — the closed vocabulary of components and the locked style, WCAG 2.2 AA, every pattern usable in a phone's browser (D-282, D-283) — applies a person's preferences of accessibility, and keeps only a form's input not yet sent; it holds no logic, judges nothing, and confirms no act of will, which is identity's page. Its place: [§2 Components](../2-architecture.md#components) (D-250); its partner on the server: [C13 Presentation](c13-presentation/README.md).

## Specification

Duties of the web shell decided in other files: [§1 The shell](../1-scope.md#the-shell) (D-246), [§2 Presentation](../2-architecture.md#presentation) (D-249), [§2 Components](../2-architecture.md#components) (D-250).

| The web shell does | It does not (whose it is) |
|---|---|
| Shows the pages that C13 composes, in the browser, served by the core: renders **the page description**, the one contract with C13, never omitting a locked signal (D-252); for MCP Apps, its renderer goes with the page inside the isolated frame (D-252), the content there read as the agent's session (D-281, [C13](c13-presentation/09-channels.md#channels)) | Compose a view, generate the base, choose the view, or produce a document issued (C13) |
| Holds the vocabulary of components and the locked style — the design system; applies a person's preferences of accessibility — facts marked personal, read through the doors (D-271, [C13](c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)) — *D-368:* read apart from the page description, as the person's own reading through the doors in and the read gate's door 1, once per session, so they are never applied in MCP Apps (D-309); keeps a form's input not yet sent — not testimony (D-252) | Hold meaning beyond the page descriptions it receives; hold logic; compute, or judge what may be read (C3, C12) |
| Reaches the system only through the doors, as any client does | Confirm an act of will — that is identity's own page (C7, D-173) |

**The design system** (D-282, D-283; [C13, the design system](c13-presentation/10-design-system.md#the-design-system)): the vocabulary of v1 and how each component behaves, the locked signals, the patterns of interaction, **WCAG 2.2 AA**, every pattern usable in a phone's browser.

**Its technology in the browser** is inner technology, in [the implementation guide](../../implementation/1-technology.md#the-web-shells-technology) (D-301, D-370).

*For building* — the shell's build sheet, its technology in the browser, when each part is built, and its tests: [C14 — for building](../../implementation/components/c14-web-shell.md).

## Open

No open question. The visual design and the details of interaction are not fixed by this specification ([§6](../6-targets-and-conformance.md#not-fixed-by-this-specification)).

## Notes

No notes.
