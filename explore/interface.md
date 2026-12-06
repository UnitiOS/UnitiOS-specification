# Interface — Uniti's Own Shell, Its Content Declared in Modules

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 6 Dec 2026.*

**Status: maturing.** Five directions agreed by Fareza (6 Dec 2026). The form of a view, the shell, and their life cycle are not designed yet.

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

1. **Surfaces for outside parties** — a patient portal, a web shop, a public site — where organisations usually want their own brand, and locked styling would be felt as a limit. Proposed by Claude: the shell serves **the organisation's work surfaces** first; these stay open.
2. **Composition across modules:** whose navigation wins, whether a view may hold concepts of several modules (direction 2 says yes — how it is checked), what happens to a view when a module it points to is removed or changes an address.
3. **The life cycle of a view module:** the same draft → freeze → install as a logic module, or a lighter judge, since a view changes no fact?
4. **What v1 must not block** (proposed by Claude): stable addresses (exist); doors that give enough to render (mostly exist); preferences as facts. When the shell is built is decided with the stages.

## Links to other topics

- **[Documents](documents.md)**, closely. Role 2 there — a document produced from the data at (*T*, *R*) — and a screen here may be **one mechanism with two outputs**: the same form of presentation rendered as a live screen, or frozen as an issued document. Role 4 there — work in progress — needs a surface to edit, which is the shell. The two may prove to be one topic: **Uniti's layer of presentation**. Not concluded.

## Landing map

First reading only: [§1 scope](../spec/1-scope.md) (the interfaces, people interacting with the system, out of scope); [§2 architecture](../spec/2-architecture.md) (the shell's place, a new kind of module); the graph (the form of a view, the compiler's checks, the base modules); the module lifecycle (view modules, the Studio); the doors in (what a renderer needs); identity (signing in to the shell); [§4 cross-cutting](../spec/4-cross-cutting.md) (the language of messages, observability); [§5 technology](../spec/5-technology.md) (the shell's stack); [§6 implementation](../spec/6-implementation.md) (in which stage); [`standard-findings.md`](../standard-findings.md) (a display profile, once it proves itself).

## Next step

**Step 2 of the [order of work](../README.md): made ready to land.** Its plan, agreed by Fareza on 6 Dec 2026:

| # | Sub-step | Gives |
|---|---|---|
| 2a | **The scope of v1 and prior work:** which surfaces the shell of v1 must have — the birth modules, the Studio, administration, what Community OS needs; a short survey of declarative interfaces that exist, so as not to invent again what exists | The surfaces of v1; lessons from others |
| 2b | **A paper test of the five directions**, on the cases below, their outcomes expected approved before; traced by Claude — a blind test by a fresh session is kept for the closing of the full design in step 5 | Findings sorted: a direction holds, must change, or a gap |
| 2c | **The open points answered:** surfaces for outside parties, composition across modules, the life cycle of a view module, what v1 must not block | Directions for Fareza to approve |
| 2d | **The outline of the full design** for step 5: its parts and their order | Ready to land |

Whether interface and documents are one layer of presentation waits for step 3, since it rests on the trace of documents.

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
