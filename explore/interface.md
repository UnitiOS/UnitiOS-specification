# Interface — Uniti's Own Shell, Its Content Declared in Modules

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 6 Dec 2026.*

**Status: partly landed** (6 Dec 2026). **Landed in the specification:** v1's own shell — its users, what v1 holds and what comes later ([§1 The shell](../spec/1-scope.md#the-shell), D-246); one layer of presentation with documents, views in modules over a generated base, no logic in a view, styling locked, a closed vocabulary, composition and life cycle, preferences, locked signals, toward the standard ([§2 Presentation](../spec/2-architecture.md#presentation), D-249); two components, C13 presentation and C14 the web shell, and the widening of components ([§2](../spec/2-architecture.md#components), D-250). **Kept here, for the full design in step 5:** what the shell could already render, the tensions, the prior work and the surfaces, the paper test and its gaps, the outline, and the cases. Removed when step 5 has taken them; git keeps the history.

## What the shell could already render

The doors are generated from the module set, so most of what a screen needs exists:

| In the system | Becomes |
|---|---|
| Kinds of action, with their parts | Forms |
| Concepts and their cards, labels in each language | Detail pages, help text |
| Named readings and work lists | Tables and work lists |
| Computed properties, with "explain" | A number that opens onto how it was worked out |
| "My list" | An inbox of things to handle |
| Proposals and approvers | Approval cards |
| The catalogue of refusal codes, in the reader's language | Error messages |
| One shape for every cell — "closed to you", "not computable" | Cells that never go blank in silence |
| The two times | "As we knew it on …" — a control of time |
| Properties marked as settings | Settings pages |

So **a basic interface can be generated with nothing written by a module**; a module only arranges and refines it.

## Tensions

1. **Scale.** A design system, a renderer, an editor of views in the Studio, the web, perhaps mobile. Large.
2. **Generated views tend to feel like a database tool** — the PoC showed it. The value of the shell lies in **its patterns of interaction**: making the two times, proposals, the explanation of a number, and "closed to you" feel natural to ordinary people. This is the hardest part, and wholly ours.
3. **The ceiling of declared views** (direction 4): some needs will wait for the vocabulary to grow.
4. **Agents keep their place.** The Studio's agent may propose changes of views as draft operations, approved by a person, as when building modules. Conversation is one surface — for the unexpected — not a replacement for forms.

## What is left to land

| Where | What | When |
|---|---|---|
| C13, C14, and the components widened ([§2](../spec/2-architecture.md#widening-to-come)) | Parts A – H of [the outline](#step-2d--the-outline-of-the-full-design), the five gaps | Step 5 |
| [§5 technology](../spec/5-technology.md) | The shell's technology in the browser | Step 6 |
| [§6 implementation](../spec/6-targets-and-conformance.md) | In which stage; the visual design approved before implementation | Step 7 |
| [`standard-findings.md`](../standard-findings.md) | A display profile, once it proves itself | After step 5 |

## Step 2a — the scope of v1 and prior work

*6 Dec 2026; agreed by Fareza.*

### Prior work

Checked 6 Dec 2026; most sources secondary, listed at the end of this section.

| Work | How it works | What matches our directions | The lesson |
|---|---|---|---|
| **SAP Fiori elements** | Views **generated from annotations on the data model**, into a few fixed page patterns — the *list report*, the *object page*; a layer of adaptation by a *key user* | A generated base, with a layer of adaptation; **proved at the scale of large enterprises** | Freedom lies **inside a few page patterns locked by the shell**, not in a free layout |
| **Odoo** | Modules carry views — form, list, kanban; other modules change them **by their place in the structure** (XPath) | Close to option A, rejected | **The most common failure:** on an upgrade a view breaks because the structure it pointed into has moved. It confirms the direction: **point to stable addresses, never to a place in a structure** |
| **Adaptive Cards** (Microsoft) | Pure declarative JSON, **no code needed or allowed**; *the author owns the content, the host the look* | Styling locked, exactly | They are deliberately **not a framework for whole applications**, only light pieces of interface: a warning about the ceiling |
| **A2UI** (Google) | An agent sends blueprints of a view **using only components of an approved catalogue**; the client renders with its own | A closed vocabulary | **The catalogue is the boundary of security and of quality**: an agent can arrange a view and cannot inject anything |
| **MCP Apps** (stable since 26 Jan 2026) | An MCP server sends an interface as HTML, which the host — Claude, ChatGPT, VS Code — runs in an isolated frame | Not declarative | Uniti's views can appear **inside an agent's conversation** — see below |
| The PoC and the early architecture | A declarative layout, a renderer written once, three surfaces, preferences apart from the model | All the directions | The concept right, the execution rough |

**Every direction is proved by at least one mature system; their combination was not found anywhere** — declarative in versioned modules, stable addresses, the two times, honest cells from the read gate, built by agents through the Studio, toward a standard.

**From Fiori, an idea to test in 2b, not decided:** the arrangement is not wholly free but **fills a few page patterns locked by the shell** — for example a list, a detail, a board, a dashboard, a flow of steps. Better quality, at the price of some freedom of layout; it pulls against high customisation.

### The surfaces of the shell of v1

| # | Surface | What | Exists already? |
|---|---|---|---|
| 1 | **Signing in and identity** | Logging in, allowing an agent or application, the confirmation page with a passkey | Yes, as the system's own pages (D-173, D-174); **kept apart from the shell** for security; the shell leads to them |
| 2 | **Navigation and workspaces** | A home per role, from view modules and the generated base | New |
| 3 | **The generated base per concept** | A list, a detail with "what refers to it", a form per kind of action, a history | From the model |
| 4 | **Things to handle and approvals** | "My list", proposals, "would be rejected now" | Yes |
| 5 | **The explanation of a number and the control of time** | "Explain"; "as we knew it on …" | Yes |
| 6 | **Search** | As a way in | Yes |
| 7 | **The Studio** | Drafts of logic modules and of view modules, the map and cards, examples, freezing, installing, the list of effects, a preview of a view | Mostly; the preview of a view is new |
| 8 | **Administration** | Persons and invitations, roles and rights, kinds of client, settings, the state of the installation, rejections, corrections, erasing a person, export | Yes, all as mechanism |
| 9 | **Notices** | What appears unasked: new things to handle, notices | Partly |

**A required capability — views delivered to an agent's session through MCP Apps** (Fareza, 6 Dec 2026): for example a card for approving a claim shown inside the conversation of the agent a person works with. *In the design of step 5:* the same view, rendered for that channel; a confirmation of will still never happens inside a client — it leads to the system's confirmation page (D-173); and what the view shows is what the agent may see, since the host's model may read it.

### Outside the shell of v1

1. **No conversation with an agent inside the shell.** Agents run outside v1, and v1 has no access to language models (D-08, D-151). Agents work from their own platforms through MCP; **the shell shows their results live** — while an agent builds a module in the Studio, the map in the shell changes as it works, as the PoC did. **Why** (Fareza, 6 Dec 2026): also **cost**. **Later:** an agent runtime of Uniti's own, designed for Uniti, perhaps in v2 or v3.
2. **The operator's console:** the operator has no login in an organisation, so it is not in the shell.
3. **Views of Community OS:** content, so they come as view modules; the shell must only be able to hold what they need — for example a flow of steps for onboarding (case 10).

Sources of 2a: [MCP Apps specification (2026-01-26)](https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx); [MCP Apps guide](https://mcpblog.org/mcp-apps/); [Introducing A2UI](https://developers.googleblog.com/introducing-a2ui-an-open-project-for-agent-driven-interfaces/); [A2UI v0.9](https://www.copilotkit.ai/blog/a2ui-whats-new-in-google-generative-ui-spec); [Adaptive Cards](https://learn.microsoft.com/en-us/adaptive-cards/); [SAP Fiori elements, the list report](https://developers.sap.com/tutorials/fiori-tools-cap-modify-list-report/); [SAP, adapting an app as a key user](https://learning.sap.com/courses/developing-and-extending-sap-fiori-elements-apps/adapting-an-app-as-a-key-user_LE_66beae86-c07d-4820-ac39-22dc297e20fd); [Odoo, view records](https://www.odoo.com/documentation/latest/developer/reference/user_interface/view_records.html); [Odoo forum, a view not located in its parent on upgrade](https://www.odoo.com/forum/help-1/category-form-view-inheritance-problem-cannot-be-located-in-parent-view-upgrade-module-error-only-180770).

## Step 2b — the paper test

*Traced by Claude, 6 Dec 2026, against the five directions and the mechanisms of the specification; the result agreed by Fareza.*

| # | Case | Outcome | Found |
|---|---|---|---|
| 1 | A clinic's receptionist | ✓ As expected | A form generated from the kind of action; "which Budi?" by search; "would this be accepted?" while typing, by the door "check only" ([C4](../spec/3-components/c4-write-gate.md), D-98). **Two gaps:** (a) **a refusal must point to the part of the action at fault**, so a form can mark the field — not found in the specification: a refusal names its code and reason ([§4](../spec/4-cross-cutting.md)), not clearly the part; (b) "check only" is only for a person's own application, a kind set by an administrator (D-173) — **the official shell should be of that kind from birth** |
| 2 | A claims handler | ✓ Mostly | The work list, the explanation, "would be rejected now" all exist. **A gap:** every approval is a confirmation of will with a passkey (D-173); a handler approving 200 claims a day confirms 200 times. **No way to approve several with one confirmation was found** |
| 3 | A report "as we knew it on …" | ✓ As expected | A question may have several points of asking (D-101), so "then and now" side by side is possible. Making it feel natural is the shell's design, not a gap |
| 4 | A dashboard over three modules | ✓ As expected | A number joining modules — a margin from sales and costs — **is a computed property in the organisation's own logic module**, never computed in a view. "No logic in a view" holds |
| 5 | An upgrade withdraws an address | ⚠ Holds on a condition | Only if **view modules are judged when a logic module is installed**, the list of effects naming the views that would break; preferences pointing to a withdrawn address must not vanish in silence |
| 6 | A logo, a colour, large text | ✓ As expected | The logo and colour **settings of the organisation** (the mechanism exists); the test of contrast a check of the system's own; large text a person's preference |
| 7 | An agent changes a view through the Studio | ✓ As expected | Draft operations are derived from the forms (D-164): a form of a view brings its own |
| 8 | A Gantt chart; a barcode scanner | ✓ As expected | The ceiling stated openly. *A nuance:* a USB scanner works as a keyboard, so it already works; scanning with a camera needs a new component |
| 9 | Security | ⚠ Holds, with one precision | Closed cells shown honestly. **But a condition for showing can leak:** "show the part *VIP handling* when the salary > X" reveals the salary to whoever may not read it, by showing the part or not. **A condition for showing is judged as a free question for the viewer**: every value it reads must be readable by them — an existing rule used again (D-101, D-195), no new one |
| 10 | Onboarding in Community OS | ✓ **Possible** — before, not known | If the vocabulary has **a pattern "a flow of steps"**: each step done when a condition over facts holds ("the profile is filled"), so **the state lives in facts, not in the view**; a step such as "connect your agent" leads to the system's page |

**Page patterns or a free layout?** Cases 1, 2, 3, and 10 gain much from locked page patterns — a form for repeated entry, a work list with its detail, a report with the control of time, a flow of steps; case 4 needs free tiles. **Agreed: both** — **the page pattern chosen from a closed list locked by the shell; inside its regions, the arrangement free**: what is shown, its order, its groups, its tiles.

**Result:**

- **The five directions hold**; none changes.
- **Two precisions:** a condition for showing is judged as a free question; closed page patterns with a free arrangement inside.
- **The pattern "a flow of steps"** enters the vocabulary.
- **Four gaps for the full design of step 5:** (1) a refusal pointing to its part; (2) approving several with one confirmation; (3) view modules judged at installation, orphaned preferences never lost in silence; (4) the official shell a person's own application from birth. Gaps 1 and 2 touch closed components — the write gate and identity — and land as widening.

## Step 2d — the outline of the full design

*Agreed by Fareza, 6 Dec 2026. Widened by step 3 of [documents](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design): one layer of presentation — parts B and G below.*

**A fifth gap**, found while outlining: the shell must show an agent's work **live** — the map in the Studio changing while an agent builds. The doors answer questions; **no door pushes a change to a client**.

| Part | What | Why here |
|---|---|---|
| **A. Concept and boundaries** | The shell a client through the same doors; what the shell holds — form, patterns, signals, style — and what modules hold — content; its relation to identity's pages, agents, MCP Apps; what v1 holds ([2c](../spec/2-architecture.md#presentation)) | The ground of every part after it |
| **B. The form of a view** | **The heart.** A form of the system's own in the module text: the closed list of page patterns, the flow of steps included; regions; pointing by address; conditions for showing, judged as free questions; addresses of a view's parts, for extending; *from documents:* **the page pattern "a document"** — a flowing page of sections, formatted text, slots by address — and **fields of prose** in the action "issue". Tested by examples, to the bar of the system's forms (D-132) | Every later part rests on it |
| **C. The generated base** | How each pattern is generated from the model — a concept into a list and a detail, a kind of action into a form, a reading into a table, a work list into things to handle; default order and labels | Uses B |
| **D. Composition and life cycle** | View modules using logic modules; navigation by the application; extending and copying; judged at installation (gap 3); removal; draft operations; the preview in the Studio | Uses B and C |
| **E. Preferences and locked signals** | Preferences of the person and the organisation as facts, with their kinds of action and read rules; orphaned preferences; the list of locked signals; the parameter of brand and its test of contrast; preferences of accessibility | A layer over D |
| **F. Meeting the gates** | A refusal pointing to its part (gap 1); approving several at once (gap 2); the shell a person's own application (gap 4); "check only" while typing; **a door pushing changes to the shell (gap 5)** | Widening closed components, once the shape is clear |
| **G. Channels** | The web shell served by the core; delivery through MCP Apps — the same view, the rule of confirmation, what the agent may see; the reader's language; notices; targets of speed for a view; *from documents:* **"issue" as a channel** — a document produced at (*T*, *R*), frozen as a file attached to its action | How the content reaches people |
| **H. The design system and patterns of interaction** | The vocabulary of components of v1; the rules of locked style; patterns for the two times, proposals, the explanation of a number, "closed to you"; forms that put the keyboard first; the level of accessibility | Last: it rests on every other part |
| **Closing** | A blind paper test by a fresh session; a consistency check; the form of a view entering the module text with its examples; a display profile noted as a candidate for the standard | As for the components before |

**How deep part H goes** (agreed): **the specification sets behaviour** — the vocabulary of components and how each behaves, the locked signals, the patterns of interaction, the level of accessibility to be met (for example a WCAG level). **The visual design is made apart, before implementation**, as an artefact that can be seen — sample pages or a prototype — approved by Fareza by looking, and cited by the specification. *Why:* what is visual is judged by looking, not on paper. *Not chosen:* colours, fonts, and sizes written as text in the specification.

## Next step

**Step 2 of the [order of work](../README.md): made ready to land.** Its plan, agreed by Fareza on 6 Dec 2026:

| # | Sub-step | Gives |
|---|---|---|
| 2a | **The scope of v1 and prior work:** which surfaces the shell of v1 must have — the birth modules, the Studio, administration, what Community OS needs; a short survey of declarative interfaces that exist, so as not to invent again what exists | The surfaces of v1; lessons from others |
| 2b | **A paper test of the five directions**, on the cases below, their outcomes expected approved before; traced by Claude — a blind test by a fresh session is kept for the closing of the full design in step 5 | Findings sorted: a direction holds, must change, or a gap |
| 2c | **The open points answered:** surfaces for outside parties, composition across modules, the life cycle of a view module, what v1 must not block | Directions for Fareza to approve |
| 2d | **The outline of the full design** for step 5: its parts and their order | Ready to land |

Whether interface and documents are one layer of presentation waits for step 3, since it rests on the trace of documents. *Answered: one layer ([documents, 3d](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design)).*

**The cases of 2b**, with their expected outcomes, approved by Fareza on 6 Dec 2026:

| # | Domain | Case | Expected |
|---|---|---|---|
| 1 | Clinic | A receptionist registers 40 patients a day | A form, generated or arranged by a view module, used fast with the keyboard; no conversation and no AI on the path of work |
| 2 | Insurance | A claims handler opens a work list, approves a proposal, sees how a number was worked out, and sees "would be rejected now" | All from mechanisms that exist; no logic in the view |
| 3 | Trading | The month-end report, seen "as we knew it on date X" | The two times shown naturally to ordinary people |
| 4 | An owner | One dashboard joining sales, stock, and finance from three modules | One view module holds concepts of several modules |
| 5 | An upgrade | A logic module is upgraded, and an address a view uses is withdrawn | A person's preferences survive; a broken view is found when installing, never empty in silence |
| 6 | Style | An organisation wants its logo and colour; an employee needs large text | Only a narrow parameter that passes a test of contrast; the need of accessibility met |
| 7 | The Studio | An agent proposes a change of a view; a person approves | Through draft operations and approval, as when building modules |
| 8 | The ceiling | An organisation needs a Gantt chart to drag, or a barcode scanner | Not until the vocabulary grows — a ceiling stated openly, no way out through code |
| 9 | Security | A cell closed to its reader; a condition for showing misused as security | The cell shows "closed to you"; nothing leaks, since security stays with the read gate |
| 10 | Community OS | A new contributor's onboarding, in several steps | **Not known:** tests whether the vocabulary can state a flow of steps |
