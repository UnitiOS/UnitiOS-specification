# Paper Test: Reactions on Top of the Graph, an Enterprise Distributor

*Written 25 Oct 2026 · Status: paper test, not decided · Cited by: [§2, C5 notes](../spec/3-components/c5-reactions-and-clock.md#from-the-architecture-discussion) · The form proposed in §2 was revised on 1 Nov 2026 by [D-80](../spec/3-components/c2-model-store/07-reactions.md#reactions)*

## 0. What is tested

**Hypothesis.** Reactions ("when X happens, do Y") can be **declared in the graph** and **carried out by the system** without the kernel knowing what is in the graph. The bridge is the write gate, which already reads the graph to check constraints.

**Basis in standard v0.1** (checked against the text):

- Constraints are checked by reading the rule **before and after** every action, for the entities and times the action touches (`form/06` §2.12).
- `before_action(…)`, `this_action.actor`, and `this_action.approver` may be used in constraints, so **status transitions and permissions** can be written as rules (`form/06` §2.12, "Reading the action").
- An action by an AI or a machine acting for someone else **must name an approver** (FACT-20). Every action must have an actor, a recorded time, and a source (FACT-19).
- **Rules may not read "now".** *T* is always given by the asker (`form/06` §2.7, "Without now").
- Computed values **may not** be recorded as facts (CALC-5).
- An implementation may calculate in any way, as long as the result is exactly the same (CALC-19).

**Limits of this paper test.**

- The `reaction` form below is a **proposal**, not part of standard v0.1.
- The other blocks (`concept`, `computed`, `constraint`, `example`) follow the v0.1 notation as seen in `guide/tour.md` and `conformance/02-inventory.md`, but have **not been run** with the reference calculator.
- The scale figures are **stated assumptions**, not measurements.

**Pass criteria for every scenario:**

1. The reaction can be written without special code.
2. It fires exactly once, at the right moment.
3. Its consequences pass the same gate and permission rules as people's actions.
4. It can be audited ("why did this happen?").
5. It can be proven with examples.
6. It does not blow up at the scale of this case.

---

## 1. The case: PT Nusantara Distribusi (fictional)

A distributor of consumer goods, including food and over-the-counter health products with expiry dates. Its customers are businesses: retail chains, minimarkets, pharmacies.

### Scale (assumptions)

| Item | Amount |
|---|---|
| Warehouses | 3 (Jakarta, Surabaya, Medan) |
| Active SKUs | 18,000 |
| Stock points (SKU × warehouse) | about 54,000 |
| Active batches with an expiry date | about 60,000 |
| B2B customer accounts | 2,400, each with a credit limit and payment terms of 30/45/60 days |
| Suppliers | 350, lead time 3–21 days |
| Sales orders per day | about 1,800 (6 lines on average → about 11,000 lines) |
| Invoices per day | about 1,800 |
| Payments per day | about 1,500 |
| Goods receipts per day | about 200 (25 lines on average) |
| Transfers between warehouses / returns per day | about 80 / about 60 |
| Open invoices at any moment | about 80,000 |
| **Actions per day** | **about 6,000** |
| **Facts per day** | **about 150,000** (about 45 million per year) |

### People and roles

12 sales admins, 4 credit controllers, 1 credit manager, 6 buyers, 1 purchasing manager, 1 finance director, 3 warehouse heads, 1 category manager, and 1 QA officer.

### Modules (illustrative names)

| Module | Author | Contents |
|---|---|---|
| `uniti/party`, `uniti/item`, `uniti/payment` | shared vocabulary (in content v1) | parties, items, payments |
| `nusa/sales` | internal team | orders, order lines, shipments |
| `nusa/inventory` | internal team | stock points, batches, receipts, transfers |
| `nusa/purchasing` | internal team | purchase orders, supplier price lists |
| `nusa/credit` | internal team | customer accounts, limits, exposure, holds |
| `nusa/receivables` | internal team | invoices, settlement, ageing |
| `partner/returns` | **another author** | customer returns |
| `market/price-watch` | **another author** | competitor prices |
| `nusa/ops` | application | installs all the modules above |

---

## 2. Proposed `reaction` form

> **A proposal, not standard v0.1.**

```uniti
reaction Order.notify_credit_hold
  label.en       Tell credit control about a held order
  definition.en  When an order goes on credit hold, the credit controller of
                 the account is told, and the agent prepares a summary.
  when becomes true:
    this.on_credit_hold
  evaluate       on actions
  then           notify   role: credit_controller of this.account
  then           propose  by agent
                 task.en  Summarise the account's payment behaviour and
                          recommend release or keep.
                 tools    read only
  late           current only
  once per       this, while true
```

| Part | Meaning |
|---|---|
| `when becomes true:` | The condition is written in the standard's ordinary rule language. The reaction fires when the condition changes from *no* (or not existing) to *yes* — the opposite of a constraint. |
| `evaluate` | When the condition is checked: `on actions` (at every action that touches it), and/or `on time` (see S3). Because rules may not read "now", for conditions that depend on time **the reaction engine supplies *T***. |
| `then` | One or more consequences: `record` (record facts through the gate), `notify` (tell a given role), `propose by agent` (an agent prepares a proposal that waits for approval), `call` (call an outside system). |
| `late` | What happens when a condition **turns out to have been true in the past** but is only learned now (see S5). |
| `once per` | The "exactly once" key: one reaction per entity while its condition stays true. It is armed again once the condition becomes false. |

**Actor and source.** Every fact recorded by a reaction has the actor "reaction `<name>` in module `<version>`" (*changed by D-94:* the actor is the system entity; the reaction is named as basis of authority) and the source "set off by action `<id>` at (*T*, *R*)". When the consequence is not certain, it must have an approver (FACT-20).

---

## 3. Scenarios

### S1 — Credit hold on an order

**Story.** Store A-0451 has a limit of IDR 500 million. Its open receivables are IDR 430 million, plus orders not yet invoiced of IDR 40 million. At 09:12 a new order of IDR 55 million comes in. The order must be **accepted** (not refused), but **held**: it may not be shipped until a credit manager releases it. The credit controller must be told, ideally together with a summary of the store's payment behaviour.

**How it is written.**

```uniti
computed CustomerAccount.exposure : number (money, position), open:
  sum(contributions)
-- contributions from nusa/receivables (open invoices) and nusa/sales (orders
-- not yet invoiced), following the pattern of Item.available in
-- conformance/02-inventory.md

computed Order.on_credit_hold : yes_no
  rule:
    at(this.ordered_at, this.account.exposure) > at(this.ordered_at, this.account.credit_limit)
    and not exists(this.credit_release)

constraint Shipment.not_while_held
  message.en   This order is on credit hold.
  rule:
    not this.order.on_credit_hold

constraint Order.release_by_credit_manager
  message.en   Only a credit manager may release a held order.
  rule:
    not exists(this.credit_release)
    or exists(before_action(this.credit_release))
    or any_match(all(Contract, k: k.employee = this_action.actor),
                 k: k.position = credit_manager)
```

Plus the reaction `Order.notify_credit_hold` from §2.

**Trace.**

1. A sales admin records order O-88123 through the API. The gate checks the constraints: none is broken. The order is **accepted**.
2. The gate asks the dependency index: which reaction conditions read something this action touched? The answer is `Order.on_credit_hold` for O-88123.
3. Before the action the condition did not exist. After the action its value is *yes*. The reaction **fires**: a notification to the credit controller for the western region, and the agent prepares a summary with **read-only** tools.
4. The warehouse tries to create a shipment. Refused by `not_while_held`.
5. The credit manager records `credit_release`. `release_by_credit_manager` passes. `on_credit_hold` becomes *no*, and `once per` is armed again.

**Findings.**

- **F1. Most ERP "automation" is not a reaction.** "The order is held" is a **computed value**, and "it may not be shipped" is a **constraint**. The only real reactions are *notifying* and *preparing a proposal*. This matches CALC-5. A reaction that records a status that could have been computed should be prevented, or at least warned about when the module is frozen.
- **F2. Reactions expose modelling mistakes.** If `ordered_at` is only a date, two orders on the same day affect each other: the morning order is also "held", because the exposure on that date already includes the afternoon order. With an *instant* type (in `form/03`), the problem disappears. Proof examples catch mistakes like this before the module is frozen.

**Result: passed.**

---

### S2 — Reordering across warehouses, with an agent proposal

**Story.** Every stock point has a reorder point. Projected stock is physical stock minus order reservations, plus goods in transit that arrive within the lead time. When projected stock falls below the reorder point, buyers want **purchase-order proposals already grouped by supplier**, respecting minimum order quantities, pack sizes, and prices. A buyer approves. Purchase orders above IDR 100 million need the finance director's approval.

**How it is written.**

```uniti
computed StockPoint.projected : number (position), open:
  sum(contributions)
-- contributions: receipts (+), shipments (−), open order reservations (−),
-- transfers in/out (±), returns (+, from the module partner/returns),
-- approved purchase orders arriving within the lead time (+)

reaction StockPoint.reorder
  label.en       Propose a reorder
  when becomes true:
    this.projected < this.reorder_point
  evaluate       on actions
  then           propose  by agent
                 task.en  Propose purchase order lines for the stock points
                          below their reorder point, grouped by supplier,
                          respecting minimum order and pack size.
                 tools    read only, draft PurchaseOrder
                 gather   15 minutes, per this.item.preferred_supplier
  late           fire marked
  once per       this, while true

constraint PurchaseOrder.large_needs_finance_director
  rule:
    this.total ≤ 100,000,000 IDR
    or (exists(this_action.approver)
        and this_action.approver ≠ this_action.actor
        and any_match(all(Contract, k: k.employee = this_action.approver),
                      k: k.position = finance_director))
```

**Trace, during the morning wave.**

1. Between 08:00 and 08:30 about 2,000 order lines come in. Each action touches only the stock points of its own lines. The gate checks the `reorder` condition **only** for those stock points, not for all 54,000.
2. About 150 stock points move "below the point". Without `gather`, 150 separate proposals would appear. With a 15-minute `gather` per supplier, the agent receives **one bundle per supplier** and prepares about 20 draft purchase orders.
3. A draft purchase order is **not a fact**. It is kept in a proposals store and waits for a buyer. Once approved, the purchase order is recorded through the gate with the actor "agent" and the approver "buyer" (FACT-20). A purchase order of IDR 140 million is still refused until the finance director is its approver.
4. Once the purchase order is recorded, the "approved purchase order" contribution raises `projected`. The condition becomes *no*, and `once per` is armed again.
5. A return from the module `partner/returns` raises stock. The condition may become *no* before the proposal is approved. A waiting proposal must then be marked "its condition no longer holds".

**Findings.**

- **F3. Gathering is needed.** At enterprise scale, one proposal per change of condition is unusable. Reactions need a time window and a grouping key.
- **F4. Waiting proposals need a place of their own**, with a status (waiting, approved, rejected, stale), linked to the condition that set them off. Where that place is remains open (Q-09).
- **F5. Contributions from another author's module** (returns) affect the condition without that module knowing about any reaction. This works **because** the condition is written on an open computed property, not on a table.

**Result: passed, with two additions (`gather`, a proposals store).**

---

### S3 — Staged dunning, set off by time

**Story.** An invoice past its due date:

- day 1: an automatic reminder to the customer;
- day 15: a second reminder, and the collector is told;
- day 30: the account is blocked, so new orders are held automatically.

No action happens at all. Only time passes.

**How it is written.**

```uniti
computed Invoice.days_overdue : number (duration, position)
  rule:
    if this.outstanding > 0 IDR and T > this.due_date
    then span(range(this.due_date, T), day)
    else 0 day

computed CustomerAccount.blocked : yes_no
  rule:
    any_match(all(Invoice, f: f.account = this), f: f.days_overdue ≥ 30 day)

reaction Invoice.first_reminder
  when becomes true:
    this.days_overdue ≥ 1 day
  evaluate       on time, at 00:05 WIB
  then           call   reminder.send  with this
  late           current only
  once per       this, while true
```

The account block is **not** written as a reaction. It is a computed value (`blocked`) that `on_credit_hold` (S1) also reads. This is F1 again.

**Trace.**

1. There are about 80,000 open invoices. Their conditions depend on *T*, and rules may not read "now". So **the reaction engine supplies *T* = today 00:05 WIB**.
2. There are two ways to know when a condition will change:
   - **Analytically.** `T > due_date` is an expression that only rises with *T*. The moment it changes can be computed: `due_date + 1 day`, as long as `outstanding > 0`. The engine keeps one schedule entry per invoice, and updates it when the invoice is paid.
   - **Periodically.** For conditions that cannot be analysed, every relevant entity is evaluated again each day at 00:05. At this scale, 80,000 evaluations per night are reasonable, **provided** `outstanding` is read incrementally, not recalculated from the whole history.
3. The customer pays on day 14. The day-15 condition never becomes *yes*. Its schedule entry is cancelled.

**Findings.**

- **F6. A reaction that depends on time must state how it is evaluated** (`evaluate on time, at …`) and its time zone. This follows directly from the standard's "without now" rule. That rule stays right; the reaction engine holds the clock.
- **F7. An index of "when will this condition next change"** is very valuable for simple time-dependent conditions (and these are the most common: due dates, expiry, contract anniversaries). Periodic evaluation is the fallback.

**Result: passed, with the addition `evaluate on time`.**

---

### S4 — Batches close to expiry

**Story.** A batch that expires within 60 days and still has stock: the category manager wants a proposal for a discount, or a transfer to a warehouse that sells faster. An expired batch may not be shipped. QA must be told.

**How it is written.**

- "Expired" is a computed value (`T ≥ this.expiry_date`).
- "May not be shipped" is a constraint.
- Only two things are reactions:
  - `Batch.near_expiry` (`propose by agent`, `evaluate on time`);
  - `Batch.expired` (`notify role: qa`).

**Trace.** There are 60,000 batches. For each, the moment of change can be computed analytically (`expiry_date − 60 days`). So the engine keeps about 60,000 schedule entries, instead of checking every batch every day. When a batch's stock runs out, its condition becomes *no* and its schedule entry is cancelled.

**Findings.** F1 and F7 again. No new need. That is a good sign: the form is general enough.

**Result: passed.**

---

### S5 — A correction into the past

**Story.** On 3 Nov, a goods receipt for SKU-7781 in Surabaya was recorded as 1,000 units. The right figure is 100. Between 4 and 7 Nov sales continued, and the system thought the stock was safe, so the `reorder` reaction did not fire and orders kept being promised. On 8 Nov the mistake is found and **corrected** (a fact of the kind *correction*, valid from 3 Nov).

**Trace.**

1. The correction comes in through the gate. Under the standard, the gate checks constraints for the entities the action touches, **at the times it touches and at every later valid time** (`form/06` §2.12). **The same scope** is used for reactions.
2. With what is known on 8 Nov, the `projected` stock of SKU-7781 in Surabaya has been below its reorder point **since 4 Nov**. The condition "turns out to have been true for 4 days".
3. The `late` policy decides what happens:

| Policy | Consequence | Fits |
|---|---|---|
| `current only` | Fires only if the condition is still true at *T* = now. If it is, it fires as an ordinary event. | reminders (S3), notifications |
| `fire marked` | Fires now with the note "true since 4 Nov, learned 8 Nov" | reordering (S2): the agent needs to know how urgent it is |
| `skip` | Does not fire for the past | reactions that only make sense at that very moment |

4. The same correction also leaves orders of 4–7 Nov short of stock. That is a computed value (*backorder*), not a reaction. If there is a reaction "tell the customer when their order is on backorder", it fires here with its own `late` policy.

**The other direction.** In S3, a payment imported on the 20th but valid on the 14th makes the day-15 reminder turn out to be **unnecessary**. The e-mail has already gone out and cannot be taken back. Because every firing is recorded with its (*T*, *R*), the system can compute **"reactions set off by knowledge that was later corrected"**. This list is excellent material for a *Notice* agent, for example to propose a letter of apology to the customer.

**Findings.**

- **F8. A reaction fires on what is known at a given *R*,** and that must be recorded. The standard's two times make this **explainable**, instead of a silent error. Other systems cannot tell "learned late" from "happening now".
- **F9. The `late` policy is part of a reaction's meaning**, not a technical detail. That is why it is written in the graph.

**Result: passed. This is the scenario that shows Uniti's advantage most clearly.**

---

### S6 — Two reactions by two authors that set each other off

**Story.**

- Module `nusa/pricing`: when the margin falls below 8%, the selling price is raised by 3% automatically (`then record`).
- Module `market/price-watch` by another author: when our price is more than 5% above the competitor's, the price is lowered to the competitor's price + 2% (`then record`).

Each module is fine on its own. When both are installed in `nusa/ops`, the price can go up and down without end.

**Trace, when the application `nusa/ops` is frozen.**

1. The graph knows what every condition **reads** and what every reaction **writes**. Reaction A writes `Item.list_price`, which condition B reads. Reaction B writes `Item.list_price`, which condition A reads (through the margin). That is a **cycle**.
2. Freezing is **refused**, with a message that names both reactions. The application's owner has two ways out:
   - change one of the reactions to `propose` (a person breaks the cycle); or
   - state a limit explicitly (for example `once per this, per day`).

**Findings.**

- **F10. Cycles must be checked at the level of the application,** when modules are combined, because no single module has a cycle. This is exactly the lesson of the PoC: *parts do not fit by themselves*. Now the answer can be checked by a machine before it happens, because reactions are written in the graph and not in code.

**Result: passed, with a cycle check at freezing.**

---

### S7 — A new version of the credit module

**Story.** `nusa/credit` v2 changes the hold rule to exposure > 90% of the limit, and is installed on 1 Dec. Under the new rule, 300 open orders suddenly meet the hold condition.

**Question.** Does the reaction `notify_credit_hold` send 300 notifications?

**Proposed answer.** No. **A change of rules is not an event in the world.**

- When a version is installed, conditions that are already true become the **baseline** and do not fire.
- Instead, the system produces one **installation impact report** for people: 300 orders are now held, here is the list. This resembles the behaviour-change report the standard already requires for replaced examples (PROOF-22).
- Reactions run for changes **after** the installation.

There is an open note. Reading the past with the module set of a given *R* is still listed as a question in ROADMAP §4 ("Reading with the module set of a past *R*"). Reactions will need a record of when a module was installed.

**Findings.**

- **F11. Installing a version produces a baseline and an impact report**, not a flood of reactions.

**Result: passed, with the baseline rule.**

---

## 4. Scale

| Source of firing | Volume per day (assumption) | What is needed |
|---|---|---|
| Actions | about 6,000 actions; each touches about 10 entities with reaction conditions → about 60,000 condition evaluations | **A dependency index** (what each condition reads) and **incremental evaluation** of values such as `exposure` and `projected` |
| Time | about 200,000 time-dependent entities (80k invoices, 60k batches, 54k stock points); most have a moment of change that can be computed | **A schedule per entity**, plus periodic evaluation as a fallback |
| Conditions that change | hundreds to a few thousand per day | A firing log, the `once per` key, `gather` |
| Agent proposals | about 50–150 per day (after `gather`) | A proposals store and an approval queue |

**Conclusion on scale.** The number of reactions is not the problem. The problem is **the cost of one evaluation of a condition**. If an account's `exposure` is recalculated from five years of invoices at every order, 60,000 evaluations per day become expensive. If it is maintained incrementally, the number is small.

So **the reaction engine and the kernel's performance problem ([C1 closing](../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing)) are one and the same investment**: a dependency index plus incremental evaluation whose results are identical to recalculating from the facts (CALC-14, CALC-19).

---

## 5. Summary of findings

### For modelling (content guidance)

- **F1.** Most ERP automation = computed values + constraints. Reactions are only for things that must *happen*: notifying, proposing, calling an outside party, or recording facts that truly cannot be computed.
- **F2.** The order of events within a day calls for an *instant* type. Proof examples for reactions catch mistakes like this.

### Candidate findings for the standard (v0.2)

Also listed in [`standard-findings.md`](../standard-findings.md).

| Candidate | Why it belongs in the graph, not only in the system |
|---|---|
| A `reaction` form: condition, how it is evaluated, consequences, `late`, `once per`, `gather` | It is organisational knowledge: *what must happen when…* |
| A fourth kind of example, for example `react`: "given these facts and this action or time, this reaction must (or must not) fire" | Follows the principle *every rule proves itself* |
| The meaning of `late` with respect to the two times (F8, F9) | Only meaningful because the standard has *T* and *R* |
| A cycle check when an application is frozen (F10) | The same principle as the checks at the freezing gate |
| A baseline when a version is installed (F11) | Related to the rules on change in `form/07` |

### For the system (not the standard)

- **An extended gate:** after the constraints pass, reaction conditions are checked with the same scope.
- **A time scheduler** with an index of "when will this condition next change", plus periodic evaluation as a fallback.
- **A firing log**: reaction, version, (*T*, *R*), triggering action. This log is the basis of `once per`, of auditing, and of the list "set off by knowledge that was later corrected".
- **A proposals store** with statuses and links to the condition that set each proposal off (Q-09).
- **An outbox** for `call` to outside systems, with safe retries.
- **Tool limits for agents per reaction** (`tools`), enforced by the system, not entrusted to the agent.
- **A dependency index and incremental evaluation shared** with the kernel ([C1 closing](../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing)).

---

## 6. Conclusion

All seven scenarios **pass on paper**. None requires the kernel to know what is in the graph, and none requires special code per case. The bridge is indeed the write gate, plus a time scheduler.

The three hardest parts, and at the same time the parts that make Uniti different:

1. **Time as a trigger** in a world without *now* (S3, S4).
2. **Knowledge that arrives late** (S5). With two times, this is explainable instead of silently wrong.
3. **Combining modules by different authors** (S6). Cycles can be found before they happen.

## 7. Questions that came up

Listed under Open in [§2](../spec/2-architecture.md#open):

- Q-10 — do reactions become a new form in the standard, or a system convention first?
- Q-09 — where are proposals that wait for approval kept?
- Q-11 — who may approve the definition of a reaction that records facts automatically? *(Answered by D-80.)*
- Q-12 — are `gather` and `late` enough as fixed options? *(Answered by D-80.)*
