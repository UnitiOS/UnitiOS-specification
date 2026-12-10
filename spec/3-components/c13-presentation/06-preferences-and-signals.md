# C13 — Presentation: preferences and locked signals

*In short:* preferences are facts in a base module "Presentation" — hide, order, pin — the person's over the organisation's, a default never an enforcement; the locked signals are a closed list always in the page, the brand a logo and one accent colour checked for contrast, and preferences of accessibility facts marked personal, readable only by the person.

## Specification

### Preferences and locked signals

*(D-270, D-271)* Root question: **how do a person and their organisation shape what they see — with no logic, and never hiding what is true?**

**What follows** — *D-270:*

| # | Decision | From |
|---|---|---|
| 1 | **A new base module "Presentation"** in the configuration layer ([C2](../c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)): the concept of a preference and the settings of brand. It passes the test of the layer: presentation must read them | The test of the configuration layer (D-85) |
| 2 | **Preferences are facts**, recorded by kinds of action — **hide, order, pin, and clear a preference**: the owner — a person or the organisation —, the address of the part, the operation. Through the write gate like any action | [§2](../../2-architecture.md#presentation) (D-249) |
| 3 | **Who may read them:** a person's own preferences only that person — and their agents, with the narrowest rights; the organisation's preferences its members. The defaults of "closed unless opened" | D-25; D-82 |
| 4 | **Who may set the organisation's preferences:** the holder of a right, content in the base module Permissions. *D-291:* **it may name a role it holds for** — the team of a team lead —; without one, every member, as the navigation per role (D-269) | §2; mechanism, not policy (D-163) |
| 5 | **The order of layers:** the organisation's preferences, then the person's over them. **A preference is a default the person may override.** An organisation that must enforce uses an extension in a view module — or a read rule — never a preference. *D-291:* for one part, **the person's preference wins whatever its operation** — a member's hide over the organisation's pin | [B4](02-form-of-a-view.md#addresses-of-parts-and-extending) (D-256): layers, each over the one below |
| 6 | **The locked signals — a closed list of the system's own**, versioned with the shell, always in the page description ([concept](01-concept.md#concept-and-boundaries), point 3). The seven of [§2](../../2-architecture.md#presentation), and those born since: **"translation"** and **"translation behind"** (D-261); **the card's own label and definition, always openable** (D-255); **"copied by X from a text from outside"** (D-263); the control of time **"as we knew it on …"** in the frame (D-254); *D-368:* and those decided in other parts — **"redacted"** ([G3](07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts), point 3), **a label shown in another language, that language marked** ([I](09-channels.md#channels), point 6; D-281), and **"*n* of your preferences no longer apply"** ([E](05-composition-and-life-cycle.md#composition-and-life-cycle), point 4). How each shows: [J](10-design-system.md#the-design-system), point 6 (D-282) | §2; D-254 – D-263; D-368 |
| 7 | **"The numbers have changed since this text was written"** — computed, never recorded: **the values of the section a field of prose belongs to**, computed at the *R* the prose was recorded and now — *D-298:* at the document's *T*; when they differ, the signal. *D-291:* on a document issued, **shown on its page in the shell beside the file, never in the file**, which is frozen | As "stale" for a proposal: computed, never a fact ([C2](../c2-model-store/11-base-modules.md)) |
| 8 | **The brand:** a logo and one accent colour, **settings** of the base module, changed by the kind of action "change a setting" (D-79); the logo an attachment (D-34). **Contrast checked when rendering:** a colour that fails in one mode — dark, say — gives way to the locked colour in that mode, and the holder of the right is notified — *D-291:* a signal on the page of settings and in the Studio, computed when rendering, since rendering records nothing; the Studio warns when it is set. The threshold follows the level of accessibility — *D-283:* WCAG 2.2 AA, 4.5 : 1 where the colour carries text, 3 : 1 where it marks a component ([J](10-design-system.md#the-design-system)) | D-79; D-249: styling locked |
| 9 | **A document issued freezes the logo** in force at issue | The file frozen at issue (D-248) |

**Preferences of accessibility** — *D-271:* **facts in the kernel, marked personal, readable only by the person** — not by an administrator; *D-309:* the person's agents as point 3; not applied in MCP Apps, read as the agent's session — **and open to redaction.** *D-291:* recorded by one more kind of action of the base module, **set a preference of accessibility**, its value from a closed list, and cleared as the others. Dark mode, density, the size of text **follow the person to every device**; the shell applies them ([C14](../c14-web-shell.md)). Before a person signs in, the browser's own setting holds. *Why:* the people who most need them would suffer most from setting them again on every device; a large text may hint at health, so they are closed with the mechanisms that exist. *Not chosen:* kept only in the browser — the most private, with no trace, but set again on every device and lost when the browser is cleared.

**Checked against the cases:**

| Case | Result |
|---|---|
| A team lead pins the column "due" for the team | ✓ The organisation's preference; a member may hide it for themselves |
| An organisation wants "margin" never shown to sales | ✓ Not a preference: an extension "hide", or better a read rule |
| A yellow accent, unreadable in light mode | ✓ The locked colour in light mode; the holder notified |
| A monthly report's commentary, then a correction of sales | ✓ "The numbers have changed since this text was written" |
| A member of staff with weak sight moves from a laptop to a phone | ✓ The size of text follows; an administrator cannot see it |
