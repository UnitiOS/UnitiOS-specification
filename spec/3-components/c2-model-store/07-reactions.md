# C2 — Model store (the graph): Reactions

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Reactions

*(D-80)* Root question: **what must happen when something happens, or when a time comes?** The graph already states what is true (calculation rules) and what must not happen (constraints); a reaction states what must be **done**.

- **Three triggers**, from the two times: an **action** changes what is known; **time passes** while the facts stay; **knowledge arrives late** — a condition was true in the past and is learned now.
- **Everything the system can do reduces to an action through the write gate**, plus an outgoing effect when it leaves the system (D-22): telling someone outside an application, waking an agent, calling an outside system, recording facts.
- **Not reactions:** what can be computed — a status "overdue", depreciation (derived, `form/06` §2.1), a notice inside an application (D-22) — is a calculation rule; what must not happen is a constraint (settled in the log).
- **A reaction travels through many components** ([§2, main path 3](../../2-architecture.md#main-paths)): C3 keeps the condition as a timeline and reports its changes; C5 holds the clock and judges "from no to yes" (*D-189:* from anything not yes) (*changed by D-109*; before, C9 named the conditions an action touches and C5 detected the change); C4 records the reaction's action; C11 delivers what C12 releases to the recipient (*changed by D-110*; before, "C11 sends"); C7 gives a woken agent its one-time permission; C12 limits what the agent reads; C10 checks at freezing and installing. Most are not designed yet, so this decides **the form, and what those components need from the graph** (CLAUDE.md §8.12).

**Kept:** reactions proven in v1 first (D-16); outgoing effects as two facts, the body not stored (D-22); the installer's advance approval, the list of effects, and the baseline at installing (D-23); waking an agent with one task and a one-time permission (D-26); agents act through kinds of action (D-71); no form runs text, no AI inside a rule (D-52, D-73); a kind of example for every new form (D-77); main path 3 — a reaction runs after the action that set it off is stored, its actor is the reaction (*changed by D-94:* the actor is the system entity, the reaction its basis of authority) and its approver the installer, and a rejected action is not retried.

**The form.** It revises the form proposed in the [reactions paper test](../../../appendix/reactions-paper-test.md) §2.

| Part | Content | Example | Required |
|---|---|---|---|
| **Card** | Address, label, definition; the concept watched | "Propose a reorder", for every stock point | Yes |
| **Condition** | A yes/no rule in the ordinary rule language | projected stock < reorder point | Yes |
| **Consequence** | **One** thing to do, naming one of three: a **kind of action** (recording facts, a proposal included), an **outgoing mapping** (e-mail or an outside system), or an **agent workflow** (waking an agent); its parts filled by formulas | wake the workflow "purchasing agent" | Yes |
| **Once per** | When it may fire again | once per stock point, armed again when the condition becomes no | Default: per entity, while true. *D-189:* two forms — per entity, armed again only when no; or per key and period, a day, week, or month of the calendar, firing again while yes ([C5](../c5-reactions-and-clock.md#deciding-what-fires)) |
| **Late** | When it is learned that the condition was true in the past: *current only* / *fire marked* / *skip* | fire marked | Default: current only. *D-189:* their meaning in [C5](../c5-reactions-and-clock.md#deciding-what-fires) |
| **At installing** *(D-189)* | What is already yes at the cut: *baseline* / *fire existing* | fire existing, for a reminder of invoices | Default: baseline |
| **Gather** | A time window and a grouping key | 15 minutes, per supplier | No. *D-191:* only for waking an agent; a fixed window from the first firing; at the close, the members still yes ([C5](../c5-reactions-and-clock.md#gathering-and-waking-agents)) |

The acts the mechanisms record for a reaction — starting a task, the decision to send, its result — use base kinds of action in System (D-89). *D-190:* the consequence is given the entity watched, or the key of once per, and three values of the firing — `since`, `learned`, `late` — and is read at *T* = `since`; every installed module has a responsible person for its reactions ([C5](../c5-reactions-and-clock.md#a-reactions-own-action)).

Removed from the paper test's form:

| Before | Now | Why |
|---|---|---|
| `evaluate` (on actions, on time at a given hour) | **Derived by the compiler** | The compiler knows whether a condition depends on time; "not before 08:00" is written in the condition |
| Several consequences per reaction | **One consequence** | Simpler to check, record, and approve; two consequences are two reactions on the same condition |
| `tools` for the agent | The **agent workflow** | An agent's fences belong to workflows and kinds of action (D-26, D-71) |
| `call` an outside system | An **outgoing mapping** | D-27 |
| `notify role` | An **outgoing mapping** to e-mail or a notice channel | A notice inside an application stays a calculation rule (D-22) |

- *D-193:* the form is written in [the module text format](12-module-text-format.md#the-reaction); `fire_existing` holds only at the cut that adds or changes the reaction, and at resuming ([C5 closing](../c5-reactions-and-clock.md#closing)).
- **Late, gather, and at installing are fixed options** of the form (*at installing added by D-189*), not freely written; more come only with a new form version (D-61). Answers Q-12.
- **Five fences:** (1) **judges nothing** — the action of a consequence is judged by constraints, like a person's; (2) **no steps and no order** — one consequence; reactions connect only through facts, and their cycles are checked before installing; (3) **does not read the clock** — C5 holds it (`form/06` §2.7); (4) **never taken back** — a firing stays recorded; one set off by knowledge later corrected goes on a list for agents (paper test F8) — *D-192:* a reading of the evaluator, also on the responsible person's list; (5) **records facts only through a kind of action** — the Studio warns when what is recorded could be computed (paper test F1).
- **Approving reactions that record facts automatically** (answers Q-11): at freezing, the module owner, as for all content; at installing, the person who installs sees the list of all effects, with **automatic records shown apart**, and gives the advance approval by installing (D-23); at run time, constraints judge every action, and a change of a setting needs its name in the approval (D-79). No new role or rule.

**Four boxes.** (a) **Text:** the form above; formulas as trees (D-73). (b) **Check:** per module — the condition is yes/no; the consequence exists in the set and its parts fit; the keys of once per and gather make sense; late is one of the fixed options; examples of the kind "react" exist. **Per set**, when an application is frozen and when installing — **a cycle check**: reactions that record automatically must not set each other off without end; refused unless a person is in the loop (a proposal) or a limit per period is stated (CF-04). Studio warnings: recording what could be computed; a condition reading a setting at the asked time (D-79). Against the previous version: reactions added, changed, or removed are reported as behaviour changes. (c) **Structure:** per reaction — what its condition reads (the dependency index, both shapes of path, D-78); whether it depends on time and how — a moment that can be computed (a due date + 1 day) or periodic checking (paper test F7) (*sharpened by D-104:* C3 answers "when may this change" for every formula, so a moment can always be computed; periodic checking is left only if the evaluator's closing paper test disproves it; *proved by D-108*, on the condition that C5's clock gives *T* on its tick, so no periodic checking is needed); what its consequence writes. Per set — a map of reactions (reads → writes) for the cycle check, and the list of all effects. (d) **Doors:** C9 — which conditions read property *X*; C5 — the condition, its time plan, once per, late, gather, and consequence (*changed by D-109:* C3 reads which conditions read *X*, and the condition with its time plan, to keep it as a timeline; C5 keeps once per, late, gather, and consequence); C10 — the list of effects, the cycle check, and the reactions changed between two sets, for the baseline (CF-05); C4 — the kind of action of a consequence; C11 — the mapping named; agents and people — "what happens automatically in my organisation".

**The kind of example "react"** (D-77, gap 1; CF-02): starting facts, then an action or the clock run to a time → the reaction fires, with its consequence, or does not. Four variants must be writable: fires and does not fire; does not fire twice (once per); late knowledge; does not fire when a version is installed (the baseline). *D-192:* also that a firing goes on the list of firings set off by knowledge later corrected; *D-190:* the action expected stated and compared ([C5](../c5-reactions-and-clock.md#reactions-across-time)). Run in example kernels with a simulated clock (D-28); never sends anything.

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | Staged dunning: day 1 an e-mail; day 15 an e-mail and the collector told; paid on day 14 | ✓ Time only; the compiler computes "changes at due date + 1 day"; the payment cancels day 15 by changing the condition's timeline (C3; before D-109, through C9). Day 15 has two consequences, so two reactions on one condition |
| 2 | Inventory | Below the reorder point, an agent proposes purchases gathered per supplier | ✓ Returns from another author's module change the condition without knowing of the reaction. *Found:* a proposal whose condition no longer holds must be shown as such → decided by D-85: computed by C5 when read, never recorded (by C12, asking C3, since D-110) |
| 3 | Clinic | A critical lab result; the doctor on duty is told | ✓ The recipient is computed in the mapping. *Found:* the message holds a patient's personal data — **the content of an outgoing message must follow the recipient's read rules** → read rules (part C7) and C11 (decided by D-110: released by C12) |
| 4 | Inventory, finance | (a) A receipt of last month corrected; (b) a payment imported after the reminder was sent | ✓ (a) decided by late; (b) on the list of firings on knowledge later corrected, which needs **a firing log with both times** → C5 |
| 5 | Sales, two authors | Module A raises the price when the margin is low; module B lowers it when above a competitor | ✓ The cycle check refuses the pair; a way out is a proposal (a person in the loop) or once per day. Possible because kinds of action state what they write |

Three goal questions: **held?** notices, agents' proposals, calls to outside systems, automatic records, time, late knowledge, and assembly by many authors all have a way; steps in stages ("not approved in three days → escalate") are a condition with time; a sequence of steps is deliberately not held — it stays status, kinds of action, and several reactions; **easy?** one reaction reads as one sentence, "when this happens, do that", the other parts have defaults, and people and agents can see a list of everything that runs automatically; **impact?** an organisation's automation becomes readable, checkable before installing (cycles, the list of effects), and explainable afterwards ("why did this happen?"), and late knowledge is handled openly instead of silently wrong.

**Deferred:** "stale" proposals → decided by D-85 (computed when read, never recorded; by C12, asking C3, since D-110 — before, C5); the content of outgoing messages under the recipient's read rules → decided by D-110: released by C12, with the recipient as reader ([§2, main path 6](../../2-architecture.md#main-paths)); a firing log with both times → C5.
