# Interface — Uniti's Own Shell, Its Content Declared in Modules

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 6 Dec 2026.*

**Status: ready to land** (6 Dec 2026) — steps 2a – 2d done; the outline of the full design in [step 2d](#step-2d--the-outline-of-the-full-design). *Made precise by step 3 of [documents](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design):* **one layer of presentation, two outputs** — a live screen, or a document issued; parts B and G of the outline widened.

## The question

Fareza (6 Dec 2026): Uniti should have **its own interface**. In line with the system's principles, it is **a shell — a runtime, a container — that governs the *form***, while **the *content* is decided by people**. That needs a standard for the interface, and a way for it to travel in modules: modules carry the entities of the interface, and the shell only renders them. Everything is built through the Studio, with **a very high degree of customisation**. Once mature, it should enter the standard, so that a view moves smoothly from being shaped in the Studio to running in the shell. **Styling may be locked** — colours, borders, fonts, the style of components — so that customisation goes elsewhere: placement, what is shown, and the like.

**Why it was not in v1** (Fareza): not because it is unimportant, but **purely because of scale** — the work first went to the mechanism behind the screens. The design has now come far enough to think about the interface. The PoC's concept and execution of screens were rough, so its output was poor and almost unusable.

## What exists today

| Source | What it says |
|---|---|
| [§1 scope](../spec/1-scope.md#in-scope) (D-07, D-11, D-12) | v1 gives only an API and MCP generated from the graph; people never interact with v1 directly, except identity's small pages (D-173); displays are built by others on top of the doors |
| The standard ([`00-principles.md`](../../uniti-standard/00-principles.md) §2) | Does **not** govern display, screens, or the way people interact — deliberately |
| The PoC ([`../../PoC/README.md`](../../PoC/README.md) §1.6) | A web application of five areas — kernel, modules, application, catalogue, Studio. [§1](../spec/1-scope.md) notes its screens proved the ideas but were too technical for most people |
| The early architecture ([`../../archived/01-ARSITEKTUR.md`](../../archived/01-ARSITEKTUR.md) §5.7, not a source, history only) | **A declarative layout specification** (JSON, not HTML), proposed by a language model, reviewed by a person, rendered by a deterministic renderer written once; **three surfaces**: work (forms, lists, calendars — no AI on the critical path), asking (conversation), reflecting (briefings pushed by the system); **"the chatbot is not the hub"** — a receptionist who registers forty patients a day will not type sentences |
| The early layers ([`../../archived/07-LAPISAN-DAN-BI.md`](../../archived/07-LAPISAN-DAN-BI.md) §10, history only) | **Display preferences must be kept apart from the model**: if regenerating views wipes what people customised, people will hate every change of the model |

### What the shell could already render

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

## The directions

*Proposed by Claude; agreed by Fareza (6 Dec 2026).*

### 1. Part of the core as ownership, not as a path

| Sense of "core" | Direction |
|---|---|
| **Ownership** — made and kept by us, released and versioned with the system | **Yes: the shell is part of the core product** |
| **Access** — a path to the data of its own | **No: the shell goes through the same doors** as agents and outside systems |

A path of its own would mean security and rules kept in two places — what "one way in" avoids. **Aim:** the shell can do all of an organisation's work, so no other client is **needed**; the API stays open, so other clients stay **allowed** — agents, outside systems, and migration need it anyway.

### 2. Views in modules of their own, over a generated base

| | A. Entities of the interface inside a logic module | **B. A module of views, at a level of its own — chosen** |
|---|---|---|
| For | One package; the author knows the content best | Joins several modules in one view; views differ per organisation or role without touching logic |
| Against | Moving one button is a new version of the accounting module — frozen, approved, installed again; no place for a view across modules | Two kinds of module to manage; dependencies on addresses in logic modules to keep |

Why B:

- **Two speeds.** Logic changes rarely; views far more often. Joined, every change of a view forces a new version of the logic — the same argument as for documents ([documents, two speeds](documents.md#two-speeds)).
- **A logic module works with no view at all**, through the generated base.
- **The community may still ship both together** — "accounting" and "accounting views" — without binding them into one.

**Layers, each over the one below:** generated from the model → the community's view modules → the organisation's own view modules → a person's preferences. The preferences are **facts in the kernel**, pointing to **addresses**, never to labels or versions — so they survive upgrades of modules.

**A hard rule: no logic in a view module.** It only points to addresses in logic modules. A new number becomes a computed property in a logic module, never a calculation in a view. A condition for showing ("show this part when the status is X") is written in the standard's existing formula language — no new language. **A condition for showing is never security**: who may see what stays with the read gate, and checks of writing stay with the write gate.

### 3. Styling locked

| Locked | Free to arrange |
|---|---|
| Colours, fonts, borders, spacing, the shape of components, motion, the colours of charts | **What** is shown: concepts, fields, actions, readings |
| | **Where**: arrangement, groups, navigation, workspaces |
| | **How**, from a closed list: table, board, calendar, timeline, detail, chart |
| | **For whom and when**: per role, per condition |

**Why:** most low-code systems look poor because they leave colour, font, and spacing free. Locked, every view is consistent and accessible, quality is guaranteed by us rather than by each author, and the shell is cheaper to build and test.

**Two exceptions to weigh:**
1. **The organisation's identity** — a logo, perhaps one accent colour: **a narrow parameter that is checked**, for example its contrast for accessibility.
2. **A person's preferences** — dark mode, density, size of text: accessibility, not style; allowed.

### 4. A closed vocabulary that grows centrally

**High customisation, no code, and no other client pull against each other**; usually two can be had fully and the third in part. The way through, in line with the design: **the vocabulary of components is closed for an organisation, but grows centrally**. An organisation cannot write a component of its own. When many need one — a Gantt chart to drag, a map of routes, a barcode scanner — it is added to the shell's vocabulary in a new version, contributed through Community OS: as the operations of formulas are closed but grow with versions of the standard. With components that can be **composed and nested**, the room to customise is wide with no code.

### 5. Toward the standard

The aim is the standard, so a view moves smoothly from the Studio to the shell. The path is the one used so far: **first a form of the system's own** — versioned, proved by examples, tested to the same bar as the system's forms (D-132) — then **proposed** once it proves itself. **As a separate companion part** — for example a "display profile" — not in the core of the standard, which leaves display out on purpose; others may then build shells of their own from the same form.

## Tensions

1. **Scale.** A design system, a renderer, an editor of views in the Studio, the web, perhaps mobile. Large.
2. **Generated views tend to feel like a database tool** — the PoC showed it. The value of the shell lies in **its patterns of interaction**: making the two times, proposals, the explanation of a number, and "closed to you" feel natural to ordinary people. This is the hardest part, and wholly ours.
3. **The ceiling of declared views** (direction 4): some needs will wait for the vocabulary to grow.
4. **Agents keep their place.** The Studio's agent may propose changes of views as draft operations, approved by a person, as when building modules. Conversation is one surface — for the unexpected — not a replacement for forms.

## Open points

All four answered in [step 2c](#step-2c--the-open-points-answered). Left open: whether a view also gives an issued document — *answered by [documents, 3d](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design): yes, through the page pattern "a document" and the channel "issue".*

## Links to other topics

- **[Documents](documents.md)**, closely. Role 2 there — a document produced from the data at (*T*, *R*) — and a screen here may be **one mechanism with two outputs**: the same form of presentation rendered as a live screen, or frozen as an issued document. Role 4 there — work in progress — needs a surface to edit, which is the shell. The two may prove to be one topic: **Uniti's layer of presentation**. *Concluded in [documents, 3d](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design):* one layer, two outputs.

## Landing map

| Where | What lands |
|---|---|
| [§1 scope](../spec/1-scope.md) — step 4 | v1 has its own shell; people interact with v1 through it; what v1 holds and what comes later ([2c](#step-2c--the-open-points-answered)); no conversation with an agent in v1, for cost too, Uniti's own agent runtime later |
| [§2 architecture](../spec/2-architecture.md) — step 4 | A new component: the shell and views; view modules as a kind of module; the list of components |
| The graph — step 5 | The form of a view in the module text, its examples; the compiler's checks; the generated base |
| The module lifecycle — step 5 | View modules: using logic modules, extending and copying, judged at installation, removal, draft operations, the preview in the Studio; navigation in the application |
| The write gate and [§4](../spec/4-cross-cutting.md) — step 5, widening | A refusal pointing to its part (gap 1) |
| Identity — step 5, widening | Approving several with one confirmation (gap 2); the official shell a person's own application (gap 4) |
| The doors in — step 5, widening | A door that pushes changes to the shell (gap 5); views delivered through MCP Apps |
| The read gate — step 5 | A condition for showing judged as a free question |
| [§5 technology](../spec/5-technology.md) — step 6 | The shell's technology in the browser |
| [§6 implementation](../spec/6-implementation.md) — step 7 | In which stage; the visual design approved before implementation |
| [`standard-findings.md`](../standard-findings.md) | A display profile, once it proves itself |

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

## Step 2c — the open points answered

*Proposed by Claude, agreed by Fareza, 6 Dec 2026.* Mechanisms used again: **the organisation's application** only assembles and holds only what changes no computed result ([§2](../spec/2-architecture.md), D-87) — views change none; **another owner's module cannot be changed**, only extended in one's own module or copied (ADDRESS-6); **installing is one confirmation**, the application's draft judged and frozen at once (D-169).

1. **Surfaces for outside parties are not in v1.** They need access with no login, signing up alone, a freer brand, public traffic — and every door needs a login. The shell of v1 is for people with a login in the organisation: employees, members, and **invited** outside persons — a patient invited by a clinic sees their lab result, in the locked style. A public surface is a topic of its own, later. The milestone does not need one: Community OS's front page is on static hosting.
2. **Composition across modules:**

   | Question | Direction |
   |---|---|
   | Who sets the navigation per role | **The organisation's application** — assembling with no effect on any computation is its task: which view modules are used, the home per role. What it does not choose follows a fixed order: the generated base, then the community's views |
   | A view holding concepts of several modules | Allowed: a view module **uses** logic modules as modules use each other, and is judged against the set in force |
   | Changing a community's view | As for logic modules: **extend** it in one's own view module, pointing to **the addresses of the view's parts** — never to a place in its structure, the lesson of Odoo — or **copy** it; never edit another owner's |
   | Removing a logic module a view uses | The list of effects names the view; refused unless the view is removed or updated in the same change. **A view module can always be removed**: it holds no facts |
3. **The life cycle of a view module: the same as a logic module's** — drafted, frozen at its home, installed through the application at one confirmation; the judge's checks those of the form of a view. One mechanism, no special path; a home's signature holds for community views. *Not chosen:* a lighter path with no freezing or confirmation — a second path, and a view changes what everyone sees.
   - **A fast layer: preferences as facts, at two levels** — **a person**, for themselves; **the organisation**, by a holder of a right, for a whole team, with no freezing. **Only hiding, ordering, and pinning inside views that exist**; a new view or a new arrangement goes through a view module — the split of Fiori between developer and key user.
   - **Locked signals, like styling.** No view may hide: "closed to you"; "not computable"; "computed as of position *X*"; "would be rejected now"; the difference between a proposal and a fact; an approval that needs a confirmation. Without it a view module could mislead without breaking any rule of security.
4. **What v1 holds, and what comes later:**

   | v1 | Later |
   |---|---|
   | The web shell with its nine surfaces | Public surfaces for outside parties |
   | The generated base from the model | A conversation with an agent; Uniti's own agent runtime (v2 or v3) |
   | The form of a view and its life cycle | The local way, desktop, phone |
   | The closed list of page patterns, the flow of steps included | New components growing the vocabulary — a Gantt chart, scanning by camera |
   | Preferences of the person and of the organisation | A display profile as a companion part of the standard |
   | Locked signals; the narrow parameter of brand | |
   | Views delivered through MCP Apps | |
   | The four gaps of [2b](#step-2b--the-paper-test) | |

## Step 2d — the outline of the full design

*Agreed by Fareza, 6 Dec 2026. Widened by step 3 of [documents](documents.md#step-3d--one-layer-and-the-outline-of-the-full-design): one layer of presentation — parts B and G below.*

**A fifth gap**, found while outlining: the shell must show an agent's work **live** — the map in the Studio changing while an agent builds. The doors answer questions; **no door pushes a change to a client**.

| Part | What | Why here |
|---|---|---|
| **A. Concept and boundaries** | The shell a client through the same doors; what the shell holds — form, patterns, signals, style — and what modules hold — content; its relation to identity's pages, agents, MCP Apps; what v1 holds ([2c](#step-2c--the-open-points-answered)) | The ground of every part after it |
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
