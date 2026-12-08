# Work and Communication — The Blind Spots after v1

## Status

**Partly landed** (8 Dec 2026, D-284 – D-286): the space of work as the direction after v1, **bound to the same meaning**, and the guards v1 keeps now — [C13 after v1](../spec/3-components/c13-presentation/11-after-v1.md). The rest kept here for later.

## The question

Fareza's vision: **every activity, every piece of work, and the knowledge of an organisation live in the system.** Three areas are not yet there:

1. **Communication between people inside** — chat, sending a document to a colleague, notifications, a forum, something like an e-mail joined to the system — so that members of one organisation need no e-mail among themselves.
2. **A space of work, alone or in a group** — writing documents, spreadsheets, reports, and the rest an organisation needs.
3. **An agent runtime inside the system.**

How do they enter, and what must v1 get right now so that it does not block them?

## What exists today

| Area | In v1 | Not in v1 — already recorded |
|---|---|---|
| Communication | The list of things to handle per person; approvals and proposals; notices from reactions and of the system itself — a notice inside an application a computed value ([§2](../spec/2-architecture.md)); e-mail out through a mapping (D-81); a discussion as facts on an entity (D-277) | Sending a file with a message (D-248); a door for documents arriving by e-mail |
| A space of work | Documents issued (reports), formatted text, clauses, composed pages, scenarios over real data (D-40), the Studio | Private drafts and writing together (D-248); the full replacement of a word processor (D-248) |
| Agent runtime | Agents run outside and come in through MCP (D-08); agent workflows as content — fence, brief, limits (D-83); tasks; approvals never through an agent's door (D-26); read rules for what enters an agent's context | Uniti's own runtime, perhaps v2 or v3; a conversation with an agent in the shell (D-246) |

## The analysis

**The three areas lack one and the same place.** The system has two places of content: **the graph** — meaning that changes slowly — and **the kernel** — testimony, only added to, never removed whole. Chat, drafts, and a scratch spreadsheet **are not testimony**: people expect to edit and delete them; they are many and casual. Put in the kernel, they would fill it with talk, make privacy hard — nothing removed whole —, and empty "testimony" of its meaning. The documents exploration already found the seed: **a private draft must be able to disappear, so it is not facts but a space of its own** (finding C of [documents](documents.md)).

**The alignment:**

| | Judgement |
|---|---|
| Architecture | Fits: a third place beside the graph and the kernel. **An agent runtime is one more client of the same doors** (I-B5) — fences, tasks, approvals, and read rules hold at once |
| The standard | No conflict: it governs meaning — facts, concepts, rules — and leaves work and display out on purpose (`00-principles.md` §2). **A spreadsheet's formulas in the standard's formula language** would let a formula proven there become a rule in a module. "A comment on any entity", which the standard cannot write since it has no top concept (`form/04` §2.4; VALUE-16), is no problem in a space of the system's own |
| Part G | Strengthened: **a discussion as facts is the layer of records**; chat and forums later in the space of work. They do not collide |

## The thesis

**A third place: the space of work — not testimony.**

- Conversations, drafts, scratch work, work in groups; edited and deleted, with periods of keeping of its own.
- **It passes the same read gate** — one judge, no side door; **never a way round the write gate**.
- **A step "make it a record":** a decision in a chat becomes a fact; a draft becomes a document issued; a formula in a spreadsheet becomes a rule in a module. Agents may help — "this chat seems to hold a decision; record it?" —, in line with the learning loop (D-205).

This is how **the knowledge of the organisation really lives in the system**: daily talk and work in the space of work; what matters rises into facts, rules, and documents.

## Tensions

1. **"No e-mail any more" holds only inside the organisation.** v1 has no public surface; customers and suppliers cannot sign in, so e-mail stays for them until public surfaces are opened.
2. **Each area is the size of a product** — chat like Slack, a space of work like Docs and Sheets, a runtime like a platform for agents. The compass — as little reliance on outside systems as possible — favours building them; **the foundation first**.
3. **Privacy:** a history of chat read by AI agents is sensitive. Read rules and the personal mark must hold in the space of work from the start, not be patched later.
4. **The cost of AI** in an internal runtime — who pays, which models, keys, and data leaving to a model's provider (the record of releases).

## Open points

1. The shape of the space of work: its data, its keeping, who owns a space — a person, a group, the organisation.
2. The step "make it a record": its forms, and how it keeps the link to where it came from.
3. Communication: threads, notifications pushed to a phone (no phone application in v1), sending files, an e-mail joined to the system.
4. Spreadsheets: a free grid with the standard's formula language; its relation to scenarios and to readings.
5. Writing together: a technology of merging edits, for §5 after v1.
6. The internal agent runtime: cost, models, keys, sandbox; conversations in the shell.
7. *An idea (8 Dec 2026), not a decision:* a measure of health **"concepts isolated"** — meanings not linked to the rest of the graph, the fragmentation Fareza warned of when systems that exist are turned into a graph.

## Links to other topics

- [Documents](documents.md): private drafts and writing together; finding C; the life of a document, from work to issued to evidence (finding I).
- [Interface](interface.md): the shell, where all three would show.
- [Running](running.md): the cost and place of an agent runtime.

## The landing map

| Where | What | When |
|---|---|---|
| C13's closing | **The sketch after v1, widened by D-278:** communication, the space of work, and the agent runtime — their shape, so that v1 does not block them | Closing of C13 |
| [§1 Out of scope](../spec/1-scope.md#out-of-scope) | Recorded by D-278 | Done |
| [§2](../spec/2-architecture.md) | A third place, if the thesis lands — after v1 | After v1 |

## The next step

Matured at C13's closing, together with the sketch after v1.
