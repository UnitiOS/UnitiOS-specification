# C13 — Presentation: the design system and patterns of interaction

*In short:* the closed vocabulary of components of v1 — the frame, the nine page patterns, the sections of a composed page, an input per value type, bars, lines, and one number, a viewer of files marking a place —, the locked signals always openable, WCAG 2.2 AA, and every pattern usable in a phone's browser; the visual design and the details of interaction come through a prototype.

## Specification

### The design system

*(D-282, D-283)* Root question: **which components does v1 need, and how does each behave, so that parts A – I show in one visual language?**

**What follows** — *D-282, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **The vocabulary of v1, a closed list:** **the frame** — the title, the control of time, the locked signals, notices, navigation; **the nine page patterns**; **the sections of a composed page** — a list, the card of an entity, a form, a chart, a map of relations, text, a work list, a number, a link | [B2](02-form-of-a-view.md#page-patterns-and-their-regions) (D-254) |
| 2 | **An input for each of the standard's seven value types** (`form/03` §2.1): text — plain, or **an editor of formatted text** of the closed model (D-259); a number with its unit — money a number with its currency; yes/no; a date; an instant, in the organisation's time zone; a choice; **a reference, found by search** — "which Budi?". A repeating group (D-81) as a table of rows | The standard; D-259 |
| 3 | **The kinds of chart in v1:** bars — grouped or stacked —, lines, and one number with its comparison; a table is the pattern "list". **No pie in v1:** a kind added later is cheap, one removed is not | [B1](02-form-of-a-view.md#page-patterns-and-their-regions), hole 9 |
| 4 | **The particular components:** a map of relations, a graph of modules, an editor of drafts, a comparison of versions; **a viewer of files that marks the place pointed to**; the history of facts in two times | D-254; [G2](07-documents-issued.md#evidence) (D-274, D-275) |
| 5 | **Not in v1:** editing a Gantt chart, scanning by camera — a USB scanner already works, as a keyboard —, a geographic map. Each may be added centrally later | [§1](../../1-scope.md#the-shell); case 8 of the [interface](../../../explore/interface.md) |
| 6 | **How the locked signals behave:** each has a fixed look, can never be hidden, and **can always be opened** to its explanation — why closed, as of which time, a proposal or a fact | [F](06-preferences-and-signals.md#preferences-and-locked-signals) (D-270) |
| 7 | **The patterns of the two times:** the control of time in the frame; when not "now", **a fixed band "as we knew it on …"** across the page; "then and now" side by side through a composed page (D-101). **A proposal always told apart from a fact. Every number has "explain"** | D-101; D-254; D-270 |
| 8 | **The keyboard first:** every action reachable by the keyboard; the order of focus follows the view's order; the shortcuts by the prototype | The scope of the design system: forms that put the keyboard first |
| 9 | **The prototype in [`test/`](../../../test/README.md):** sample pages of the nine patterns, the locked signals, and forms, judged by Fareza by looking — a short check (D-03); its visual decisions recorded through the change control of [§6](../../6-implementation.md#notes) | Decided at implementation, with a prototype |

**The level of accessibility** — *D-283, decided by Fareza:* **WCAG 2.2, level AA.** Among others: a contrast of 4.5 : 1 for text and 3 : 1 for components — **the threshold of the brand's colour** ([F](06-preferences-and-signals.md#preferences-and-locked-signals), point 8); fully usable by the keyboard; readable by a screen reader. *Not chosen:* level AAA — the most inclusive, but some criteria hard to meet in dense pages of data, a contrast of 7 : 1 among them; no level promised — against the preferences of accessibility ([F](06-preferences-and-signals.md#preferences-and-locked-signals)).

**The shell on a phone** — *D-283, decided by Fareza:* **every page pattern usable in a phone's browser.** The heavy components for editing — the graph of modules, the editor of drafts, the comparison of versions — are designed for a desktop first and **only read on a phone**. A phone application stays later ([§1](../../1-scope.md#the-shell)). *Why:* approving and filling forms are the work most often done from a phone. *Not chosen:* a desktop only in v1 — quicker to build, but daily work in the field, approving on the way, not served.

**Checked against the cases:**

| Case | Result |
|---|---|
| A clinic's receptionist registers a new patient by the keyboard alone | ✓ |
| A manager approves ten claims from a phone on the way | ✓ |
| A monthly sales report with bars and a line | ✓ |
| A person using a screen reader opens a claim's detail | ✓ |
| An organisation wants a map of its branches | Not in v1; proposed through Community OS |
