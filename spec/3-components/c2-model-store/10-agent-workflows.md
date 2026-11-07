# C2 — Model store (the graph): Agent workflows

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Agent workflows

*(D-83)* Root question: **how far does the authority given to an agent reach?** A workflow is **a fence plus a brief**: what the agent may **see** (enforced by C12), what it may **do** — which kinds of action (C4), **how much** — values, number of actions, how long a task lives (C4), **who answers** for it (C4, C10), and **the brief** — instructions for the language model, **not guaranteed**, only read by the agent. **Not workflows:** a sequence of steps run by the system (v1 has no such engine, and the agent runs outside v1, D-08), and the rights of a person using an agent in a chat (those are the person's own).

A workflow touches more components than any other form: C5 wakes it through a reaction (D-80); C11 calls the agent platform — with only the task and the one-time permission, no business data (D-110) — and sends the summary; C7 knows the agent, the task, and the one-time permission; C6 offers its MCP tools; C12 enforces what it may read; C4 what it may write, with approvals; C10 names the responsible person and the advance approval at installing; the approvals base module keeps proposals; the Studio is itself a workflow (D-66). v1 cannot guarantee that an outside agent follows steps (D-08): **only what the gates enforce is guaranteed**. The components are not designed yet, so this decides **the form, and what they need from the graph** (CLAUDE.md §8.12).

**Kept:** one universal agent on an outside platform as an MCP client (D-08); four roles, the agent an entity of its own, only what its workflow states with no person present, one task and a one-time permission per wake-up, approvals never through an agent's door (D-26); the approver always a person, advance approvals with limits (I-S1, D-21); agents act only through kinds of action (D-71); settings named in advance approvals (D-79); a reaction names a workflow (D-80); the narrowest rights (D-82); the Studio as content used by agents (D-66); an agent never proves itself (D-77); MCP cannot wake an agent, so v1 calls out ([§2, agents notes](../../2-architecture.md#agents-notes)).

**Holes:** the standard knows no authority of agents, only the approver (FACT-20); which costs can be enforced; the overlap of a workflow's limits with advance approvals (answered by D-95: the installer's approval points to the workflow's limits); the brief is text, while no form may run text (D-52); whether a workflow applies with a person present; which writes are direct and which wait for a person; the responsible person and the summary.

**The form**

| Part | Content | Example: the purchasing agent |
|---|---|---|
| **Card** | Address, label, purpose | "Purchasing agent: propose orders to suppliers" |
| **May see** | Written in **the form of read rules** (D-82), with one more value usable only here: **the subject of the task** — the entity that set off the reaction, or **a group of entities with its grouping key** when the reaction gathers (D-89) | Items, suppliers, purchase prices, stock — **for the items of this task** |
| **May do** | A list of kinds of action, each marked **direct** or **as a proposal**, and **draft operations** from C10's closed list (D-89: editing a draft is not an action in the kernel, D-60); a workflow allowed the generic kind "change a setting" **names the settings** it may change, and the installer's advance approval names them too (D-79, D-89) | "Propose a purchase order" (proposal); "record a task note" (direct) |
| **Limits** | Kinds of limit from a **fixed list** — value per action, total per task, number of actions per task, life of a task; the list is shared with advance approvals and widened by "only for these entities" (D-94) and "per period, across all tasks of the workflow" (D-95); their values are **settings** (D-79) | 50 million per task; the task expires after 2 hours |
| **Used by a person?** | Whether people may also use it in a chat | Yes, by purchasing staff |
| **Brief** | Instructions for the language model, with its language | "Group by supplier, respect minimum order quantities…" |

1. **Authority = the rights of the party represented ∩ the workflow.** For a person (in a chat): that person's rights ∩ the workflow, when one is used. For the organisation (woken by a reaction): the workflow alone, since the organisation holds rights to all its data. **A workflow only narrows**; it never opens what is closed to the party represented.
2. **Costs:** only business costs are enforced — value, number of actions, the life of a task — enforced by C4, since every action names its task (D-26); the totals are computed by C3 (D-100). The cost of the AI (tokens) is the outside platform's; v1 does not promise it.
3. **Limits and advance approvals**, along the graph–kernel boundary (D-51): **the kind of limit** is structure, in the workflow; **its value** is a setting in the kernel, with a default from the module; **the advance approval** for direct actions within those limits is given by the person who installs (D-23, as for reactions, D-80). Changing a limit is changing a setting: a reason, history, and named in any advance approval (D-79).
4. **The brief is only read by the agent.** No part of the system reads it as a command, and it grants nothing; every guarantee comes from the fences. "No form runs text" (D-52) holds.
5. **With a person present:** an agent used **within** a workflow (the Studio, a sales assistant) has the person's rights ∩ the workflow; with no workflow, the person's own rights, still through kinds of action. Approvals always come from the person's own door (D-26).
6. **Direct or proposal**, per kind of action in "may do": direct — recorded under the installer's advance approval, within the limits; proposal — waits for a person in the approvals base module (D-21).
7. **The responsible person** is named at installing (by default the installer, D-26) and kept as a setting. When a task ends or expires, they receive a summary through an outgoing mapping (D-81). **The summary is computed from the actions really recorded in the task, not written by the agent**; the agent may add a note.
8. **Every chat session within a workflow opens a task too**, so that limits per task and the summary apply when no reaction started it (found in case 5).

**Five fences:** (1) **only narrows**; (2) **no steps run by the system** — the brief is only read; (3) **an agent never changes its own workflow** — its limits, its responsible person, its version; C4 refuses an agent changing the settings of the workflow it runs; (4) **approvals never through the agent** (D-26); (5) **everything traceable** — every action names its task; every task names the reaction or request that started it and the version of its workflow.

**Four boxes.** (a) **Text:** the form above; conditions as formula trees. (b) **Check:** by the compiler — "may see" is a valid condition and the subject of the task is used only here; the kinds of action named exist; every limit is from the fixed list and points to a property carrying the setting marker with a default; **a workflow holds no kind of action that changes its own settings**, and none that freezes or installs modules. Per set: every reaction naming a workflow finds it; the cycle check of reactions counts what workflows write (D-80). Studio warning: a direct action with no limit. Against the previous version: **widening** — new kinds of action, wider reading, proposal turned direct — reported as a behaviour change and shown apart at installing. (c) **Structure:** per workflow — its read limits compiled as read rules; its kinds of action with direct or proposal; its limits with their settings; the reactions that wake it; **its list of MCP tools**. (d) **Doors:** C6 — the tools of a workflow; C12 — its read limits; C4 — kinds allowed, direct or proposal, limits per task; C7 — which workflow a task or permission belongs to; C5 and C11 — the workflow woken, the mapping for the summary; C10 — workflows and their widening at installing, the responsible person; agents — the card and the brief, as their letter of assignment; people — "what may this agent do?".

**The kind of example "the agent may or may not"** (D-77, gap 1): starting facts, a workflow, a task with its subject, then an attempt to read or an action → **direct**, **becomes a proposal**, **refused by a limit**, or **refused as outside the fence**. Examples prove only the fences; whether the agent does its task well is not provable by examples (part D).

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory | The purchasing agent woken by the reorder reaction | ✓ Reads only the items of its task; proposes orders that wait for a manager; reading salaries is closed; when the task expires midway, proposals already made stay and later actions are refused |
| 2 | Finance | A dunning agent drafting reminders suited to each customer | ✓ Messages needing judgement are proposals, sent through C11 after approval (D-27); the limit on actions per task prevents a flood |
| 3 | Building modules | A person builds a draft with an agent through the Studio | ✓ The person's rights ∩ the Studio; its "may do" holds C10's draft operations (corrected by D-89; first written here as kinds of action); freezing is impossible for the agent; expected results written by the agent stay proposals (D-77) |
| 4 | Settings | An agent woken by a reaction tries (a) to raise its own limit per task, (b) to change a reorder point | ✓ (a) refused by fence 3; (b) only if the advance approval names that setting (D-79) |
| 5 | Sales | Sari uses the workflow "sales assistant" in a chat | ✓ Sari may see margins, the workflow does not cover them, so the agent cannot; Sari approves a discount in her own app. *Found:* limits per task and the summary need a task → decision 8 |

Three goal questions: **held?** agents woken by reactions, agents used in a chat, the Studio, agents that propose, and agents acting directly within limits; deliberately not promised: the cost of the AI and whether an agent follows its brief — only the fences; **easy?** one card reads as a letter of assignment — may see what, may do what, up to how much, who answers; its limits are settings an organisation adjusts with no module of its own; **impact?** agents work safely with no person present; everything they do is traceable to its task and reason; the responsible person gets an honest summary, computed from what really happened.

**Deferred:** calling the agent platform → C11 (what the call carries decided by D-110: only the task and the permission); the one-time permission and tasks for chat sessions → C7; the list of MCP tools per workflow → C6; the quality of agents and testing briefs → part D; the learning loop → part D (Q-26).
