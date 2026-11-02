# Paper Test: The Component Map, an Enterprise Distributor

*27 Oct 2026. Cited by [§2 Components](../spec/2-architecture.md#components) (D-20). The decisions that closed the gaps are D-21 – D-29 in [`log.md`](../log.md).*

## 0. What is tested

Not features, but **the boundaries between components**. For every step of eight realistic cases:

1. Does the step have **exactly one** owning component?
2. Is there work with **no owner** (a component is missing)?
3. Is a component **never used**, or do two components do the same thing (a component is too many)?
4. Do the [principles and invariants](../spec/2-architecture.md#principles-and-invariants) (D-18) hold?
5. **Full map or lean map:** which merges are safe?

Pass criteria: every step has one owner; no invariant is broken; no step needs business logic in code; every component is used.

Left out on purpose: performance numbers, data formats, API design, technology choices. Numbers below are **assumptions**, labelled as such.

## 1. The case and the map

The organisation is **PT Nusantara Distribusi**, the same fictional distributor as in the [reactions paper test](reactions-paper-test.md) §1: 3 warehouses, about 18,000 items, about 6,000 actions and 150,000 facts per day (assumptions).

The map tested (the full map; the lean map merges C9 into C3 and C12 into the read path):

| Layer | Components |
|---|---|
| Doors | C6 Doors in (API and MCP) · C11 Doors out |
| Gates and identity | C7 Identity · C12 Read gate · C4 Write gate · C10 Module lifecycle |
| Engines | C3 Evaluator · C9 Change tracker · C5 Reactions and clock |
| Stores | C1 Kernel · C2 Model store |

## 2. Cases

### Case 1 — A large order through the API

*A sales admin records an order of IDR 250 million from a point-of-sale app. Above IDR 100 million the credit manager must approve.*

| Step | Component | What happens |
|---|---|---|
| 1 | C6 | The app calls "record order"; the endpoint exists because the sales module is installed |
| 2 | C7 | The token is mapped to the sales admin in Nusantara's kernel |
| 3 | C4 | Checks the form of the facts against the model and puts the action in order: actions are checked one at a time, in recorded order (`form/06` §2.12; decision 0057) |
| 4 | C9 | Names the constraints touched: credit limit, enough stock, approval for large orders |
| 5 | C3 | Evaluates each constraint before and after the action |
| 6 | C1 | If accepted, all facts are added at once, with the recorded time (FACT-18) |
| 7 | C9 | Marks the affected values, projections, and reaction conditions |

Disturbances:

- Two admins sell the last stock at the same moment → the second is rejected with its reason. ✔
- The network drops and the app sends the same request again → **the order is recorded twice**. ✘ No owner.
- The admin names the manager as approver without the manager knowing → the standard's example constraint only checks that the approver is a manager other than the actor (`form/06` §2.12). **Nothing checks that the manager agreed.** ✘

### Case 2 — A margin report and read permissions

*The manager reads margin per customer. A warehouse head may read stock but not margin.*

| Step | Component | What happens |
|---|---|---|
| 1 | C6 | "Margin report" is requested; without times, the door supplies *T* = now and the latest *R* |
| 2 | C7 | The reader is the manager |
| 3 | C12 | Reads the access rules in the graph: allowed |
| 4 | C3 | Reads the margin projection and states its *R*, and that newer facts exist (CALC-47) |

Disturbances:

- The warehouse head asks an agent through MCP why the stock value in Medan is IDR 4.2 billion. A correct answer carries the trace (CALC-44), which contains the **cost price**; margin can then be computed. ✘ Read permissions must also cover **traces**.
- Projections computed in advance: permissions must be applied when reading, not when building. ✔ If agreed.
- **Who owns projections** (stores, refreshes, knows their age)? ✘ No owner.

### Case 3 — Low stock; an agent prepares a purchase

*Stock of liquid soap in Surabaya falls below its reorder point. The purchasing manager approved in advance: purchases below IDR 50 million from listed suppliers may be made directly.*

| Step | Component | What happens |
|---|---|---|
| 1 | C9 | After a goods issue, "stock below reorder point" changes from no to yes |
| 2 | C5 | The reaction fires: ask the agent to prepare a purchase |
| 3 | C11 | Calls the agent platform (webhook) with the task |
| 4 | C6, C7 | The agent connects through MCP and is recognised as an agent |
| 5 | C12 | The agent reads only what the purchasing workflow module allows |
| 6 | C4 | The agent records a purchase order of IDR 38 million naming the manager as approver; a constraint in the module checks that an advance approval exists, is still valid, and covers the amount |
| 7 | — | For IDR 70 million: the agent records a proposal and stops; the manager approves (a new fact); a reaction wakes the agent again; the order is recorded |

Disturbances:

- The agent approves its own proposal → rejected: approver differs from actor. ✔
- The advance approval has expired → the constraint reads it at the action's valid time; rejected. ✔
- The agent platform is down → C11 retries; but if a retry succeeds after the first call also arrived, **the agent is woken twice**. ✘ Same problem as case 1.
- **On whose behalf does the agent act?** No person is present. ✘

Good news: checking an advance approval can be written as an ordinary constraint in a module.

### Case 4 — An invoice falls due; a payment is learned late

*Invoice of customer "Maju Jaya" is due on 20 October; no action happens that day.*

| Step | Component | What happens |
|---|---|---|
| 1 | C5 | Knows since the invoice was recorded that "overdue" changes on 21 October, and schedules a wake-up then (reactions paper test F7) |
| 2 | C3 | On 21 October the condition is yes |
| 3 | C11 | A reminder is sent |
| 4 | C6, C4 | On 23 October a bank statement shows payment on 19 October; the fact is recorded with valid time 19 October; constraints are checked then **and at later times** (`form/06` §2.12 step 2) |
| 5 | C9, C5 | The reminder of the 21st was based on incomplete knowledge; the module's `late` policy decides what happens |
| 6 | C3 | Ageing "as known today" changes; ageing "as known at month end" does not. ✔ |

Disturbances:

- The server is down from 00:00 to 03:00 on the 21st → on restart C5 catches up; it must remember how far it has run. ✔
- The due date is corrected backwards → the wake-up must move; C9 tells C5. ✔
- To know that a reminder was sent and on which knowledge, a record of the sending is needed. If it is only a technical log in C11, **modules cannot read it**. ✘

### Case 5 — An agent prepares a new version of the discount rules

*The agent drafts version 4 of Nusantara's discount module; the category manager freezes it; it is installed.*

| Step | Component | What happens |
|---|---|---|
| 1 | C10, C2 | The agent writes a draft. A draft is not referred to by other content and not used to record facts (CHANGE-4) |
| 2 | C3 | Examples run in example areas, apart from real facts (PROOF-8); the examples of version 3 run again (PROOF-19); failures become a behaviour-change report (PROOF-22) |
| 3 | C10 | The manager reads the report and freezes; who froze it is recorded (CHANGE-3) |
| 4 | C10 | The sales module uses discount version 3. Only one version of each module may be installed (CHANGE-16), so **sales and the application need new versions too**: the install is chained |
| 5 | C10, C4 | The install needs **an exact cut**: actions before it use version 3, after it version 4. Only the write gate's order gives such a cut |
| 6 | C6 | API and MCP are generated again. Addresses never disappear (CHANGE-6) and a change of meaning gets a new address (CHANGE-7), so old endpoints stay. ✔ |
| 7 | C3, C9, C5 | Projections rebuilt; the dependency index renewed; reactions take a baseline (reactions paper test F11) |

Disturbances:

- The agent tries to freeze → refused; freezing is by a person. ✔
- Rebuilding projections takes two hours (assumption) → readers are served from the old projection with its *R*, or computed directly. ✔ Owner C3.
- **A draft writes model content, not facts**, while the invariant says "every write goes through the write gate" (I-B2). ✘ Two kinds of writing.

### Case 6 — A scenario: "purchase prices rise 10%"

*The finance director wants the effect on margin and on purchasing for the next three months.*

| Step | Component | What happens |
|---|---|---|
| 1 | C6, C7 | The scenario request comes in |
| 2 | C1 | A scenario area: reads real facts at one *R*, plus a layer of hypothetical facts |
| 3 | C4 | The price rise is recorded in the scenario layer, with all constraints checked |
| 4 | C3 | The same evaluator computes margin and purchasing needs. ✔ |
| 5 | C5 | To look three months ahead, time must run forward inside the scenario: **a simulated clock** per scenario |
| 6 | C11 | A reaction in the scenario wants to send a purchase order → refused; only "would have sent" is recorded. ✔ |

Disturbances:

- A staff member makes a scenario to see margins that are closed to them → a scenario **inherits its creator's read permissions**. ✔
- Real facts arrive while the scenario is open → the scenario stays consistent at its *R*. ✔
- "What if discount version 4 had applied last month?" → reading real facts with a **draft**, read-only, is not forbidden: CHANGE-4 forbids recording facts with a draft and referring to it. An opportunity: preview a change on real data before freezing.

### Case 7 — An order to a supplier that also runs Uniti

*Nusantara sends a purchase order to PT Sumber Makmur, which runs its own kernel.*

| Step | Component | What happens |
|---|---|---|
| 1 | C4 (Nusantara) | The buyer records the purchase order |
| 2 | C5 → C11 | The order is sent to Sumber Makmur's API |
| 3 | C6, C7 (Sumber Makmur) | The caller is the customer entity "Nusantara" in Sumber Makmur's own records (D-17). ✔ |
| 4 | C4 (Sumber Makmur) | A sales order is recorded; its source names Nusantara's order number |
| 5 | C11 → C4 (Nusantara) | The confirmation comes back and is recorded |

Disturbances:

- Different shapes: Nusantara's purchase order is not Sumber Makmur's sales order. A mapping is needed, and with no business logic in code (I-B1) it must be **content**. The standard has no form for it. ✘ This holds for every outside system.
- Sumber Makmur is down → retries; the unique key must hold **across organisations**. Strengthens case 1.
- A consultant has access to both organisations → one login, two entities; C7 routes to the right kernel. ✔
- Both kernels run on the same server → they still talk only through doors. ✔ Worth stating explicitly.
- An agent with access to both organisations may carry information between them in its own memory → outside v1, within the accepted limit of D-08.

### Case 8 — Migrating three years of data

*About 6.5 million actions and 135 million facts from an old ERP (assumption: 6,000 actions per day for three years).*

| Step | Component | What happens |
|---|---|---|
| 1 | C6 | Data comes in with its original valid time; the recorded time is the import; the source names the old system (FACT-19). ✔ |
| 2 | C7 | The actor is the migration program; the approver is the finance director by advance approval. ✔ |
| 3 | C4 | Each action is checked in order |
| 4 | C9, C3 | Projections are refreshed |

Disturbances:

- **Order of import.** Importing all invoices first and all payments after makes every payment re-check all later times (`form/06` §2.12 step 2). Cost explodes. Import must be **in valid-time order**. ✘ No owner.
- **The single order of actions.** As an illustration only: at 200 actions per second the migration takes about 9 hours; at 50 per second about 36 hours. The largest scale risk in this test.
- **Dirty old data**, for example stock that was once negative → install a loose version of the rules, import, then install the strict version; old violations are reported separately and do not block (`form/06` §2.12 step 4). ✔
- **Reactions firing for old data** (thousands of reminders for 2023 invoices) → import first, install the modules with reactions afterwards. ✔ But something must order these steps.
- Refreshing projections per action for millions of actions is wasteful → a **bulk mode**: hold projections and build them once at the end.
- The import stops halfway → continue without duplicates. Strengthens case 1.
- A limit to explain to users: "what did we know in March 2024" cannot be answered for the time before migration; everything is recorded on the import date. The old system's recorded time can be kept as an ordinary property.

## 3. Coverage

● = the case really tests the component.

| Component | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| C6 Doors in | ● | ● | | | ● | | ● | ● |
| C11 Doors out | | | ● | | | ● | ● | |
| C7 Identity | ● | ● | ● | | | | ● | |
| C12 Read gate | | ● | ● | | | ● | | |
| C4 Write gate | ● | | ● | ● | | | | ● |
| C10 Module lifecycle | | | | | ● | | | |
| C3 Evaluator | ● | ● | | ● | ● | ● | | ● |
| C9 Change tracker | ● | | ● | ● | ● | | | ● |
| C5 Reactions and clock | | | ● | ● | ● | ● | | |
| C1 Kernel | ● | ● | | ● | | ● | ● | ● |
| C2 Model store | ● | | | | ● | | | |

## 4. Gaps and how they were closed

| # | Gap | Closed by |
|---|---|---|
| 1 | Naming an approver is not proof that they agreed | D-21 |
| 2 | Duplicate requests, in and out, also across organisations | In: D-28. Out: D-22 |
| 3 | Where rejection records are kept (not facts, CALC-43) | D-28 |
| 4 | Who owns projections | D-28 |
| 5 | On whose behalf an agent woken by a reaction acts | D-26 |
| 6 | Read permissions for traces | D-25 |
| 7 | Whether outgoing effects are facts | D-22 |
| 8 | Two kinds of writing: facts and model content | D-23 |
| 9 | Installing a version needs an exact cut | D-23 |
| 10 | Chained installs | D-23, D-28 |
| 11 | Where modules are written and frozen | D-24 |
| 12 | A simulated clock for scenarios | D-28 |
| 13 | Mapping data to outside systems as content | D-27 |
| 14 | Migration: order, bulk mode, install order, speed | D-29 |

## 5. Conclusion

- **No component is missing.** A migration organiser and integration mappings are not components: the first is a procedure, the second content run by C11.
- **No component is too many.** All eleven are used.
- **Full map chosen.** C9 is used by six parties (C4, C5, projections, the scheduler, the install impact report, migration); merging it into C3 would hide that role. C12 is tested at four places (API, MCP, traces, scenarios) and its rules have no form in the standard yet; it stays visible on its own.
- **No invariant is broken** once the gaps above are closed.
- **Opportunities found:** an API stable across versions almost for free (CHANGE-6, CHANGE-7); a preview of a draft on real data; migration of dirty data without bypassing the gate; one evaluator for real reads, scenarios, proof at freezing, and agents testing their own proposals.
