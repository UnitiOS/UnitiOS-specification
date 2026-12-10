# C13 — Presentation: channels

*In short:* one page description reaches every channel — the web shell, MCP Apps in an agent's session, a document issued — with no rule that differs by channel; in MCP Apps content is read as the agent's session and no approval happens inside the frame, and a label missing in the reader's language shows in another, marked.

## Specification

### Channels

*(D-281)* Root question: **how does one view reach a person through every channel — the web shell, MCP Apps in an agent's session, a document issued — with no rule that differs by channel?**

**What follows** — *D-281, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **The web shell served by the core, through the same doors** | D-246; I-B5 |
| 2 | **MCP Apps carry the same page description**, the shell's renderer with it inside the isolated frame | [Concept](01-concept.md#concept-and-boundaries), point 3 (D-252) |
| 3 | **Content in MCP Apps is read as the agent's session** — the person's rights narrowed by the agent's workflow —, **never as the person alone**, since whatever shows in an agent's host may enter the model's context. *Stated openly:* a person opening their data through an agent may see locked what the shell shows open — convenience given up on purpose, as for agents before. *D-309:* our renderer keeps WCAG 2.2 AA there, the frame is the host's, a person's preferences of accessibility not applied; under a strict content security policy ([§5](../../5-technology.md#closing-of-the-technology-section)) | D-25: agents read with the narrowest rights, and what may enter an agent's context; D-26; D-83 |
| 4 | **An approval never happens inside an agent's frame:** a card for approving in MCP Apps holds only a link to identity's confirmation page | D-26; D-173 |
| 5 | **The preview while an agent builds a view:** its examples rendered in the agent's session through MCP Apps — door 4 of [its doors](01-concept.md#its-doors) | [B5](02-form-of-a-view.md#the-written-form-and-its-proof) (D-257) |
| 6 | **The reader's language** in the order that exists — the person's choice, the organisation's language, English. **A label or text missing in it shows in a language it has, that language marked**, never empty in silence. A document issued in the language its action "issue" names, by the same rule | [§4](../../4-cross-cutting.md) (D-225); [G1](07-documents-issued.md#the-action-issue-and-its-reader) (D-272) |
| 7 | **Notices in the frame** — the system's notices and the count of things to handle — refreshed through the door pushing "changed" | [H](08-meeting-the-gates.md#meeting-the-gates) (D-279) |
| 8 | **A personal value shown through any channel** is written in the record of releases, MCP Apps included | [C12](../c12-read-gate.md) (D-179) |
| 9 | **Targets of speed for a view measured at implementation** — in the list of [§6](../../6-implementation.md#notes) | Decided at implementation, with a measure |

**Checked against the cases:**

| Case | Result |
|---|---|
| A claims handler opens the list of claims through Claude | ✓ The same view; what lies outside the agent's rights locked |
| A card "approve the claim" in Claude | ✓ A link to the confirmation page with a passkey |
| A community module's labels only in English, read by a person choosing Indonesian | ✓ Shown in English, the language marked |
| An agent makes a board for claims | ✓ Its examples rendered in the agent's session |
| A letter to a customer in English | ✓ The language named by the action "issue" |
