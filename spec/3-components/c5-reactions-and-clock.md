# C5 — Reactions and clock

*Component file, started 1 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — holds the clock and decides what fires, from the changes of conditions the evaluator reports (D-109). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 3, steps 1 – 2. Its place in the order of work, after the read gate: D-91, D-186.*

## Specification

What is already decided of reactions and the clock and not yet taken up by a part below stays where it was decided — [the graph's reactions](c2-model-store/07-reactions.md#reactions) (D-80), [the evaluator, knowing what changed](c3-evaluator.md#knowing-what-changed) (D-108, D-109), [§2 Main paths](../2-architecture.md#main-paths) (D-94, D-110), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

### Concept and boundaries

*(D-187)* Root question: **what makes the system act on its own initiative, and who answers for it?** Its role in one sentence: **C5 decides that something must happen; the write gate decides whether it may.**

| # | Discipline |
|---|---|
| 1 | **Not a judge.** The system has three crossings, each with one judge (§2 rule 1); C5 is none of them. It stands as a door for the system's own initiative: every decision it takes enters as facts through the write gate — the reaction's own action (path 3), judged by constraints like a person's (D-80, fence 1) |
| 2 | **It never runs a formula.** What it needs computed it asks of the evaluator through declared doors (§2 rule 7): the changes of conditions (door 12), the values that fill a consequence, the totals read before waking an agent (door 4). It judges no meaning, reads no read rule of a recipient (D-110), and delivers nothing (C11) |
| 3 | **It decides from the times in the kernel, never from when it happened to look.** A condition yes since 1 Nov is decided as yes since 1 Nov, whether C5 sees it at 00:00 or at 00:07. **Knowledge arrived late** when a change begins at a *T* before the recorded time of the action that taught it — not before the tick C5 had reached. So a run that is slow, repeated, or resumed after a crash decides the same (determinism, [§2 Main paths](../2-architecture.md#main-paths)) *Changed by D-193:* late when a change begins before the start of the day on which the action was recorded ([closing](#closing), gap 1). |
| 4 | **"How far it has run" moves forward only when everything before it is decided and recorded.** After a crash C5 resumes from it; a firing decided again gets the first result, by its request key (D-97, case 6). What C5 keeps may be lost: what matters is already facts |
| 5 | **One per kernel, in every kind of kernel** — the main kernel by the real clock, scenarios and examples by a simulated one (D-28); whether reactions run in a scenario is [part B](#discussion-plan). **Not a workflow engine:** no steps and no order (D-80, fence 2); "escalate when not approved in three days" is a condition with time *D-188, D-193:* reactions run in a scenario, nothing leaving; a test kernel as the main one, to test destinations. |

**Tested on four cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | 100 invoices become overdue at 00:00; C5 crashes at 00:05 after 40 reminders | ✓ Resumed from how far it had run: 40 get the first result, 60 are sent; none lost, none twice (discipline 4) |
| 2 | Clinic | A critical lab result recorded at 10:00; under load, C5 looks at 10:03 | ✓ The condition is yes from 10:00, decided as when not under load (discipline 3); why the doctor was told at 10:03 stays visible |
| 3 | Inventory | A reaction proposes a purchase, its quantity a formula; a budget constraint refuses | ✓ The quantity computed by the evaluator; the write gate refuses; the rejection recorded, the responsible person told, no retry (disciplines 1, 2; path 3) |
| 4 | HR | "A contract ends within 30 days → remind the manager"; no action, only time passing | ✓ A tick reaches a point of the timeline; no schedule kept (D-109) |

### The clock and "now"

*(D-188)* Root question: **where does "now" come from, and is it the same everywhere in a kernel?** Before, "now" was taken in four places — the recorded time (C4), the default *T* of a reading (C6), the time of reading of the read gate (C12, D-182), and the tick (C5); in the main kernel all followed the wall clock, in a scenario it was not said.

1. **One clock per kernel, held by C5; every "now" in that kernel is read from it** — the recorded time, the default *T* of a reading and the default valid time — *D-196:* the latter given by the write gate, equal to the recorded time ([C6](c6-doors-in.md#writing-in)) — the read gate's time of reading, and the ticks. **The write gate still gives the recorded time**, read from this clock, and it never goes back (D-43, D-48). The main and test kernels run by the real clock; an example kernel by the clock its steps set, its recorded times as its examples state them (D-88).
2. **The clock is read in two ways.** **The instant**, for readings and for recording: a payment recorded at 10:00:37 is seen by a question at 10:00:40. **The tick**, only for changes of conditions caused by time passing (D-108): **one minute, on the whole minute**, fixed in v1. *D-243:* a firing set off by an action ≤ 5 seconds; by time, the next tick + 5 seconds ([§6](../6-implementation.md#targets-and-failure-criteria)). Changes caused by an action do not wait for a tick.
3. **A scenario's clock is the real clock plus a shift that only grows.** Its creator moves it forward ("jump to 1 January"), **never back**; to go back, a new scenario is made. So a scenario's recorded times never go back, and "knowledge arrived late" ([concept](#concept-and-boundaries), discipline 3) holds inside it.
4. **Reactions run in a scenario.** Their decisions are recorded inside it; **nothing leaves** — the doors out refuse every effect from a scenario, and no agent is woken (D-57, D-105). Stated openly: a scenario shows what the system would decide, not what people and agents would then do. The limits per period count as in reality (D-95, D-105). *Changed by D-193:* a scenario's firings use none of a workflow's limits, which count only the main kernel (D-105); more in [the closing](#closing), gap 7.
5. **Rights in a scenario are judged by the main kernel, at the real now** — *a sharpening of the read gate, named openly, since it is closed:* a scenario's facts and clock never widen what anyone may see ([C12, how it judges](c12-read-gate.md#how-it-judges)); a scenario inherits its creator's rights (D-25).

**Tested on five cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | A payment recorded at 10:00:37; the balance asked at 10:00:40 | ✓ Seen: readings use the instant (point 2) |
| 2 | Clinic | A critical lab result recorded | ✓ The reaction fires at once, not at the next whole minute: changes caused by an action wait for no tick (point 2) |
| 3 | Inventory, training | A scenario jumped to January; staff record a receipt dated 20 December | ✓ Knowledge arrived late inside the scenario; reorder proposals appear in it; no e-mail leaves (points 3, 4) |
| 4 | HR | Budi makes a scenario, adds "Budi is head of HR", and asks salaries | ✓ Closed: rights judged by the main kernel (point 5) |
| 5 | Any | A scenario's creator tries to set its clock back | ✓ Refused; a new scenario instead (point 3) |

### Deciding what fires

*(D-189)* Root question: **of all the changes of conditions the evaluator reports, which make something happen?** A condition has four honest values — yes, no, empty, not computable (D-104). *Found in the draft* ([hole 8](../../test/Q-15-module-format/format.md#holes-of-the-reaction)): a condition "overdue by a day or more", with nothing rounded, went from not computable to yes **3,200 times in one day**.

1. **A reaction fires when its condition becomes yes from anything not yes, and is armed again only when it becomes no.** Empty or not computable never arms it again. Data missing and then filled fires once, since the need is real (a reorder); a condition that flips between yes and not computable fires once. *Answers hole 8.*
2. **By cause** (C3 door 12): **an action** and **time reached** fire; **a redaction never fires** — it changes what can be read, not the world nor what is known of it; **a new module set** (the cut) follows **the baseline**: what is already yes at the cut does not fire (D-23).
3. **A choice per reaction: "fire for what is already yes at installing"** (`at_install`: `baseline` by default, or `fire_existing`). Before installing, the person sees how many would fire — "37 invoices now" (C10). *Answers hole 15.* *D-193:* only at the cut that adds or changes the reaction, and at resuming ([closing](#closing), gap 4).
4. **Once per, two forms only:**

| Form | Meaning | Example |
|---|---|---|
| **Per entity** (default) | Fires once, armed again when the condition becomes no (point 1) | A reorder proposal per stock point |
| **Per key and period** | At most once per key in each period; **a period is a day, a week, or a month of the calendar**, in the organisation's time zone, as the agents' limits per period (D-95, point 6); **still yes when a new period starts, it fires again** — "remind every day while overdue" | Once per warehouse per day |

A key with no period is refused: its meaning would be unclear. *Answers holes 1 and 2.* *D-193:* a period by *learned*; a key yes when some entity of it is yes ([closing](#closing), gap 6).

5. **The three choices of late** — knowledge arrived late when a change begins before the recorded time of the action that taught it ([concept](#concept-and-boundaries), discipline 3):

| Choice | Fires when |
|---|---|
| **Current only** (default) | The value **at the recorded time** of the action became yes — as if it became yes now. A correction of last month that leaves stock safe today does not fire |
| **Fire marked** | Yes in the past, **even if no longer yes now**, marked late with both times — a critical lab result entered two days late |
| **Skip** | Never, for knowledge arrived late — for what matters only live |

*Answers hole 11, and what "current only" means for a correction learned late (D-161).*

6. **For the condition of a reaction, the Studio does not advise guarding an optional value with `exists`**: a missing value shows on the list of conditions that cannot be computed (D-109, point 7), where it is seen; guarded, it turns silently into no. An author may still guard on purpose. *Resolves the conflict found by D-108.*
7. **In an example, the starting facts are the baseline**: a reaction fires only for the action or the clock run in the example's steps, as at installing. *Answers hole 7.*

**Added to the evaluator's door 12, named openly:** for the form "per key and period", C5 asks **which entities are yes at the start of a period** — a reading of the timelines the evaluator already keeps, not a new duty ([C3](c3-evaluator.md#the-evaluators-doors)).

**Tested on six cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | "Overdue by a day or more" flips between yes and not computable 3,200 times a day | ✓ Fires once (point 1) |
| 2 | Inventory | A reorder point missing for a week, then filled while stock is already low | ✓ Fires once; while missing, the condition shows on the list that cannot be computed (points 1, 6) |
| 3 | Billing | A reminder installed while 37 invoices are already overdue | ✓ By default none fire; with `fire_existing` 37 fire, the count shown before installing (point 3) |
| 4 | Warehouse | 12 items of one warehouse go low in a day; "tell the manager once per warehouse per day" | ✓ One notice that day; still low the next day, one more (point 4) |
| 5 | Clinic, inventory | (a) A critical lab result entered two days late, the patient normal now, "fire marked"; (b) a receipt of last month corrected, stock safe today, "current only" | ✓ (a) Fires, marked late; (b) does not fire (point 5) |
| 6 | Privacy | A customer's address redacted; the condition "address missing" becomes yes | ✓ Does not fire: its cause is a redaction (point 2) |

### A reaction's own action

*(D-190)* Root question: **when a reaction fires, what exactly is recorded, and who answers when it goes wrong?** **Kept:** the actor is the system entity, the reaction its basis of authority, the approver the installer of the version (D-94, D-23); a rejected action is not retried (path 3). *Found while checking:* the request key of D-97 — the reaction, the action that set it off, the time of the condition — names no entity, so one import making 30 stock points low would give 30 firings one key, and 29 would get the first result.

1. **Every installed module has a responsible person for its reactions** — a setting named at installing, by default the installer, changed under its rule like any setting (D-79), as a workflow's (D-83, D-169). A reaction that wakes an agent uses its workflow's responsible person. *D-197:* the same person is told when a message coming in through the module's incoming mappings is rejected ([C6](c6-doors-in.md#messages-from-outside)). **When that person's login has ended**, what they are told goes to the administrators until someone takes over their place ([C7, "take over"](c7-identity.md#closing)).
2. **"Told" means: on that person's list of things to handle**, served by the doors and released like an answer ([C12 closing](c12-read-gate.md#closing), gap 5) — rejections of the system's actions under their responsibility, and the facts "failed" and "not sent" — **grouped per reaction and cause, with a count**. In v1 **no message is sent about a failure**; an organisation that wants an e-mail adds an ordinary reaction on the facts "failed" or "not sent". So 800 rejections are one line, and a notice that fails cannot set off another. *D-239:* **"my list" is the one place for what asks a person to act** — also proposals waiting, summaries of attacks, conditions that cannot be computed, a paused module, a withdrawn version still installed ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)).
3. **A firing has two times: *since*** — when the condition became yes — **and *learned*** — the recorded time that taught it, or the point a tick reached. **The valid time of a reaction's own action is *since***; for a late firing under "current only", *since* is *learned* ([deciding what fires](#deciding-what-fires), point 5). **The formulas of the consequence are read at *T* = *since*, *R* = the position of the decision**, and may read three values of the firing: `since`, `learned`, and `late`. *Answers holes 4, 5 (the valid time), and 10.* *Changed by D-193:* a consequence that records facts is read at the position of the change that set it off; a message's content at the position of its decision ([closing](#closing), gap 2).
4. **The reason is filled in by the system**: the reaction and "yes since …". **The request key is the reaction, the entity — or the key of once per — and *since*, or the start of the period** for once per key and period. *Sharpens D-97, case 6; answers hole 5 (the reason).*
5. **What the consequence is given:** the entity watched — or the key, for once per key and period — and the three values of the firing; what else it needs it reads from the entity, as a reminder reads the customer from its invoice. *Answers hole 14.*
6. **In an example, the action expected is stated by hand; the example kernel computes the action, and the two are compared** — so an example tests the formulas of the consequence. *Answers hole 9.*

**Tested on six cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | Late interest recorded automatically for an invoice overdue since 1 November | ✓ Its valid time 1 November, though C5 saw it at 00:07 (point 3) |
| 2 | Clinic | A critical lab result of the 8th entered on the 10th, "fire marked" | ✓ The message shows the value of the 8th and says "learned 2 days late" (point 3) |
| 3 | Purchasing | One import of 500 receipts makes 30 stock points low | ✓ 30 firings, 30 keys; with the old key, one (point 4) |
| 4 | Billing | An e-mail not sent for a closed part; 800 rejections at an agent's limit | ✓ Two lines on Sari's list: "not sent", "rejected ×800" (points 1, 2) |
| 5 | HR | Andi, responsible for a module's reactions, leaves; his login ended | ✓ The administrators see his list until Budi takes over (point 1) |
| 6 | Example | "Record interest" states the action expected | ✓ Computed and compared; a wrong formula fails the example (point 6) |

### Gathering and waking agents

*(D-191)* Root question: **how does one agent handle many firings at once, and what happens when it may do no more?** **Kept:** gather is a time window and a grouping key (D-80); a woken agent gets one task and a one-time permission (D-26); limits per period across all tasks of a workflow (D-95, point 6).

1. **A window opens at the first firing of its key and closes a fixed length later** — never sliding, or a steady stream of firings would never close it. Measured in the kernel's times (*learned*), by the clock's ticks ([the clock](#the-clock-and-now)).
2. **At the close, the group holds the members whose condition is still yes**; members fired marked late stay. A group left empty wakes no one. C5 has seen those changes already; it asks nothing more.
3. **One group is one firing:** its *since* is the close; its request key the reaction, the key of the group, and the opening of the window ([a reaction's own action](#a-reactions-own-action), point 4). The agent is given the key and the list of members, each with its `since`, `learned`, `late`. *Answers hole 12.*
4. **Gathering is only for waking an agent.** A list sent each morning — the overdue invoices to their collector — is a reaction on the collector, **once per key and period** ([deciding what fires](#deciding-what-fires), point 4), the list in its content; facts are recorded per entity. *Answers hole 3: as the draft takes it.*
5. **An agent at its limit for the period is not woken** — the count read from the evaluator before waking (D-95, case 2). The firing is recorded as **"not carried out", with its reason "limit reached"** — *D-226:* the code `actions_per_period` ([§4](../4-cross-cutting.md#the-catalogue-of-codes)) — a base kind of action in System — and the responsible person sees one line with a count ([a reaction's own action](#a-reactions-own-action), point 2). **It is not held for later**: a reaction that should try again is written once per key and period. So no hidden queue must be kept right, and every decision is recorded ([concept](#concept-and-boundaries), discipline 4). *Changed by D-193:* C5 starts at most as many tasks in a period as the workflow's limit of actions, counting the tasks started; oldest *since* first ([closing](#closing), gap 3).

**Tested on four cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | Six items of supplier A go low between 10:00 and 10:12; one is safe again at 10:08 | ✓ At 10:15, one task with five items (points 1 – 3) |
| 2 | Purchasing | An item goes low every two minutes all morning | ✓ A task every 15 minutes; windows close on time (point 1) |
| 3 | Billing | Overdue invoices listed to their collector each morning | ✓ A reaction on the collector, once per day, no gathering (point 4) |
| 4 | Billing | 1,000 invoices overdue; the agent's limit 200 actions a day | ✓ Past the limit, "not carried out", one line with a count on Sari's list; tomorrow those still overdue fire again, once per day (point 5) |

### Reactions across time

*(D-192)* Root question: **what happens to reactions as modules change, pause, and knowledge is corrected?** **Kept:** a firing is never taken back, and one set off by knowledge later corrected goes on a list (D-80, fence 4); a module used by facts cannot be uninstalled (CHANGE-17, D-169); when derived storage is rebuilt, the evaluator rebuilds the timelines at the position C5 still needs — how far it has run ([concept](#concept-and-boundaries), discipline 4) — then follows forward (D-117).

1. **Pausing is per installed module**, a setting of the base module System, changed under its rule (D-79). While paused, its reactions do not fire and its workflows are not woken; a reaction of another module that would wake one records **"not carried out: paused"** ([gathering](#gathering-and-waking-agents), point 5). **Resuming is as installing:** the choice `at_install` holds, and the count is shown before resuming ([deciding what fires](#deciding-what-fires), point 3). *Answers D-169.* *D-245:* while an organisation's writing is closed, its reactions stop likewise and resume from where they were [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section). *D-239:* while paused, **one standing item on the module's responsible person's "my list"** ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)).
2. **A window open at a cut closes at the cut** and fires under the version it opened in — dropped, the items already low would never be handled, since the baseline does not fire them again. **At a pause, open windows are dropped.** *Changed by D-193:* recorded under the new set if the reaction is still in it; dropped if removed ([closing](#closing), gap 5).
3. **The firing log is read from the facts; there is no second store.** A reaction's own action has *since* as its valid time ([a reaction's own action](#a-reactions-own-action), point 3); **it also carries `learned` and `late`** as parts. "Why was this customer e-mailed on 3 November?" is answered from the facts, and the content can be produced again (D-107).
4. **The list of firings set off by knowledge later corrected is a reading of the evaluator**: the firings whose condition, as known now, was not yes at their *since* — from the timelines it keeps, as the list of conditions that cannot be computed (D-109, point 7). Shown on the responsible person's list of things to handle, and to agents through the read gate; not a fact, and nothing is taken back. **An example may state that a firing goes on it.** *Answers hole 13.*

**Tested on five cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Retail | A loyalty module no longer used, kept since facts use it, is paused; resumed three months later, 2,000 members already yes | ✓ No reminders while paused; at resuming the baseline by default, the count shown (point 1) |
| 2 | Purchasing | A window opens at 10:05; at 10:10 a version changing the reorder reaction is installed | ✓ The window closes at 10:10 and the agent is woken under the old version; no item missed (point 2) |
| 3 | Audit | "Why was this customer e-mailed on 3 November?" | ✓ From the facts: the reaction, yes since 1 November, not late; the content produced again (point 3) |
| 4 | Billing | A reminder sent on the 5th; a payment dated 31 October imported on the 7th | ✓ The firing goes on the list; Sari sees it and may apologise; nothing taken back (point 4) |
| 5 | Example | An example states that a firing goes on the list of corrections | ✓ Writable and checked (point 4) |

### Closing

*(D-193, 1 Dec 2026)* By the plan's closing: a blind paper test, a consistency check, a comparison with the plan, and the form of a reaction brought into the specification ([CLAUDE.md](../../CLAUDE.md) §8, rules 11 and 14).

**The blind paper test.** Nine cases, their expected results written before the test and hidden: staged dunning with a payment learned late (finance); a gathered purchasing agent across a cut (inventory); a lab result entered two days late (clinic); a condition flipping 3,200 times a day; a training scenario a month ahead, with an attempt to widen rights and to set the clock back; a crash after 40 of 100 reminders; `fire_existing` at installing and a paused module resumed; once per warehouse per day and a redaction; 1,000 invoices against an agent's limit (billing). A fresh agent traced them by a copy of the specification and the standard's normative text. **Six held as expected; three did not, and the agent was right:** almost every action counted as late ([concept](#concept-and-boundaries), discipline 3); the check of an agent's limit before waking let 1,000 tasks open, since the limit counts the agent's actions and none had been taken at 00:00 ([gathering](#gathering-and-waking-agents), point 5); a window closed at a cut was recorded under a version no longer installed ([across time](#reactions-across-time), point 2). It reported 23 findings and 4 promises.

| Sort | Count | What was done |
|---|---|---|
| **Texts unclear or left behind** | 4 | Fixed in their places, marked D-193: "from no to yes" read as "from anything not yes" (D-189); door 12 gives one entry per point of a timeline reached, in order, never net; a window closes at its opening plus its length, decided at the first tick at or after; an example kernel's system entity is only a name (D-88) |
| **Gaps and contradictions decided** | 19, in 9 groups | Below |
| **Promises** of components not designed | 4 | In their notes: C6 — the default times from the kernel's clock, the door that moves a scenario's clock, serving the list of things to handle, members of a group with their three values; C11 — send once keyed by the decision, refuse effects from a scenario (*answered by D-208, D-211*); the graph's part D — how a woken agent receives a group, the list of corrections for agents; the outside agent platform carrying the one-time permission stays an assumption (D-26) — *checked by D-212:* not in one call on Claude Managed Agents; a key per workflow for such platforms ([C11](c11-doors-out.md#waking-agents)) |

**The gaps decided:**

1. **Knowledge arrived late when a change begins before the start of the day, in the organisation's time zone, on which the action that taught it was recorded.** A fact dated today is not late; a lab result entered two days later is. It still never depends on when C5 looked. *Changes discipline 3 of [the concept](#concept-and-boundaries).*
2. **The formulas of a consequence that records facts are read at the position of the change that set the firing off** — known before the action is recorded, so a firing decided again after a crash computes the same parts, and its request key is never an error at the door (D-97). The content of a message stays computed at the position of its decision (D-107). *Changes point 3 of [a reaction's own action](#a-reactions-own-action).*
3. **An agent's limit.** **In one period C5 starts at most as many tasks for a workflow as its limit of actions**, counting the tasks started from the facts at the position of the change; the rest are recorded "not carried out: limit reached". The write gate still stops actions past the limit (D-95). **Within a tick, firings are taken oldest *since* first**, then by identifier. *Stated openly:* the same entities may come first day after day; the count of what was not carried out is on the responsible person's list, so the limit can be raised. *Changes point 5 of [gathering](#gathering-and-waking-agents).*
4. **Installing and resuming.** `fire_existing` holds **only at the cut that adds or changes the reaction, and at resuming** — not at every installation, or each upgrade would remind every overdue invoice again; such a firing has *since* = *learned* = the cut or the resuming, and is not late. **The request key names the reaction by its address**, not its version. **An entity made yes by the baseline or by a redaction counts as fired**: armed again only when no. The count before resuming is shown by C10, as before installing. *Sharpens [deciding what fires](#deciding-what-fires), points 2 – 3, and [across time](#reactions-across-time), point 1.*
5. **A window open at a cut closes at the cut and is recorded under the new set**, if the reaction is still in it, by its address; if it was removed, the window is dropped. *Changes point 2 of [across time](#reactions-across-time):* the approval of a version holds only while it is installed (D-23, D-167).
6. **Once per key and period:** a firing's period is that of its *learned*; **a key is yes when some entity of that key is yes**, not counting one made yes by a redaction; its *since* is when the key first became yes in the period, or the period's start for a firing again. *Sharpens point 4 of [deciding what fires](#deciding-what-fires).*
7. **Scenarios.** What is yes when a scenario is made is its baseline. A jump of its clock is one tick holding every point crossed, in order — a reaction once per day fires for each day crossed. The clock is moved through the doors by those who may write in the scenario, and the move is a fact of the scenario. An e-mail or an agent refused in a scenario: the decision recorded, no result, no one told. **Writing in a scenario follows the scenario's facts**; only reading is guarded by the main kernel ([the clock](#the-clock-and-now), point 5). **A scenario's firings use none of a workflow's limits**, which count only actions in the main kernel (D-105). A test kernel runs reactions as the main kernel does, its effects only to test destinations (D-40). *Changes point 4 of [the clock](#the-clock-and-now).*
8. **A module's message to the organisation's own person** — the doctor on duty — **follows "not sent" when a part is closed**, as to a recipient outside; "released like an answer" is only for the notices of the system's own mechanisms — a workflow's summary, the notice "not sent", the list of things to handle. *A sharpening of the read gate, named openly* ([C12 closing](c12-read-gate.md#closing), gap 5).
9. **A late message's recipient is read at *since*,** as the rest of the consequence; to reach whoever holds the role now, the author reads it at `learned` (`at`). The Studio advises it for a reaction marked `fire_marked`.

**The form of a reaction enters the specification** — [the module text format](c2-model-store/12-module-text-format.md#the-reaction), with its example of the kind `react`, from the draft, changed by D-189 – D-193.

**Compared with the plan:** every decision falls within parts A – F; three decisions of parts A, E, and F were wrong and are changed openly above. Nothing widens the system: the new kind of action "not carried out" and the settings of a module's reactions sit in System, which may only grow (D-84). **Reactions and clock are closed.**

## Open

No open question is held here yet.

### Discussion plan

Agreed by Fareza on 1 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard has no reactions and its rules do not read "now" (`form/06` §2.7), so the choices here are the system's; the form of a reaction is proposed to the standard once proven (CF-01 – CF-05). **Boundary:** C5 holds the clock and decides what fires; it does not compute conditions or know when they change (C3), judge or record actions (C4), release content (C12), deliver (C11), give a woken agent its permission (C7), or check reactions at freezing and installing (C10, the graph). **Touched only at its boundary:** the recorded time — the write gate's; the default time of a reading — the doors in (C6); an entity that repeats in a consequence — the kinds of action ([hole 6 of the reaction](../../test/Q-15-module-format/format.md#holes-of-the-reaction)).

**The form of a reaction** enters the specification with this design (D-152): each part answers the holes of [the draft](../../test/Q-15-module-format/format.md#holes-of-the-reaction) that fall in it, and the closing brings the form in whole.

| Part | Main question | Holes of the draft |
|---|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-187)**; see [Specification](#concept-and-boundaries) | — |
| **B. The clock and "now"** | **Decided (D-188)**; see [Specification](#the-clock-and-now) | — |
| **C. Deciding what fires** | **Decided (D-189)**; see [Specification](#deciding-what-fires) | 1, 2, 7, 8, 11, 15 |
| **D. A reaction's own action** | **Decided (D-190)**; see [Specification](#a-reactions-own-action) | 4, 5, 9, 10, 14 |
| **E. Gathering and waking agents** | **Decided (D-191)**; see [Specification](#gathering-and-waking-agents) | 3, 12 |
| **F. Reactions across time** | **Decided (D-192)**; see [Specification](#reactions-across-time); "current only" for a correction learned late answered by D-189 | 13 |
| **Closing** | **Done (D-193)**; see [Closing](#closing) | — |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| The form of a reaction: three triggers; card, condition, one consequence, once per, late, gather; five fences — judges nothing, no steps, does not read the clock, never taken back, records only through a kind of action; approving automatic records; the four boxes; the kind of example "react", run with a simulated clock | [C2 reactions](c2-model-store/07-reactions.md#reactions) (D-80) |
| Conditions kept by the evaluator as timelines of their honest value; door 12 returns their changes in order, one entry per action and per tick, never net, each with its cause; C5 keeps no schedule; the evaluator never knows "now" | [C3 knowing what changed](c3-evaluator.md#knowing-what-changed) (D-109) |
| The clock gives *T* only on its tick, so "when may this change" always has a bound | [C3](c3-evaluator.md#closing) (D-108) |
| The list of conditions that cannot be computed: a reading of the timelines, kept by the evaluator | [C3 knowing what changed](c3-evaluator.md#knowing-what-changed), point 7 (D-109) |
| The reaction path: it runs after the action that set it off is stored; its own action recorded through the write gate, the actor the system entity, the reaction its basis of authority, the installer's advance approval; a rejected action not retried | [§2 Main paths](../2-architecture.md#main-paths), path 3 (D-94, D-110) |
| A reaction's own action carries a request key derived from its firing | [C4](c4-write-gate.md) (D-97, case 6) |
| Agents' limits, also per period across all tasks of a workflow; tasks opened only by mechanisms | [C4 agents](c4-write-gate.md#agents-and-workflows-at-the-gate) (D-95) |
| Outgoing effects as two facts, the body not stored; the content released by the read gate at the position of the decision, with the recipient as reader; a closed part — not sent, recorded, the responsible person told; C11 sends once — *made precise by D-208:* once where the recipient can tell, otherwise "outcome unknown" | [§2 Main paths](../2-architecture.md#main-paths), path 6 (D-22, D-110); [C12](c12-read-gate.md#messages-out-and-exports) (D-184) |
| Notices to the organisation's own persons released like answers, never stopped | [C12 closing](c12-read-gate.md#closing) (D-186) |
| Installing: the list of effects, the installer's advance approval, the baseline at the cut | [C10](c10-module-lifecycle.md) (D-23) |
| "Does the condition still hold", when a proposal is read: the read gate's, asking the evaluator | [§2 Main paths](../2-architecture.md#main-paths), path 4 (D-85, D-110) |

### From the architecture discussion

Moved from §2 when this file was created (1 Dec 2026).

- **From the write gate (D-97, case 6):** a reaction's own action carries a request key derived from its firing — the reaction, the action that set it off, the time of the condition — so that a firing repeated after a restart gets the first result. *Sharpened by D-190:* the reaction, the entity or key, and *since* ([a reaction's own action](#a-reactions-own-action)).
- *Answered by D-191* ([gathering and waking agents](#gathering-and-waking-agents)). **From the write gate (D-95, case 2):** when a workflow's limit per period is reached, reactions should not wake its agent again in that period — the count is a computed value, readable before waking — and the responsible person is told once, not once per rejection.
- **From the evaluator (D-104):** a condition not computable or empty does not fire, **and goes on a list of conditions that cannot be computed**, for the installer and agents; "does it still hold" not computable shows as "cannot tell"; C3 answers "when may this change" for every formula, so C5 schedules instead of checking periodically, and asks again when C9 names a new fact. *Changed by D-109:* C3 keeps conditions as timelines and C5 keeps no schedule.
- **From the evaluator (D-107):** the list of conditions that cannot be computed is kept by C5; the evaluator only answers, with its reason. *Changed by D-109:* kept by C3, as a reading of the timelines of conditions.
- **From the evaluator (D-108):** **the clock gives *T* only on its tick**, so that "when may this change" always has a bound — at worst the next tick; the size of the tick is decided here. A condition whose bound is only the next tick is checked at every tick, and is shown before installing. **The list of conditions that cannot be computed conflicts with the Studio's warning** to guard optional values with `exists` ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)): a guarded condition turns a missing value into a silent "no" — to be resolved here, with the Studio's quality rules (*resolved by D-189:* not advised for the condition of a reaction). Whether reactions run in a scenario kernel is decided here — *answered by D-188:* they run, and nothing leaves; the tick one minute.
- **From the evaluator (D-109):** C5 **holds the clock and decides what fires**; detecting when a condition changes is C3's ([knowing what changed](c3-evaluator.md#knowing-what-changed)). C5 asks C3's door 12 with the position and the tick it reached, and gets the changes of the timelines of conditions in order, one entry per action and per tick, each with its cause — an action, time reached, a new module set, or a redaction. C5 keeps no schedule. *Decided by D-189* ([deciding what fires](#deciding-what-fires)). **Material, before** — the treatment per cause: proposed that a redaction does not fire, since it changes neither the world nor what is known of it, only what can be read; and that "not computable → yes" fires as "no → yes" does, since the need is real (a reorder).
- **From the closing of the read gate (D-186):** who is told when a reaction's message is not sent, since a reaction has no responsible person of its own, and by which channel the notice goes. *Answered by D-190:* the module's responsible person for its reactions, on their list of things to handle.
- **From the read gate (D-182):** the reader's rights are judged now, one time of reading for a whole request; for a message out, at the position of the decision to send ([C12](c12-read-gate.md#how-it-judges)). Which "now" a reader in a scenario with a simulated clock uses — *answered by D-188:* rights judged by the main kernel, at the real now.
- *Answered by D-188* ([the clock and "now"](#the-clock-and-now)). **From the boundary review (7 Nov 2026) — who owns "now":** it is taken in three places — the recorded time (C4), the default *T* of a reading (C6, main path 2), and the tick (C5). In the main kernel all three follow the wall clock; in a scenario with a simulated clock ("one month ahead", to train staff) it is not said which "now" a reader there uses. *Proposed by Claude, for the shape:* one source of "now" per kernel, the clock, used by readings and reactions; the recorded time stays the write gate's, since it is the order of knowledge, not the time of the world.
- **From the end-to-end scenario of the boundary review (7 Nov 2026), not decided — the baseline at installing** (D-23) keeps a new version from a flood of firings, but then invoices already overdue when a reminder reaction is installed are never reminded: right against a flood, wrong for billing. *Proposed by Claude:* perhaps a choice per reaction, such as "fire for what is already yes at installing", shown before installing. *Decided by D-189:* `at_install`, the count shown before installing.
- **From the crossings and triggers (D-110):** C5 decides what fires and has it recorded through C4; what is sent follows as main path 6. C5 needs **no read rules of recipients**, and **"does the condition still hold" is not C5's** — C12 asks C3 for it when a proposal is read (changes D-85).
- **From the joint session, part S2 (D-117):** when derived storage is rebuilt, the evaluator rebuilds the timelines of conditions **at the position C5 still needs**, then follows forward, so that no change of a condition is skipped ([C3 notes](c3-evaluator.md#for-the-joint-session-on-storage-and-speed)).
- **The form of a reaction is decided in [C2](c2-model-store/07-reactions.md#reactions)** (D-80); the form in the paper test below is an earlier proposal. *Answered by D-192:* read from the facts ([reactions across time](#reactions-across-time)). Left to C5: **a firing log with both times** — the basis of once per, of auditing, and of the list of firings set off by knowledge later corrected. *From the end-to-end scenario of the boundary review (7 Nov 2026):* every firing is already recorded in the kernel as the reaction's own action (main path 3), so the log may be read from those facts rather than kept as a second store — to be decided here.
- **The problem:** the graph can write the flows and logic for reactions, but events go into the kernel, and the kernel knows nothing about the graph. The PoC had no reactions; other systems usually hard-code them. See [log](../../log.md#settled--do-not-revisit) for what is and is not new.
- **The bridge is half there:** the gate already reads the graph at every action. A constraint refuses when its condition changes from *yes* to *no*; a reaction carries something out when its condition changes from *no* to *yes*. The kernel does not need to learn the graph: the bridge is the **gate** (for actions) plus a **time scheduler** (for time). *Changed by D-109:* the bridge is the evaluator, which keeps conditions as timelines; C5 holds the clock.
- **Paper test** ([appendix](../../appendix/reactions-paper-test.md)): an enterprise distributor, seven scenarios, all passed on paper. Main findings:
  - F1 — most ERP automation is really computed values plus constraints (CALC-5); reactions are only for things that must *happen*: notifying, proposing, calling an outside system;
  - F6–F7 — rules do not read "now" (`form/06` §2.7), so the reaction engine holds the clock; most time conditions can compute when they will change;
  - F8–F9 — the two times make "learned late" explainable; reactions need a `late` policy; reactions set off by knowledge later corrected can be detected;
  - F10 — cycles between reactions from different authors can be checked when the application is frozen;
  - F11 — installing a new version gives a baseline and an impact report, not a flood of reactions;
  - scale — the cost of one condition evaluation matters, not the number of reactions.
- Candidate findings CF-01 – CF-05 in [`standard-findings.md`](../../standard-findings.md).
- *(D-152)* **The draft of the reaction form**, proved, with its holes: [the draft](../../test/Q-15-module-format/format.md#the-reaction), [its holes](../../test/Q-15-module-format/format.md#holes-of-the-reaction) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: what "current only" means for a correction learned late; what a period means, and whether a condition still yes fires again at its end (*both answered by D-189*); the source, valid time, reason, and request key of a reaction's own action, also of a firing set off by the clock alone; **who is responsible when a reaction's action or message fails** — a reaction has none of its own, only a workflow has; a late notice cannot say it is late, and the *T* its content is read at (*all answered by D-190*); when a window of gathering opens and closes, and who stays in the group (*answered by D-191*); the list of firings set off by knowledge later corrected (*answered by D-192*).

- *Answered by D-190:* the administrators. **From the closing of identity (D-178):** who is told when the responsible person's login has ended, until another person takes over their place ("take over", [C7](c7-identity.md#closing)).
- **From the closing of the module lifecycle (D-169):** a way to pause the reactions and workflows of a module kept installed but no longer used — it cannot be uninstalled while facts use it (CHANGE-17). *Answered by D-192* ([reactions across time](#reactions-across-time)).
