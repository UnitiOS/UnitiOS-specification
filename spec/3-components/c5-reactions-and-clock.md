# C5 — Reactions and clock

*In short:* reactions and the clock are what makes the system **act on its own initiative**. C5 holds **one clock per kernel**, from which every "now" in that kernel is read, and **decides what fires** from the changes of conditions the evaluator reports (D-109); **the write gate decides whether it may**. A reaction fires when its condition becomes yes, once per entity or once per key and period, with a choice for knowledge that arrived late; its own action is recorded through the write gate, the system entity as actor, and a module's responsible person is told on their list. It gathers firings to wake an agent, within the workflow's limit, and holds nothing for later: what matters is always facts, so a run that is slow, repeated, or resumed after a crash decides the same. Its place: [§2 Components](../2-architecture.md#components) (D-20); its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 3, steps 1 – 2.

## Specification

Duties of reactions and the clock decided in other files — among them [the graph's reactions](c2-model-store/07-reactions.md#reactions) (D-80), [the evaluator, knowing what changed](c3-evaluator.md#knowing-what-changed) (D-108, D-109), and [§2 Main paths](../2-architecture.md#main-paths) (D-94, D-110): [Duties already decided elsewhere](#duties-already-decided-elsewhere).

### Concept and boundaries

*(D-187)* Root question: **what makes the system act on its own initiative, and who answers for it?** Its role in one sentence: **C5 decides that something must happen; the write gate decides whether it may.**

**Boundary:** C5 holds the clock and decides what fires; it does not compute conditions or know when they change (C3), judge or record actions (C4), release content (C12), deliver (C11), give a woken agent its permission (C7), or check reactions at freezing and installing (C10, the graph). **Touched only at its boundary:** the recorded time — the write gate's; the default time of a reading — the doors in (C6); an entity that repeats in a consequence — the kinds of action ([hole 6 of the reaction](../../test/Q-15-module-format/format.md#holes-of-the-reaction)). The standard has no reactions and its rules do not read "now" (`form/06` §2.7), so the choices here are the system's. **The form of a reaction:** [the module text format](c2-model-store/12-module-text-format.md#the-reaction), with its example of the kind `react`, entered with this design (D-152, D-193).

| # | Discipline |
|---|---|
| 1 | **Not a judge.** The system has three crossings, each with one judge (§2 rule 1); C5 is none of them. It stands as a door for the system's own initiative: every decision it takes enters as facts through the write gate — the reaction's own action (path 3), judged by constraints like a person's (D-80, fence 1) |
| 2 | **It never runs a formula.** What it needs computed it asks of the evaluator through declared doors (§2 rule 7): the changes of conditions (door 12), the values that fill a consequence, the totals read before waking an agent (door 4). *D-354:* **its settings too** — the responsible person, paused, the time zone — are read through the evaluator's door 4, at the position it acts at, since settings are facts (D-79). It judges no meaning, reads no read rule of a recipient (D-110), and delivers nothing (C11) |
| 3 | **It decides from the times in the kernel, never from when it happened to look.** A condition yes since 1 Nov is decided as yes since 1 Nov, whether C5 sees it at 00:00 or at 00:07. **Knowledge arrived late when a change begins before the start of the day, in the organisation's time zone, on which the action that taught it was recorded** (D-193): a fact dated today is not late; a lab result entered two days later is. It never depends on when C5 looked. So a run that is slow, repeated, or resumed after a crash decides the same (determinism, [§2 Main paths](../2-architecture.md#main-paths)) |
| 4 | **"How far it has run" moves forward only when everything before it is decided and recorded.** After a crash C5 resumes from it; a firing decided again gets the first result, by its request key (D-97, case 6). What C5 keeps may be lost: what matters is already facts |
| 5 | **One per kernel, in every kind of kernel** — the main kernel by the real clock, scenarios and examples by a simulated one (D-28). Reactions run in a scenario, nothing leaving; a test kernel runs them as the main one, to test destinations (D-188, D-193). **Not a workflow engine:** no steps and no order (D-80, fence 2); "escalate when not approved in three days" is a condition with time |

**Tested on four cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | 100 invoices become overdue at 00:00; C5 crashes at 00:05 after 40 reminders | ✓ Resumed from how far it had run: 40 get the first result, 60 are sent; none lost, none twice (discipline 4) |
| 2 | Clinic | A critical lab result recorded at 10:00; under load, C5 looks at 10:03 | ✓ The condition is yes from 10:00, decided as when not under load (discipline 3); why the doctor was told at 10:03 stays visible |
| 3 | Inventory | A reaction proposes a purchase, its quantity a formula; a budget constraint refuses | ✓ The quantity computed by the evaluator; the write gate refuses; the rejection recorded, the responsible person told, no retry (disciplines 1, 2; path 3) |
| 4 | HR | "A contract ends within 30 days → remind the manager"; no action, only time passing | ✓ A tick reaches a point of the timeline; no schedule kept (D-109) |

### The clock and "now"

*(D-188)* Root question: **where does "now" come from, and is it the same everywhere in a kernel?**

1. **One clock per kernel, held by C5; every "now" in that kernel is read from it** — the recorded time, the default *T* of a reading and the default valid time — the latter given by the write gate, equal to the recorded time (D-196, [C6](c6-doors-in.md#writing-in)) — the read gate's time of reading, and the ticks. **The write gate gives the recorded time**, read from this clock, and it never goes back (D-43, D-48). The main and test kernels run by the real clock; an example kernel by the clock its steps set, its recorded times as its examples state them (D-88). *D-354:* **an example kernel's clock is set step by step by the module lifecycle's runner of examples**; with no steps it stands at the latest recorded time among the starting facts.
2. **The clock is read in two ways.** **The instant**, for readings and for recording: a payment recorded at 10:00:37 is seen by a question at 10:00:40. **The tick**, only for changes of conditions caused by time passing (D-108): **one minute, on the whole minute**, fixed in v1. The targets: a firing set off by an action ≤ 5 seconds; by time, the next tick + 5 seconds (D-243, [§6](../6-implementation.md#targets-and-failure-criteria)). Changes caused by an action do not wait for a tick.
3. **A scenario's clock is the real clock plus a shift that only grows.** Those who may write in the scenario move it forward ("jump to 1 January", D-193), **never back**; to go back, a new scenario is made. The clock is moved through the doors by those who may write in the scenario, and the move is a fact of the scenario; **a jump is one tick holding every point crossed, in order** — a reaction once per day fires for each day crossed (D-193). So a scenario's recorded times never go back, and "knowledge arrived late" ([concept](#concept-and-boundaries), discipline 3) holds inside it. *D-354:* **the move is an action of a System kind, "move the scenario's clock"** — base-module content, written with the birth package (D-343) — recorded through the doors in and the write gate; **the write gate refuses a move back with `clock_backwards`**, comparing with door 1's instant for that scenario ([its doors](#its-doors)); C5 reads the shift as a fact of the scenario. Built in stage 6.
4. **Reactions run in a scenario.** Their decisions are recorded inside it; **nothing leaves** — the doors out refuse every effect from a scenario, and no agent is woken (D-57, D-105); an e-mail or an agent refused in a scenario has its decision recorded, no result, and no one told (D-193). What is yes when a scenario is made is its baseline (D-193). Stated openly: a scenario shows what the system would decide, not what people and agents would then do. **A scenario's firings use none of a workflow's limits**, which count only actions in the main kernel (D-105, D-193). A test kernel runs reactions as the main kernel does, its effects only to test destinations (D-40, D-193).
5. **Reading rights in a scenario are judged by the main kernel, at the real now:** a scenario's facts and clock never widen what anyone may see ([C12, how it judges](c12-read-gate.md#how-it-judges)); a scenario inherits its creator's rights (D-25). **Writing in a scenario follows the scenario's facts**; only reading is guarded by the main kernel (D-193).

**Tested on five cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | A payment recorded at 10:00:37; the balance asked at 10:00:40 | ✓ Seen: readings use the instant (point 2) |
| 2 | Clinic | A critical lab result recorded | ✓ The reaction fires at once, not at the next whole minute: changes caused by an action wait for no tick (point 2) |
| 3 | Inventory, training | A scenario jumped to January; staff record a receipt dated 20 December | ✓ Knowledge arrived late inside the scenario; reorder proposals appear in it; no e-mail leaves (points 3, 4) |
| 4 | HR | Budi makes a scenario, adds "Budi is head of HR", and asks salaries | ✓ Closed: rights judged by the main kernel (point 5) |
| 5 | Any | A scenario's creator tries to set its clock back | ✓ Refused; a new scenario instead (point 3) |

### Deciding what fires

*(D-189)* Root question: **of all the changes of conditions the evaluator reports, which make something happen?** A condition has four honest values — yes, no, empty, not computable (D-104).

1. **A reaction fires when its condition becomes yes from anything not yes, and is armed again only when it becomes no.** Empty or not computable never arms it again. Data missing and then filled fires once, since the need is real (a reorder); a condition that flips between yes and not computable fires once.
2. **By cause** (C3 door 12): **an action** and **time reached** fire; **a redaction never fires** — it changes what can be read, not the world nor what is known of it; **a new module set** (the cut) follows **the baseline**: what is already yes at the cut does not fire (D-23). **An entity made yes by the baseline or by a redaction counts as fired**: armed again only when no (D-193).
3. **A choice per reaction: "fire for what is already yes at installing"** (`at_install`: `baseline` by default, or `fire_existing`). It holds **only at the cut that adds or changes the reaction, and at resuming** — not at every installation, or each upgrade would remind every overdue invoice again; such a firing has *since* = *learned* = the cut or the resuming, and is not late (D-193). Before installing, the person sees how many would fire — "37 invoices now" (C10); *D-354:* computed by the evaluator's door 7, the impact of a change.
4. **Once per, two forms only:**

| Form | Meaning | Example |
|---|---|---|
| **Per entity** (default) | Fires once, armed again when the condition becomes no (point 1) | A reorder proposal per stock point |
| **Per key and period** | At most once per key in each period; **a period is a day, a week, or a month of the calendar**, in the organisation's time zone, as the agents' limits per period (D-95, point 6); **still yes when a new period starts, it fires again** — "remind every day while overdue" | Once per warehouse per day |

A key with no period is refused: its meaning would be unclear. **A firing's period is that of its *learned***; **a key is yes when some entity of that key is yes**, not counting one made yes by a redaction; its *since* is when the key first became yes in the period, or the period's start for a firing again (D-193).

5. **The three choices of late** — knowledge arrived late when a change begins before the start of the day, in the organisation's time zone, on which the action that taught it was recorded (D-193) ([concept](#concept-and-boundaries), discipline 3):

| Choice | Fires when |
|---|---|
| **Current only** (default) | The value **at the recorded time** of the action became yes — as if it became yes now. A correction of last month that leaves stock safe today does not fire |
| **Fire marked** | Yes in the past, **even if no longer yes now**, marked late with both times — a critical lab result entered two days late |
| **Skip** | Never, for knowledge arrived late — for what matters only live |

6. **For the condition of a reaction, the Studio does not advise guarding an optional value with `exists`**: a missing value shows on the list of conditions that cannot be computed (D-109, point 7), where it is seen; guarded, it turns silently into no. An author may still guard on purpose.
7. **In an example, the starting facts are the baseline**: a reaction fires only for the action or the clock run in the example's steps, as at installing.

**The evaluator's door 12 also gives**, for the form "per key and period", **which entities are yes at the start of a period** — a reading of the timelines the evaluator already keeps, not a new duty ([C3](c3-evaluator.md#the-evaluators-doors)).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | "Overdue by a day or more" flips between yes and not computable 3,200 times a day | ✓ Fires once (point 1) |
| 2 | Inventory | A reorder point missing for a week, then filled while stock is already low | ✓ Fires once; while missing, the condition shows on the list that cannot be computed (points 1, 6) |
| 3 | Billing | A reminder installed while 37 invoices are already overdue | ✓ By default none fire; with `fire_existing` 37 fire, the count shown before installing (point 3) |
| 4 | Warehouse | 12 items of one warehouse go low in a day; "tell the manager once per warehouse per day" | ✓ One notice that day; still low the next day, one more (point 4) |
| 5 | Clinic, inventory | (a) A critical lab result entered two days late, the patient normal now, "fire marked"; (b) a receipt of last month corrected, stock safe today, "current only" | ✓ (a) Fires, marked late; (b) does not fire (point 5) |
| 6 | Privacy | A customer's address redacted; the condition "address missing" becomes yes | ✓ Does not fire: its cause is a redaction (point 2) |

### A reaction's own action

*(D-190)* Root question: **when a reaction fires, what exactly is recorded, and who answers when it goes wrong?** **Kept:** the actor is the system entity, the reaction its basis of authority, the approver the installer of the version (D-94, D-23); a rejected action is not retried (path 3).

1. **Every installed module has a responsible person for its reactions** — a setting named at installing, by default the installer, changed under its rule like any setting (D-79), as a workflow's (D-83, D-169). A reaction that wakes an agent uses its workflow's responsible person. The same person is told when a message coming in through the module's incoming mappings is rejected (D-197, [C6](c6-doors-in.md#messages-from-outside)). **When that person's login has ended**, what they are told goes to the administrators until someone takes over their place ([C7, "take over"](c7-identity.md#closing)).
2. **"Told" means: on that person's list of things to handle**, served by the doors and released like an answer ([C12 closing](c12-read-gate.md#closing), gap 5) — rejections of the system's actions under their responsibility, and the facts "failed" and "not sent" — **grouped per reaction and cause, with a count**. In v1 **no message is sent about a failure**; an organisation that wants an e-mail adds an ordinary reaction on the facts "failed" or "not sent". So 800 rejections are one line, and a notice that fails cannot set off another. **"My list" is the one place for what asks a person to act** — also proposals waiting, summaries of attacks, conditions that cannot be computed, a paused module, a withdrawn version still installed (D-239, [§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)). "Released like an answer" is only for the notices of the system's own mechanisms — a workflow's summary, the notice "not sent", the list of things to handle; **a module's message to the organisation's own person** — the doctor on duty — **follows "not sent" when a part is closed**, as to a recipient outside (D-193).
3. **A firing has two times: *since*** — when the condition became yes — **and *learned*** — the recorded time that taught it, or the point a tick reached. **The valid time of a reaction's own action is *since***; for a late firing under "current only", *since* is *learned* ([deciding what fires](#deciding-what-fires), point 5). **The formulas of the consequence are read at *T* = *since*** and may read three values of the firing: `since`, `learned`, and `late`. **Their *R*:** for a consequence that records facts, **the position of the change that set the firing off** — known before the action is recorded, so a firing decided again after a crash computes the same parts, and its request key is never an error at the door (D-97); for the content of a message, **the position of its decision** (D-107, D-193). **A late message's recipient is read at *since***, as the rest of the consequence; to reach whoever holds the role now, the author reads it at `learned` (`at`). The Studio advises it for a reaction marked `fire_marked` (D-193).
4. **The reason is filled in by the system**: the reaction and "yes since …". **The request key is the reaction — by its address, not its version (D-193) — the entity — or the key of once per — and *since*, or the start of the period** for once per key and period (D-97, case 6). *Why:* a key that names no entity would give the 30 firings of one import that makes 30 stock points low one key, and 29 would get the first result.
5. **What the consequence is given:** the entity watched — or the key, for once per key and period — and the three values of the firing; what else it needs it reads from the entity, as a reminder reads the customer from its invoice.
6. **In an example, the action expected is stated by hand; the example kernel computes the action, and the two are compared** — so an example tests the formulas of the consequence.

**Tested on six cases:**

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

1. **A window opens at the first firing of its key and closes a fixed length later** — at its opening plus its length, decided at the first tick at or after (D-193) — never sliding, or a steady stream of firings would never close it. Measured in the kernel's times (*learned*), by the clock's ticks ([the clock](#the-clock-and-now)).
2. **At the close, the group holds the members whose condition is still yes**; members fired marked late stay. A group left empty wakes no one. C5 has seen those changes already; it asks nothing more.
3. **One group is one firing:** its *since* is the close; its request key the reaction, the key of the group, and the opening of the window ([a reaction's own action](#a-reactions-own-action), point 4). The agent is given the key and the list of members, each with its `since`, `learned`, `late`.
4. **Gathering is only for waking an agent.** A list sent each morning — the overdue invoices to their collector — is a reaction on the collector, **once per key and period** ([deciding what fires](#deciding-what-fires), point 4), the list in its content; facts are recorded per entity.
5. **An agent at its limit for the period is not woken** (D-95, case 2): **in one period C5 starts at most as many tasks for a workflow as its limit of actions**, counting the tasks started from the facts at the position of the change (D-193). The rest are recorded as **"not carried out", with its reason "limit reached"** — the code `actions_per_period` (D-226, [§4](../4-cross-cutting.md#the-catalogue-of-codes)) — a base kind of action in System, and the responsible person sees one line with a count ([a reaction's own action](#a-reactions-own-action), point 2). The write gate still stops actions past the limit (D-95). **Within a tick, firings are taken oldest *since* first**, then by identifier (D-193). *Stated openly:* the same entities may come first day after day; the count of what was not carried out is on the responsible person's list, so the limit can be raised. **It is not held for later**: a reaction that should try again is written once per key and period. So no hidden queue must be kept right, and every decision is recorded ([concept](#concept-and-boundaries), discipline 4).

**Tested on four cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | Six items of supplier A go low between 10:00 and 10:12; one is safe again at 10:08 | ✓ At 10:15, one task with five items (points 1 – 3) |
| 2 | Purchasing | An item goes low every two minutes all morning | ✓ A task every 15 minutes; windows close on time (point 1) |
| 3 | Billing | Overdue invoices listed to their collector each morning | ✓ A reaction on the collector, once per day, no gathering (point 4) |
| 4 | Billing | 1,000 invoices overdue; the agent's limit 200 actions a day | ✓ Past the limit, "not carried out", one line with a count on Sari's list; tomorrow those still overdue fire again, once per day (point 5) |

### Reactions across time

*(D-192)* Root question: **what happens to reactions as modules change, pause, and knowledge is corrected?** **Kept:** a firing is never taken back, and one set off by knowledge later corrected goes on a list (D-80, fence 4); a module used by facts cannot be uninstalled (CHANGE-17, D-169); when derived storage is rebuilt, the evaluator rebuilds the timelines at the position C5 still needs — how far it has run ([concept](#concept-and-boundaries), discipline 4) — then follows forward (D-117).

1. **Pausing is per installed module**, a setting of the base module System, changed under its rule (D-79). While paused, its reactions do not fire and its workflows are not woken; a reaction of another module that would wake one records **"not carried out: paused"** ([gathering](#gathering-and-waking-agents), point 5). While paused, **one standing item on the module's responsible person's "my list"** (D-239, [§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)). **Resuming is as installing:** the choice `at_install` holds, and the count is shown before resuming, by C10, as before installing ([deciding what fires](#deciding-what-fires), point 3; D-193) — *D-354:* computed through the evaluator's door 4, each reaction's condition over the entities at the present position. While an organisation's writing is closed, its reactions stop likewise and resume from where they were (D-245, [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section)).
2. **A window open at a cut closes at the cut and is recorded under the new set**, if the reaction is still in it, by its address; **if it was removed, the window is dropped** — the approval of a version holds only while it is installed (D-23, D-167, D-193). While the reaction stays, the window is closed rather than dropped: dropped, the items already low would never be handled, since the baseline does not fire them again. **At a pause, open windows are dropped.**
3. **The firing log is read from the facts; there is no second store.** A reaction's own action has *since* as its valid time ([a reaction's own action](#a-reactions-own-action), point 3); **it also carries `learned` and `late`** as parts. "Why was this customer e-mailed on 3 November?" is answered from the facts, and the content can be produced again (D-107).
4. **The list of firings set off by knowledge later corrected is a reading of the evaluator**: the firings whose condition, as known now, was not yes at their *since* — from the timelines it keeps, as the list of conditions that cannot be computed (D-109, point 7). Shown on the responsible person's list of things to handle, and to agents through the read gate; not a fact, and nothing is taken back. **An example may state that a firing goes on it.**

**Tested on five cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Retail | A loyalty module no longer used, kept since facts use it, is paused; resumed three months later, 2,000 members already yes | ✓ No reminders while paused; at resuming the baseline by default, the count shown (point 1) |
| 2 | Purchasing | A window opens at 10:05; at 10:10 a version changing the reorder reaction is installed | ✓ The window closes at 10:10 and the group is recorded under the new set, the reaction found by its address; no item missed (point 2, D-193) |
| 3 | Audit | "Why was this customer e-mailed on 3 November?" | ✓ From the facts: the reaction, yes since 1 November, not late; the content produced again (point 3) |
| 4 | Billing | A reminder sent on the 5th; a payment dated 31 October imported on the 7th | ✓ The firing goes on the list; Sari sees it and may apologise; nothing taken back (point 4) |
| 5 | Example | An example states that a firing goes on the list of corrections | ✓ Writable and checked (point 4) |

### Closing

*(D-193)* Closed by a blind paper test of nine cases, their expected results written before the test and hidden, traced by a fresh agent from a copy of the specification and the standard's normative text: staged dunning with a payment learned late (finance); a gathered purchasing agent across a cut (inventory); a lab result entered two days late (clinic); a condition flipping 3,200 times a day; a training scenario a month ahead, with an attempt to widen rights and to set the clock back; a crash after 40 of 100 reminders; `fire_existing` at installing and a paused module resumed; once per warehouse per day and a redaction; 1,000 invoices against an agent's limit (billing). Six held as expected; the three that did not, and the other gaps it found, are decided in the sections above, marked D-193.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | Three doors — the instant of the kernel's one clock, how far it has run, and the firings of an example of the kind `react` — numbered in [its doors](#its-doors) |
| **Doors it uses** | **The evaluator (C3):** door 12, the changes of conditions, and which entities are yes at the start of a period; door 4, the totals read before waking an agent, and its settings — the responsible person, paused, the time zone — at the position it acts at (D-354); the list of firings set off by knowledge later corrected ([C3 doors](c3-evaluator.md#the-evaluators-doors)). **The graph (C2):** door 20, a reaction — condition, time plan, once per, late, gather, consequence ([C2 doors](c2-model-store/03-doors.md)). **The write gate (C4):** a reaction's own action, a group's firing, and "not carried out" recorded through it (path 3). **Identity (C7):** none — the token of a woken agent's task is issued by identity's door 4 when the doors out deliver the waking ([C7](c7-identity.md#its-doors), D-354), not called by C5. Sending follows path 6 through the read gate and the doors out (C12, C11), not called by C5 |
| **What it keeps** | **How far it has run** — a position and a tick — moved forward only past what is decided and recorded; what else it keeps may be lost (discipline 4). Open windows of gathering — how they are kept: not stated. **Never** a schedule (D-109), a firing held for later (D-191), or a second store of the firing log (D-192); a scenario's clock moves are facts of the scenario |
| **Kinds of action it owns** | **"Not carried out"**, its reasons "limit reached" and "paused" — a base kind of action in System (D-191, D-192). Settings in System: **the responsible person of a module's reactions** (D-190) and **pausing per installed module** (D-192). **"Move the scenario's clock"**, a kind in System, recorded through the write gate (D-354). The form of a reaction is the graph's ([the module text format](c2-model-store/12-module-text-format.md#the-reaction)) |
| **Codes of refusal** | `actions_per_period` (as "limit reached"), `paused`, `clock_backwards` ([§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes)) |
| **Stages** ([§6](../6-implementation.md#stages)) | **1** — its door crate with the instant of each kernel's one clock, for the write gate's recorded time and the read gate's time of reading ([§6, what stage 1 takes from later stages](../6-implementation.md#what-stage-1-takes-from-later-stages), D-350); **4** — reactions and the clock's ticks; gathering and waking agents. "My list", where the responsible person is told, is stage 3; scenario kernels are stage 6, a scenario's clock and its move with them (D-354) — whether its reactions come with them: not stated |
| **Tests** | The cases of every section above, and the nine cases of the [closing](#closing); examples of the kind `react` (D-193; [deciding what fires](#deciding-what-fires), point 7; [a reaction's own action](#a-reactions-own-action), point 6). Targets: a firing set off by an action ≤ 5 seconds, by time the next tick + 5 seconds (D-243) |

#### Its doors

*(D-352)* Each door with its callers, what is given and what is answered, and the stage that first builds it ([§6, component manifests](../6-implementation.md#component-manifests)).

| # | Door | Callers | Given → answered | First built in stage | From |
|---|---|---|---|---|---|
| 1 | **The instant** — the kernel's one clock, read as an instant | The write gate (C4), for the recorded time and the default valid time, equal to it ([C4](c4-write-gate.md), D-196); the doors in (C6), for the default *T* of a reading ([C6](c6-doors-in.md#writing-in)); the read gate (C12), for its time of reading, once per request ([C12](c12-read-gate.md)); the doors out (C11), for giving up after 24 hours and the waits between tries ([C11](c11-doors-out.md#delivering-once), point 2); the write gate again, comparing a move of a scenario's clock (D-354); *D-354:* the module lifecycle's runner of examples (C10), setting an example kernel's clock | A kernel → its now, as an instant: for a main or a test kernel the real clock; for a scenario the real clock plus its shift, which only grows; for an example kernel the clock its steps set, its recorded times as its examples state them (D-88). *D-354:* an example kernel's clock is set step by step by the runner of examples; with no steps it stands at the latest recorded time among the starting facts | **1** for main, test, and example kernels (D-350); a scenario's, **6** (D-354) | D-188, D-196, D-350, D-354; [the clock and "now"](#the-clock-and-now), points 1 – 3 |
| 2 | **How far it has run** | The evaluator (C3), when derived storage is rebuilt: it rebuilds the timelines of conditions at this position, then follows forward ([C3](c3-evaluator.md), D-117) | A kernel → the position and the tick up to which every firing is decided and recorded ([concept](#concept-and-boundaries), discipline 4) — the pair C5 gives with the evaluator's door 12 | 4 | D-117, D-187, D-192 |
| 3 | **The firings of an example of the kind `react`** | *D-354:* **the module lifecycle's runner of examples (C10)** — the freeze gate, and in stage 1 the harness of conformance (D-350). The evaluator's door 6 still runs compute, accept, and reject examples ([C3](c3-evaluator.md#the-evaluators-doors)); what fires is C5's, in every kind of kernel ([concept](#concept-and-boundaries), discipline 5) | *D-354:* an example kernel made through C10's door "the birth of a kernel", its starting facts and each step's action recorded through the write gate (as the accept and reject examples, D-108), its clock set through door 1 → the firings of each step; C5 records nothing, and the runner compares them exactly. What is compared, per step — the clock run to a time, or an action recorded: exactly the firings the step sets off, each with its reaction, entity, *since*, and `late`, for a group its key and members, and the action its consequence computes; the example records nothing by itself ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-reaction)) | 4 — the examples of reactions ([the system's suites](../conformance/README.md)) | D-189, point 7; D-190, point 6; D-193; D-354 |

**Not doors of C5:**

- **The ticks** are given by C5 to the evaluator when C5 calls its door 12 — a door it uses.
- **Moving a scenario's clock forward** is the doors in's door "move the clock forward"; the move is a fact of the scenario ([C6](c6-doors-in.md#writing-in), point 7; [the clock](#the-clock-and-now), point 3), and its refusal `clock_backwards` is in the family of the write gate's rejections ([§4](../4-cross-cutting.md#the-catalogue-of-codes)). *D-354:* recorded as an action of the System kind "move the scenario's clock" through the write gate, which refuses a move back comparing with door 1's instant for that scenario; C5 reads the shift as a fact of the scenario. Stage 6.
- **The count shown before installing or resuming with `fire_existing`** is shown by the module lifecycle (C10, stage 5); before installing it comes with the impact of a change, the evaluator's door 7 ([C3](c3-evaluator.md#anticipating-and-testing), point 3; [C10](c10-module-lifecycle.md#installing)). *D-354:* before resuming, through the evaluator's door 4 — each reaction's condition over the entities at the present position.

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of reactions and the clock were decided outside this file. Not new decisions.

| Duty | Where decided |
|---|---|
| The form of a reaction: three triggers; card, condition, one consequence, once per, late, gather; five fences — judges nothing, no steps, does not read the clock, never taken back, records only through a kind of action; approving automatic records; the four boxes; the kind of example "react", run with a simulated clock | [C2 reactions](c2-model-store/07-reactions.md#reactions) (D-80) |
| Conditions kept by the evaluator as timelines of their honest value; door 12 returns their changes in order, one entry per action and per tick, never net, each with its cause; C5 keeps no schedule; the evaluator never knows "now" | [C3 knowing what changed](c3-evaluator.md#knowing-what-changed) (D-109) |
| The clock gives *T* only on its tick, so "when may this change" always has a bound | [C3, yes/no questions](c3-evaluator.md#yesno-questions), point 3 (D-108) |
| The list of conditions that cannot be computed: a reading of the timelines, kept by the evaluator | [C3 knowing what changed](c3-evaluator.md#knowing-what-changed), point 7 (D-109) |
| The reaction path: it runs after the action that set it off is stored; its own action recorded through the write gate, the actor the system entity, the reaction its basis of authority, the installer's advance approval; a rejected action not retried | [§2 Main paths](../2-architecture.md#main-paths), path 3 (D-94, D-110) |
| A reaction's own action carries a request key derived from its firing | [C4](c4-write-gate.md) (D-97, case 6) |
| Agents' limits, also per period across all tasks of a workflow; tasks opened only by mechanisms | [C4 agents](c4-write-gate.md#agents-and-workflows-at-the-gate) (D-95) |
| Outgoing effects as two facts, the body not stored; the content released by the read gate at the position of the decision, with the recipient as reader; a closed part — not sent, recorded, the responsible person told; C11 sends once where the recipient can tell, otherwise "outcome unknown" (D-208) | [§2 Main paths](../2-architecture.md#main-paths), path 6 (D-22, D-110); [C12](c12-read-gate.md#messages-out-and-exports) (D-184) |
| Notices of the system's own mechanisms to the organisation's own persons released like answers, never stopped; a module's message to them follows "not sent" (D-193) | [C12 closing](c12-read-gate.md#closing) (D-186) |
| Installing: the list of effects, the installer's advance approval, the baseline at the cut | [C10](c10-module-lifecycle.md) (D-23) |
| "Does the condition still hold", when a proposal is read: the read gate's, asking the evaluator | [§2 Main paths](../2-architecture.md#main-paths), path 4 (D-85, D-110) |

### From the architecture discussion

**For the standard, not decided:** the form of a reaction is proposed to the standard once proven — candidate findings CF-01 – CF-05 in [`standard-findings.md`](../../standard-findings.md), from [the reactions paper test](../../appendix/reactions-paper-test.md).
