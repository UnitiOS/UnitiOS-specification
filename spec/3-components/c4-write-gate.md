# C4 — Write gate

*Component file, started 3 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20). Its path: [§2 Main paths](../2-architecture.md#main-paths), path 1 (D-30). Its place in the order of work: D-91.*

## Specification

### Concept and boundaries

*(D-92)* Root question: **what may enter the organisation's record, and in what order?**

**Why a gate.** The standard asks four things of whoever records: actions are checked and recorded **one at a time, in order** (`form/06` §2.12); **the recorded time is given by the recorder**, not by the actor (FACT-15); all facts of an action are recorded **together or not at all** (FACT-18); every rejected action is kept as a **rejection record** (CALC-42). The kernel knows no meaning — mechanism, not policy, with the model's addresses as opaque labels (D-32, D-46) — so one place that knows the model and holds the order is needed. **The write gate is the recorder in the standard's sense.** The standard names the recorder (FACT-15) but never defines it (CF-29).

| The write gate does | The write gate does not (whose it is) |
|---|---|
| Gives the order and the recorded time | Compute values, constraints, and the totals of limits (C3; the write gate asks; D-100) |
| Checks that an action fits the model: form, kind of action, values | Establish who acts (C7; the write gate receives it) |
| Asks C3 to check constraints before and after the action | Store (C1, which re-checks integrity, D-44) |
| Proves approvals and enforces workflows' fences | Decide who may do what (content in modules) |
| Gives exactly one outcome per action: recorded, or a rejection record | Run reactions (it records the reactions' own actions) |
| Returns the first result to a request sent again (D-28) | Change the model (C10; it records the cut of an installation, D-23) |

**Six disciplines**

| # | Discipline | Note |
|---|---|---|
| 1 | **The one way in for new testimony.** Imports, migration, reactions, approved proposals, the birth action, and the cut of an installation all pass the gate | Relocation and recovery do not: they move a log that exists, not new testimony (D-41) |
| 2 | **Mechanism, not policy.** The list of special handling in the gate is **closed**; each item derives from **a form in the graph, a rule of the standard, or a mechanism of the system** (the kernel's life cycle, kinds of kernel, installing) — **never from the needs of one business** | Widened by the test (case 6): the two exceptions of the birth action (D-41) and what an example kernel accepts (D-43, D-88) come from mechanisms, not forms |
| 3 | **Accept as written, or reject.** The gate never changes what the writer claims: no rounding, no conversion of units, no repair. It fills in only the system's parts (D-43) | An approved proposal is recorded exactly as proposed (D-21); changes of shape happen in incoming mappings, before the gate (D-81) |
| 4 | **Every action the gate takes up ends in exactly one outcome**: recorded, a rejection record, or the first result for a request sent again | **Per action**, not per request (case 5). An action not taken up — after a stop in a request of several — is not an attempt; the door answers "not tried" (sharpened by D-93) |
| 5 | **Deterministic.** The same action, on the same state, with the same module set and the same recorded time, always gets the same outcome | Which of two actions comes first is a fact the gate gives, not a result; the outcome follows from it. Needed for scenarios, conformance, and sending rejected actions again in a scenario (Q-26) |
| 6 | **One order per kernel; the recorded time never goes back** (D-43, D-48); *D-188:* read from the kernel's one clock, the instant ([C5](c5-reactions-and-clock.md#the-clock-and-now)) | The valid time may go back; only the recorded time may not |

**Where an attempt starts.** A request with **a known actor that reads as an action** is an attempt (in an example kernel, the actor the example names, D-99): if refused, a rejection record is kept, also for a wrong form. A request with no login, or one that cannot be read as an action, is **an error at the door**, not recorded, so the kernel cannot be flooded. *Made precise by D-194:* the closed list of refusals at the door, and everything about content going on to the gate ([C6](c6-doors-in.md#concept-and-boundaries)).

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental | Two cashiers rent out the last tent at the same moment (conformance 21) | ✓ The second is checked against the first and rejected; one outcome each. *Found:* a request sent again with the same key returns the same rejection, even if the tent is free later (part F) |
| 2 | Inventory | A receipt corrected backdated, before a later sale (conformance 14) | ✓ Checked at every later time; accepted at 9, rejected at 7 though the sale is not touched; the gate adjusts nothing |
| 3 | Purchasing | A large purchase changed without an approver; then with an approver who has not approved (conformance 14, with D-21) | ✓ The constraint rejects the first; the gate's proof of approval rejects the second. The threshold is content; the gate only proves |
| 4 | Customer data | An ending that states a value (conformance 22) | ✓ A known actor, read as an action: a rejection record; the gate does not repair by dropping the value |
| 5 | System | Migrating three years of data (D-29) | ✓ Through the gate; shape changed in the mapping; recorded on the import date. *Found:* one request carries many actions; outcomes per action → discipline 4; requests of many actions → part B |
| 6 | System | The birth action into an empty kernel (D-41, D-88) | ✓ Through the gate. *Found:* its two exceptions come from the kernel's life cycle, not a form or a rule → discipline 2 widened |

### Checking one action

*(D-93)* Root question: **in which steps is one action judged, when does checking stop, and what is reported?**

**Kept from the standard:** a rejection record holds **every** rejection (`form/06` §2.13); a reject example passes only if **every** rejection reported comes from the rule it names (PROOF-32), so the set of rejections must be **the same as the reference calculator's**; the reference calculator checks the form of facts first and, if any fails, reports only those, since the state after a wrong action has no defined reading — **a choice of the calculator, not a rule** (decision 0058, item 4), which v1 keeps for its reason and for equal results; form rules and constraints are then reported together. *Noted:* the standard keeps its fact-form examples free of this choice by giving their module no constraint (decision 0058, item 2).

| Stage | Content | If it fails |
|---|---|---|
| **0. Admission** | A request key seen before → the first result (D-28); not an attempt → an error at the door (D-92) | No new record |
| **1. Frame** | The place in the order, the recorded time, the module set in force at that place (D-46), the kind of kernel (the exceptions of birth and examples, D-41, D-88). *(D-159)* **A call of a kind of action is turned into facts here**, with the state at this place, by the rule of [the format](c2-model-store/12-module-text-format.md#from-a-call-to-facts); the identifiers of new entities given or made | — |
| **2. Fact form and fit of values** | The standard's rules of fact form; a new entity's identifier never used (FACT-5); source and reason where required (FACT-19, FACT-21; in an example kernel only for examples in the system's structured form, D-99 — *since D-159* the source there filled in by the system, the example itself); an approver where required (FACT-20), through the kinds of actor (D-94); a value fits its property — type, unit, choice list, direction (D-44); the concept referred to belongs to stage 4 (D-99) | **Stop**; report only these |
| **3. Fences** | The kind of action, if one is named, exists and the action fits it (D-71, D-99); attachments exist (D-34) — *D-196:* each uploaded by this actor within the waiting time; an action with no kind only by a person holding "may add facts directly"; a workflow's fences — kind allowed, the task alive, limits per task, not its own settings (D-83); **every check of limits, also an advance approval's** (D-95); no approval through an agent's door (D-26); *(D-159)* a kind given as written holds only the steps of its own procedure (point 4 of special actions); only the subject of the task, where it limits (point 5 of agents) | **Stop**; report only these |
| **4. Structure** | Properties apply to the entity's type; references point to the right concept; required properties at every time touched (`form/04` §2.7); a type correction leaves no reference broken (D-56) | Continue; gather |
| **5. Constraints** | C3 decides the entities and times touched (*changed by D-109*; before, C9) and reads every constraint before and after, by the standard's steps (`form/06` §2.12) — after, as the kernel plus the action being checked (D-104); never with a kept value behind the latest position (D-106) | Continue; gather |
| **6. Proof of approval** | A named approver approved from their own login, in one of the three forms (D-21); the closed list in D-94; its limits are checked at stage 3 (D-95) | Continue; gather |
| **7. Outcome** | All passed: the system's parts filled in, added through the order guard (D-48), warnings returned (D-76, D-98); the evaluator learns of it from the kernel's stream (*changed by D-109*; before, C9 told). Otherwise: one rejection record with every reason gathered | Exactly one outcome |

1. **Fences stop before constraints, so nothing leaks.** An agent trying an action outside its authority must not learn "the stock would become negative". Whoever may not try need not learn the result of checking the content. The stage is also cheap.
2. **Rejected, never turned into a proposal.** A direct action of a kind that the workflow marks "as a proposal" is rejected; the agent must send the action "propose" (discipline 3).
3. **Every reason is reported** when stages 4 – 6 fail together — for example a constraint met while the proof of approval is missing, beside another constraint failing — so the writer can fix everything at once.
4. **Several actions in one request.** The unit of all or nothing is **the action**: what must enter together is one action, which kinds of action with repeating parts allow (D-71, D-81). A request **may carry several actions**, a convenience of the door; the gate takes them one at a time, in the order given, each with its own outcome. The writer chooses to **stop at the first rejection** (the default, as the PoC's agent steps did) or to **continue**. Actions not taken up are **not attempts**: the door answers "not tried", with no record. The gate **does not promise** that the actions sit next to each other in the order. The form of such a request belongs to C6.
*Widened by D-196* ([C6](c6-doors-in.md#writing-in)), named openly: **the valid time when the caller names none is given by the gate, equal to the recorded time**; **an action with no kind** (the general door) is accepted only from a person holding the right "may add facts directly", in the base module Permissions — checked at stage 3; **a file is attached only by an actor who uploaded it within the waiting time**, also when the store already holds it — proof of holding it — checked at stage 3.
5. **An approved proposal is checked through every stage again** when the approval comes in (D-30), with the frame of that moment: its recorded time and the module set in force then — except the life and limits of its task (D-95, point 7).

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | An unbalanced journal from a typo in the VAT (conformance 01); variant: one line also has no amount | ✓ Only "balanced", as the reference calculator. Variant: the missing amount (stage 4) and "balanced" not computable, so not met (CALC-39), reported together |
| 2 | Organisation | A draft posted directly (conformance 10, ordered status); variant: an agent whose workflow lacks the kind "post a document" tries the same | ✓ The constraint rejects at stage 5. Variant: stage 3 stops, "outside your workflow"; the agent learns nothing of the status rule or the document |
| 3 | Inventory | A second quantity stated while one is in force, in a sale that would also make stock negative | ✓ Stage 2 stops; stock is not checked; only the fact-form rejection, as the reference calculator |
| 4 | Rental, two modules | A return by another module's cashier pointing to a rental of the wrong concept (conformance 18) | ✓ Stage 4 rejects without stopping; no other reason; as the conformance result |
| 5 | Purchasing | An agent's proposal approved two days later, after a stricter module version was installed in between | ✓ The approval is recorded; the proposed action is checked with the frame of the approval and rejected, unchanged; both told. *Found:* what becomes of such a proposal (part C); pending proposals affected by a new version (C10) |
| 6 | Migration | One request with three actions: a customer without a required phone, an order for that customer, a payment | ✓ Stop: the customer rejected, the rest not tried. Continue: the order rejected (its reference finds no customer), the payment accepted. *Found:* "not tried" is not an outcome of the gate (discipline 4 sharpened); request keys per action (part F) |

**Limit stated openly:** the fit of values (choice lists, units, direction) is placed in stage 2, which stops; no conformance example rejects for it, so equal results with the reference calculator there are proved only by the mechanical conformance tests in implementation.

### Who acts, and approval

*(D-94)* Root question: **who stands behind each action, and how does the gate know that the approver named really approved?**

**Kept from the standard:** every action has an actor (FACT-19); **the actor is an entity**, and whether it is a person, an AI, or a machine is a fact about it (`form/01` §2.4; glossary, "Actor"); an actor not responsible alone must name an approver (FACT-20); constraints read `this_action.actor` and `this_action.approver` (`form/06` §2.12). **Who may approve is content:** in conformance case 10, an approval by the actor themselves is rejected **by the module's constraint** `approved_if_large` (example `large_approved_by_self`), so by PROOF-32 the gate must **not** add a rule "the approver differs from the actor" of its own.

**Four kinds of actor**

| Kind | Who | Approver |
|---|---|---|
| **Person** | A *Person* of `uniti/party` (D-85) | May act alone |
| **Agent** | An entity of its own (D-26) | Always |
| **Outside system** | An entity of its own, the actor of its incoming messages (D-81) | Always: the installer's advance approval, covering only the kinds of action of its mapping |
| **The system** | **One entity per kernel, recorded by the birth action**; the actor of every action a reaction records itself | Always: the installer of the version (D-23) |

1. **A reaction is not an actor.** A reaction is a form in the graph, not an entity; the standard asks for an entity. Its own actions have **the system** as actor, the address of the reaction and its module version as **basis of authority** (`form/01` §2.4), and the action that set it off as source. *Changes* "the actor is the reaction" (D-80, main path 3).
2. **An agent acting for a person stays the actor**; the person is "on behalf of" (D-26). **No new mechanism in the gate.** A permission rule that reads only the actor fails safely, since an agent is never a *Person*. The Permissions base module offers a **content pattern, "the responsible party"**: the approver if there is one, otherwise the actor. Rules written with it make **authority = the rights of the person represented ∩ the workflow** (D-83) follow by themselves. A person may give **an advance approval for one chat task**: kinds of action, limits, the life of the task.
3. **"At once" is a proposal approved at once** — one mechanism for the three forms (D-21): the approval comes from the approver's own login, then the action is checked and recorded as proposed. *D-297, decided by Fareza after the [second run of the paper test across the main paths](../../appendix/main-paths-paper-test.md#second-run--the-whole-system-step-5a):* **an agent in a chat recording a proposal is covered by the one-time permission the person gave when the task began** — as a woken agent's proposals are by the installer's advance approval (C10). The proposed action is recorded only once the person confirms. *Not chosen:* a proposal needing no approver — simpler, but an exception to "an agent's action always has an approver".
4. **The proof of approval is a closed list:** the approval exists; it was recorded **by the approver named, from their own login and through a door a person uses directly**, never an agent's door (D-26) — *D-173:* the system's confirmation page with a passkey, bound to what was shown ([C7](c7-identity.md#a-persons-own-door)); the approver is a *Person*; it is not withdrawn and not expired; **an approval of a proposal is used once**; an advance approval **covers the kind of action, stays within its limits, and names every setting changed** (D-79) — *changed by D-95:* its limits are checked at stage 3, as fences. In an example kernel the approver is only named (D-88).
5. **One fixed list of kinds of limit, for workflows and advance approvals alike**, checked by the gate: value per action, **naming the property that carries the value, per kind of action**; total and number of actions (per task, or per approval); life; per period across all tasks of a workflow (added by D-95); kinds of action covered; settings named (D-79); and **only for these entities**; *added by D-159:* **only the subject of the task** — an existing entity whose facts the action changes must be in the subject of the task, or be its key; on by default in a workflow woken by a reaction, while a chat task has no subject; *D-206:* switched off per kind of action with `beyond_subject` ([the format](c2-model-store/12-module-text-format.md#the-agent-workflow)). That an agent acts only on what it may see is a promise to the read gate. *Changes* D-21, "a rule in the module checks the limits": a rule cannot read which approval an action uses. *Widens* the workflow's list (D-83) with "only for these entities".
6. **A limit the list cannot state** — relative ("a raise of at most 10%") or conditional — is written as **a kind of action of its own, with a constraint that reads the kind of action** (D-89); the advance approval covers only that kind. A pattern for module authors, not a mechanism.
7. **An approved proposal whose action is rejected at approval is ended** (answers D-93, case 5). Trying again is a **new proposal** ("propose again"). Its status is computed: approved and its action recorded → done; approved with no action → failed to record. Never computed from rejection records (CALC-43). *D-245:* an agent that proposed is told through its workflow's summary. *D-239:* **a proposal waiting is on the approver's "my list"** ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)).

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Organisation | A purchase of 12 million approved by a manager, by a staff member, by the actor themselves (conformance 10) | ✓ The manager's approval accepted; the staff member and the actor themselves rejected **by the constraint**, as the conformance results. In an example kernel the approver is only named. *Found:* the gate adds no "approver differs from actor" → stated under "Kept" |
| 2 | Sales | Sari gives her agent an advance approval for one chat task: "record a quotation", at most 5 million each, one hour | ✓ Three quotations accepted; a fourth of 7 million rejected at stage 6 (at stage 3 since D-95). A rule written with "the responsible party" reads Sari, so what Sari may not do, her agent may not either |
| 3 | Purchasing | An agent woken by a reaction proposes an order; the manager taps "approve" twice; variant: the action fails to record | ✓ The same request key → the first result; another key → rejected by the Approvals module's rule and by "used once". Variant: "failed to record", then "propose again" |
| 4 | Payroll | The director's advance approval: "raises of at most 10%, until 31 December" | ✓ With the pattern of point 6. *Found:* a relative limit is not in the list → point 6 |
| 5 | Subscriptions | A reaction records monthly invoices; later its installer leaves the organisation | ✓ Actor the system, approver the installer. A module requiring an approver who is still a manager rejects the next invoice — failing safely. *Found:* the responsible person is the same one who left, so no one is told → handing over (C7) |
| 6 | Payments | Stripe records a payment through an incoming mapping; then sends a refund | ✓ The payment accepted under the installer's advance approval; the refund, a kind of action not covered, rejected at stage 6 (at stage 3 since D-95) |

### Agents and workflows at the gate

*(D-95)* Root question: **how does the gate keep an agent inside its fences, so that it cannot escape them by splitting its work?** The form of a workflow is the graph's (D-83); here, only what the gate checks.

1. **Every action of an agent names its task**, filled in by the door from the one-time permission (D-26) — *D-215:* under a key per workflow (D-212), named by the call itself; a task that has ended is rejected here, its rejection record kept ([C11 closing](c11-doors-out.md#closing), point 3). Stage 3 checks: the task exists; it belongs to this agent; it is alive at the recorded time; the kind of action is in "may do" of the workflow version in force at the frame (D-93). The recorded time is the gate's own, so the outcome stays deterministic. *(D-159)* So also in an example kernel: an agent's action with no live task is refused at stage 3.
2. **Tasks are opened only by mechanisms**: by the system when a reaction wakes an agent, or from a person's door when a chat session starts (D-83) — *made precise by D-175:* when the person allows the agent on the page "allow this client"; connecting again uses the same task ([C7](c7-identity.md#agents-and-outside-systems)). **An agent never opens a task**, or it could reset its limits per task at will. A task ends when its life runs out (computed), or when a person or the system ends it. An advance approval given for one task ends with it (D-94).
3. **Limits are counted from the actions recorded that name the task**, never from rejections (CALC-43). *Sharpened by D-100:* the totals are fixed formulas of the mechanism, computed by C3; the gate only decides. A proposal counts as one action; its value does not count against value limits, since a person approves it. Attempts rejected again and again are a matter for the doors' rate limits (C6).
4. **Every check of limits is a fence** (stage 3, stop): the workflow's limits and those of an advance approval alike. *D-193:* before waking, C5 starts at most as many tasks in a period as the workflow's limit of actions ([C5 closing](c5-reactions-and-clock.md#closing)). Stage 6 checks only that the approval is real. An agent over its limit learns nothing of the constraints. *Changes* D-94, point 4, which placed the limits in stage 6.
5. **One approval per workflow:** the installer's advance approval **points to** the workflow's limits instead of copying them, so no two sets of limits can disagree. Answers the hole "the overlap of a workflow's limits with advance approvals" (D-83).
6. **A new kind of limit: per period, across all tasks of a workflow** (for example at most 200 actions a day), so that a reaction firing often cannot open a thousand tasks a day, each within its own limits. **The period is a fixed window by recorded time, in the organisation's time zone** (D-54), so the outcome stays deterministic. *Widened by D-201:* **a chat task counts per workflow and per person**; a task woken by a reaction across all tasks of the workflow ([C6](c6-doors-in.md#agents-at-work)).
7. **An approved proposal is not checked against the life and limits of its task.** Those fences guard what an agent does alone; the approval is a person's act. The kind of action, structure, constraints, and the proof of approval are still checked (D-93, point 5).
8. **In an example kernel, the actor is only a name** (D-88): no approver is required by kind of actor, and no fence of agents applies. *Stated by D-99:* the gate enforces FACT-20 through the kinds of actor, so FACT-20 is not checked there. Otherwise the standard's examples with a machine actor and no approver fail (conformance 13, `b1_sales_forecast`).
9. *(D-186, a widening named openly)* **An agent's action may only touch entities there for the agent** — the check is the write gate's, using the read gate's verdict through a declared door between components; its detail with the graph's part D ([C12](c12-read-gate.md#closing), gap 9). *Detailed by D-201:* the subject of every fact and every entity referred to, in a proposal as in a direct action; an entity the action creates excepted; a refusal reads as "the entity is not there" ([C6](c6-doors-in.md#agents-at-work)). *D-207:* **an entity that does not exist counts as not there**, so both are refused `not_there` at stage 3, and checking stops; a call of a person naming an entity that does not exist is rejected at stage 4 by VALUE-16. **A change of the workflow's own settings is refused also as a proposal** (`own_setting`). A message refused may be sent again by a person from "my list", under a request key derived from its rejection record ([C6](c6-doors-in.md#closing)).

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Forecasts and schedules | A forecast model records a forecast with no approver; an automatic scheduler records a schedule approved by the head nurse (conformance 13) | ✓ As the conformance results, in an example kernel. In a main kernel the model is an agent, woken nightly, with the installer's advance approval. *Found:* point 8; the standard does not say who judges "responsible alone" (CF-30) |
| 2 | Finance | A dunning agent woken for 1,000 overdue invoices in one day | ✓ The period limit stops the 201st action at stage 3. *Found:* the fixed window (point 6); 800 rejections would mean 800 notices to the responsible person (C5) |
| 3 | Sales | Sari's agent tries to open a new task of its own, to reset its limits | ✓ Stopped at stage 3: "start a task" is never an agent's. Sari's advance approval for the task ends with it |
| 4 | Purchasing | An agent proposes three orders of 30 million each, with a limit of 50 million per task; the approval comes two days later, after the task expired | ✓ Three proposals recorded, counted as actions, not by value. *Found:* checked again at every stage, the approved action would be rejected for an expired task → point 7 |
| 5 | Studio | The Studio's agent changes the limit of its own workflow, then of another workflow; then tries to install a version | ✓ Its own: stopped (D-83, fence 3). Another: only if its advance approval names the setting (D-79), now at stage 3. Installing: a person's act (D-23); the agent may only propose |
| 6 | Inventory | A manager lowers a task's limit from 50 to 20 million while 30 million is already used | ✓ The next action is rejected: limits are read at the frame, so narrowing applies at once. Actions already recorded are not judged again |

### Special actions

*(D-96)* Root question: **which actions does the gate handle in a special way, and where does each special handling come from?** The closed list of discipline 2, gathered in one place.

| Action | Its basis | What the gate does beyond the usual stages |
|---|---|---|
| Correction and retraction | The standard's rules of fact form (FACT-9 – FACT-14, FACT-21) | Nothing, beside the warning on retracting a correction (D-76). **Retracting a type** is accepted only if no reference to the entity and no other fact of it stays in force (point 2) |
| Restore the previous value | A generic kind of action in the configuration layer (D-76, D-85) | The value stated must equal **the value read just before the correction being undone was recorded**; otherwise rejected — a plain correction is the way |
| Redaction | The standard's rules of redaction (FACT-23 – FACT-25) | A person present only — no agent, no advance approval; the same value in rejection records made unreadable too (D-55) — *made precise by D-245:* **the values in rejection records of the same entity and personal property**, found by entity and property, not by an equal value: a mistyped phone is still the person's [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section). The mark "personal data" is read from **the version used by the target fact**. *D-228:* refused while **a hold for a duty of law** is in force (`held_by_law`, [§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)) |
| Birth action | The kernel's life cycle | Its two exceptions (D-41); once only, into an empty kernel |
| Cut of an installation | The module lifecycle (D-23) | The cut names **the state of installations its preparation was built on**; rejected if another cut has entered since. New constraints do not judge the old state: an old violation does not block and is reported apart (`form/06` §2.12 step 4; `form/04` §2.7) |
| Import and migration | — | **None.** Ordinary actions with the source "import" (D-29) |
| Example kernel | The kinds of kernel | Times, actor, and approver as stated; the actor only a name (D-88, D-95). **Starting facts loaded unchecked** (PROOF-30): only the action passes the gate; *added by D-108:* they are loaded at the birth of the example kernel, **one action per recorded time, in the order of their recorded times**, so that the order never goes back; FACT-19 – FACT-21 checked only for examples in the system's structured form; no request key; the bare birth records only installations (D-99) |
| Scenario | The kinds of kernel | **Every check as in the main kernel**, so that it behaves like the real thing; applying it means recording again (D-40). *Added by D-105:* an agent's attempts there leave rejection records its responsible person can see, and count against the rate limits of the agent's doors with real attempts — not against its workflow's limits (point 3 of D-95) |
| Incoming mapping | The form of mappings (D-81) | "Find (or create)" resolved **inside the gate** (point 3) |
| Merge of duplicate entities | A generic kind of action in the configuration layer | No check of its own: the rule for retracting a type proves it complete (point 4) |

1. **Facts of a property no longer in the model** — *made precise by D-169:* in a main kernel this does not arise, since no address disappears (CHANGE-6) and no module used by facts is uninstalled (CHANGE-17); the rule stays as a guard — may still be **retracted and redacted**, since neither states a value; **not corrected**, since a new value must fit a property in force. The standard checks "the property applies to the type" only for facts that state a value (`form/04` §2.7). Otherwise wrong or personal data could be locked in forever.
2. **Retracting a type** (widens D-56 from correcting a type): accepted only if, after the action, **no fact of another entity refers to it and no other fact of it stays in force**; the kernel's door 10 finds the references. **An extension, stated openly:** the standard checks only entities the action touches, so its text would leave such references hanging; no conformance example rests on it, and retracting a whole wrong record in one action still passes (conformance 19, `wrong_record_retracted_entirely`). Widens CF-11.
3. **"Find (or create)" is resolved inside the gate, at the action's place in the order**, with the state before the action — not in the mapping before the gate (changes D-81, D-89). Two messages for one new customer arriving together would otherwise each find nothing and create two entities. Preventing duplicates is cheaper than merging them.
4. **Merging duplicate entities** (answers Q-30): one action of the generic kind **"merge entities"**, using **only the standard's kinds of fact** — every reference to B corrected to A; B's facts retracted and, where A lacks them, stated on A with the same valid time; B's type retracted; B's identifier kept on A as **a former identifier**, so that links from outside still resolve. A reason and a person present. The gate does not build the action — a tool or an agent's proposal does — and checks it with point 2. *(D-159)* **Its fence:** every fact must be one of these steps; any other fact — a change of salary slipped in — rejects the action at stage 3. A new kind given as written enters only with such a check of its own. **No new rule of reading**, so every defined result stays (CF-15). Reading "as known before the merge" still shows two entities, which is true.
5. **Patterns for those who write merges and modules:** merge into the **older** entity, or move A's type earlier in the same action, or references at earlier times are rejected (VALUE-16). A constraint such as "open invoices within the credit limit" may reject a merge, rightly: the merged truth breaks it. The person raises the limit in the same action, or the constraint exempts the kind "merge entities" by reading the kind of action (D-89).

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory | A receipt recorded twice and retracted whole; a retraction that makes stock negative; a retraction of a retraction; a phone retracted by mistake and stated again (conformance 19, 22) | ✓ As the conformance results, with no special handling. *Found:* retracting only an item's type while a sale refers to it leaves the reference hanging by the standard's text → point 2 |
| 2 | Rental | Version 3 removes a property "deposit note" holding personal data; then the customer asks for erasure (conformance 15, reversed) | ✓ Redaction accepted, a correction rejected (point 1). *Found:* the mark "personal data" must be read from the version used by the target fact (CF-31) |
| 3 | Clinic | An allergy corrected by mistake from "penicillin" to "none", then restored | ✓ "Penicillin" accepted; "amoxicillin" rejected. *Found:* "the previous value" defined as the value read just before the undone correction was recorded |
| 4 | Payments | Two Stripe messages for one new customer in the same second | ✓ The first creates, the second finds (point 3). After a merge, Stripe's identifier is stated on A, so the next "find" gives A |
| 5 | Sales | Toko Maju recorded twice: A from sales, B from Stripe with 120 invoices and another phone | ✓ 120 references corrected, a phone chosen by the writer, B's identifier kept on A. *Found:* A younger than B's first invoice, and a credit limit rejecting the merge → point 5; the completeness check is point 2 → no check of its own |
| 6 | System | Budi prepares a new version of sales; before his cut, Eva installs a new version of inventory | ✓ Budi's cut rejected; a new required phone does not block old records (`form/04` §2.7). *Found:* prepare again automatically and tell Budi (C10) |

### Order and actions at the same time

*(D-97)* Root question: **how does an action take its place in the order, how may checking run in parallel without changing any result, and what happens to a request sent again?** The logic only; the numbers and the fine grain in the joint session on storage and speed (D-49, D-91, Q-25).

**Kept:** storing is one at a time, and the kernel's order guard accepts an action only if it "follows order number *N*" (D-48); a request sent again with the same key gets the first result (D-28); an implementation may compute in any way if the result is exactly the same (CALC-19); actions are checked one at a time in the order recorded, also with the same recorded time (`form/06` §2.12).

1. **One rule of equality:** every outcome is **exactly** the one that checking all actions one at a time, in the order, would give. Parallel checking is a way to be fast, never a meaning.
2. **The place in the order and the recorded time are given when the action takes its place**, not when it arrives. An action checked again gets its frame again: recorded time, module set, life of its task, the limit per period (D-93, D-95).
3. **Optimistic checking with a read set.** The gate checks at state *N* and keeps what it read: entities and times, counts of limits, the approval used, the search of "find (or create)". *Sharpened by D-107:* the read set of constraints is returned by C3 with the check, and names **the collections gone through with their condition** ("every rental whose item is this tent"), so that a new member counts as touching it ([C3 doors](c3-evaluator.md#the-evaluators-doors), door 3). If other actions entered before it is stored, it asks C9 whether they touched its read set — *changed by D-109:* the evaluator, door 11 "still valid?", which reads those actions from the kernel directly ([C3](c3-evaluator.md#knowing-what-changed)); if not, the outcome stands; if so, it checks again. **A cut of an installation in between always forces a new check.**
4. **The read set keeps a condition with its outcome where it can** — "count < 200: yes", "stock ≥ 0: yes" — not the exact number, so that counters of limits and balances touched by every action do not put everything in a row. A new check is needed only when that outcome could change; the standard allows skipping what is proved the same (`form/06` §2.12, decision 0047). The grain is decided in the joint session.
5. **A rejection passes the same check before it is kept.** A rejection made on an old state may be wrong — stock just received. A rejection record names **the order number of the state it was checked against**.
6. **Hot items:** when actions on one item keep colliding, the gate **queues** the actions on that item and checks them one at a time. **No promise of "first come, first served"**; the standard asks for none. When the queue starts is decided in the joint session.
7. **Request keys** (sharpens D-28):

| # | Rule | Why |
|---|---|---|
| a | **One key per action**, not per request | A request may carry several actions (D-93, case 6) |
| b | The same key after a rejection returns **the same rejection**, even if the state has changed; trying again needs a new key, and the answer says "the first result for this key" | Safe to send again means never recorded twice (D-92, case 1) |
| c | **The same key with other content is an error at the door**, not recorded. The content is compared by a **fingerprint of what the writer sent**, never of the parts the gate fills in | Otherwise a sender's bug loses the second action silently |
| d | **A key is unique per actor**; between organisations, the key is the identity of the decision fact (D-22) | Two senders may pick the same key |
| e | A key **still being checked** that comes again **waits for the first result** | No action is checked twice |
| f | An action "not tried" uses no key; it may be sent again with the same key (D-93) | It is no attempt |
| g | Keys are kept with the action **and with the rejection record**, and looked up in both | A crash after storing still gives the first result |

~~**Limit stated openly:** if rejection records later get a retention period (D-28), the keys of rejected attempts go with them.~~ *D-231:* no longer a limit — a rejection record is never removed whole, only its personal values (D-229), so its key stays.

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental | Alex and Sam rent out the last tent at 15:00 (conformance 21); variant: a cut enters while both are checked | ✓ Both pass at *N*; Alex stored as *N*+1; Sam's read set touched, checked again, rejected by `no_overlap`, the record naming *N*+1 — as the conformance result. Variant: every action in progress checked again with the new version |
| 2 | Inventory | A receipt corrected back to 9 October while a sale of 10 October is checked (conformance 14) | ✓ The correction is checked at every later time, so its read set holds the stock on 10 October; one is checked again; as one at a time. *Found:* backdated actions have wide read sets and collide more (load map, C1) |
| 3 | Inventory | A sale of 5 bottles rejected at stock 3, while a receipt of 10 has just been stored | ✓ The rejection is checked (point 5), the action checked again and **accepted** |
| 4 | Retail | A flash sale: 2,000 buyers for 100 tents in 10 seconds; then a dunning agent with a limit of 200 a day | ✓ Queued after collisions; 100 accepted, 1,900 rejected by the constraint. *Found:* a count kept as a number would put every action of the workflow in a row → point 4 |
| 5 | Mobile cashier | A request sent again on a bad network; an app reusing a key for another sale; two cashiers both using "1001" | ✓ Waits, then the first result; an error at the door; no clash, per actor. *Found:* the fingerprint only of what the writer sent (rule c) |
| 6 | System | The gate stops just after the kernel stores, before answering; the reaction engine restarts | ✓ The same key finds the stored action through the kernel's door. *Found:* keys looked up in rejection records too (rule g); a reaction firing again needs a key from its firing (C5) |

### Rejections, answers, and doors

*(D-98)* Root question: **what is kept when an action is rejected, what does the writer learn of its outcome, and through which doors do other parts speak with the gate?**

**Kept from the standard:** a rejection record holds the action tried with its facts, the actor and the approver, when it was tried, and **every** rejection (`form/06` §2.13, CALC-42); every rejection by a constraint names the constraint and its address, its module with the exact version, the entity and valid time, and its message (CALC-41); a rejection record is not a fact (CALC-43); a reject example passes only if every rejection comes from the rule named (PROOF-32).

1. **The content of a rejection record:** the standard's parts, plus the system's: the order number of the state it was checked against (D-97), the kind of action, the task, on behalf of, the request key and its fingerprint, and **the stage of each reason**, with where checking stopped if it stopped (D-93; sharpened by D-99).
2. **Every reason has one of three sources, each with a stable identifier** (answers D-92, case 4):

| Source | Identifier | Example |
|---|---|---|
| A constraint in a module | Its address and module version (CALC-41) | `approved_if_large` in conformance 10 |
| A rule of the standard | **Its rule ID exactly as in the standard**, as conformance results name it | VALUE-16, FACT-14, CONCEPT-18 |
| A check of the system | **A code from the gate's closed list**, published and versioned with the system — *D-223:* **from the system's one catalogue of codes** ([§4](../4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes)) | the proof of approval; a workflow's fence; retracting a type (D-96) |

   Each also holds the entity and the valid time — for a rule of the standard, the subject of the fact and its valid time; for a constraint, the time at which it was read and failed (`form/06` §2.12 steps 1 – 2) (D-99) — a message in human words, and **whether the constraint gave no or was not computable**, with the reason of the latter — the limit of steps reached, for one (*sharpened by D-160*). The closed list of discipline 2 is thus visible to everyone. *Noted:* conformance results name a constraint by its short name; the record keeps the full address, so the test runner matches its last part.
3. **The answer to the writer** is one of five: **recorded** — the action's identifier, order number, recorded time, and warnings; **rejected** — every reason, and the warnings (*added by D-159*); **the first result for this key** (D-97); **not tried** (D-93); **an error at the door**, not recorded (D-92). *D-224:* every reason, and every answer that does not succeed, carries **whether it may be tried again** — `as_is`, `after_wait`, `after_change`, or `person_needed`, the heaviest for the whole ([§4](../4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again)). *Added by D-102:* if C3 cannot finish a frozen rule — **a fault of the system**, never a limit on cost, since frozen rules are never cut — the action is not taken up, as with "not tried": no outcome, no record, and the answer is **a system error**; it may be sent again with the same key, and it is never reported as a rejection by the rule. **Warnings are never recorded:** retracting a correction (D-76); **an old gap in a required property** (`form/04` §2.7, added by D-99); and **an old violation** — a constraint already not met before the action, which the standard reports apart (`form/06` §2.12 step 4); old violations at installing are also listed in the behaviour-change report (C10).
4. **The answer is filtered.** The record is kept whole; the answer, and every later reading of the record, pass the read gate (C12): entities, times, and values the reader may not read are marked **"closed to you"** (D-30, path 2). **A constraint's address and message stay**, so the writer knows which rule refused. *(D-160; before: module authors guided to put no data in messages)* **A message may hold values**, written as formulas on the entity that failed and computed by C3 at the same position and time as its constraint; each value passes the read gate as any meaning out, so a closed one shows "closed to you". Closes the leak noted in D-93.
5. **A door "check only"** — "would this be accepted now?": the same stages, no place in the order, nothing recorded; the answer names the state *N* and promises nothing. **Only through doors a person uses directly**, as approvals (D-26); never an agent's door (found in case 3). Used by forms, before saving, and by **the approver**, to see whether a proposal would still pass now.
6. **The gate has three doors:** submit (one or several actions, D-93); the result by request key (D-97); check only — *D-169:* C10 may give it the next set, to find the waiting proposals a new version would affect. The cut and the birth action come through submit as kinds of their own (D-96). Rejection records are read **through the kernel's door under the read gate, not through the gate**.

**Limit stated openly:** a rejection always tells **one bit** — "this rule failed". A module that must hide even that makes the kind of action a proposal for agents.

**Tested on six cases** (3 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Across domains | A rejection by a constraint (conformance 10), by rules of the standard (conformance 18, VALUE-16; conformance 22, FACT-2), by a check of the system (an approver named who never approved) | ✓ Each with its source and identifier; as the conformance results. In an example kernel no check of the system occurs, so conformance never meets a system code. *Found:* the short names of constraints in conformance (point 2) |
| 2 | Sales | A sales agent that may not see customers' debts records an order rejected by "credit limit exceeded"; variant: the entity is a warehouse it may not read | ✓ It sees the constraint and its message, not the debt; the warehouse "closed to you". *Found:* one bit always leaks → limit stated openly |
| 3 | Rental | A cashier's form calls "check only" at every change; variant: an agent calls it again and again | ✓ The form works; a pass at *N* may still be rejected at saving. *Found:* an agent could search a hidden value by halves — 10 million, 5, 7.5 … — with no trace, where real attempts leave rejection records → only through a person's doors (point 5) |
| 4 | Purchasing | A manager opens a proposal two days old, after a stricter version was installed | ✓ The approver's screen shows "would be rejected now"; fewer proposals that fail to record (D-94) |
| 5 | Sales | A new version requires a phone; 37 old customers have none; a cashier then corrects one name | ✓ The cut accepted, the 37 listed once in the report; the correction accepted (`form/04` §2.7) with a warning, not recorded |
| 6 | Personal data | A customer asks for erasure; the phone appears in 3 rejection records and in 1 proposal | ✓ Rejection records redacted (D-55). *Found:* a proposal must keep its proposed facts in a form that keeps the marks of their properties, or redaction cannot reach them (Approvals, C2) |

### Closing

*(D-99)* **A blind paper test** (3 – 4 Nov 2026). A fresh agent, without this discussion, traced 14 examples of the standard's conformance cases through this specification, reading only the system's specification and the standard's normative text — not the conformance files, the reference calculator, the guides, or the decisions. The examples were given **without** their kind, title, explanation, or result. The expected results came from the conformance files, each confirmed by running the reference calculator (all passed). Chosen before the test, across domains; the standard has no example that names several reasons at once, so an example of an old violation took that place.

| # | Example (conformance) | Standard | Traced by the specification as written | Same? |
|---|---|---|---|---|
| 1 | `unbalanced_journal` (01) | Rejected by `balanced` | The same | ✓ |
| 2 | `violating_backdated_correction` (14) | Rejected by `stock_not_negative`, t4, 5 Oct | Rejected by FACT-21: a correction with no reason | ✗ → fix 1 |
| 3 | `old_violation_does_not_block` (14) | Accepted | Accepted, with a warning | ✓ |
| 4 | `wrong_record_retracted_entirely` (19) | Accepted | Rejected by FACT-21 | ✗ → fix 1 |
| 5 | `reference_to_item_not_yet_there` (19) | Rejected by VALUE-16, j5, 15 Oct | The same | ✓ |
| 6 | `last_tent_same_moment` (21) | Rejected by `no_overlap`, r2 | The same, and also at r1 — allowed: every rejection comes from the rule named (PROOF-32) | ✓ |
| 7 | `correct_name_of_old_record` (21) | Accepted | Rejected by FACT-21 | ✗ → fix 1 |
| 8 | `large_approved_by_manager` (10) | Accepted | The same | ✓ |
| 9 | `large_approved_by_self` (10) | Rejected by `approved_if_large` | The same; the gate adds no rule of its own | ✓ |
| 10 | `draft_straight_to_posted` (10) | Rejected by `ordered_status` | The same | ✓ |
| 11 | `return_through_other_cashier` (18) | Rejected by VALUE-16, x1 | The same | ✓ |
| 12 | `second_statement_of_the_phone` (22) | Rejected by FACT-14, c1, 1 Nov | The same | ✓ |
| 13 | `state_the_phone_again` (22) | Accepted | The same | ✓ |
| 14 | `b1_sales_forecast` (13) | Accepted | The same | ✓ |

**11 of 14 as written; 14 of 14 with fix 1.** Fixed by this decision, in the texts named:

| # | Gap found | Fix |
|---|---|---|
| 1 | **The rules of source, approver, and reason (FACT-19 – FACT-21) in an example kernel:** an example in the standard's notation cannot carry a source or a reason (`form/08` §2.3), and the reference calculator does not check them; stage 2 did, so every correction or retraction in a conformance example would fail | In an example kernel they are checked **only for examples in the system's structured form**, which carry them (C2 rules and examples, point 3); not for examples in the standard's notation, as the reference calculator *Changed by D-159:* there the source is filled in by the system, the example itself; a reason may be written on any action of an example in the structured form, and is checked |
| 2 | The starting facts of an example were not said to be unchecked (PROOF-30) | They are loaded unchecked; only the action passes the gate |
| 3 | A warning for an old gap in a required property was in a test case of D-98, not in its list | A third kind of warning (`form/04` §2.7) |
| 4 | Which entity and time a rule of the standard names | The subject of the fact and its valid time, as the reference calculator |
| 5 | The concept referred to (VALUE-16) sat in two stages | Stage 4, with the structure — the reference calculator gathers it with CONCEPT-6, CONCEPT-18, and the constraints; the kernel's text made precise |
| 6 | The time a rejection names: "the action's time" (D-78) against "where the constraint failed" (CALC-41; 5 Oct in conformance 14) | The time at which the constraint was read and failed — a time the action touches or a later valid time (`form/06` §2.12 steps 1 – 2); D-78's text corrected |
| 7 | Whether a kind of action and a request key are required; "a known actor" in an example kernel | A kind of action is checked if named (the general door stays, D-71); no request key in an example kernel; there the known actor is the name the example states |
| 8 | "Door 10" could be the kernel's or the graph's | The kernel's door 10 |
| 9 | "The stage where checking stopped" for reasons gathered | The stage of **each** reason, and where checking stopped if it stopped |
| 10 | FACT-20 in an example kernel only implied | Stated: the gate enforces FACT-20 through the kinds of actor (D-94), so it is not checked there (CF-30) |
| 11 | What the bare birth of an example kernel records | Only its installations: no organisation, founder, or system entity. *Kept by D-162:* so no defaults of settings either; an example states the settings it needs |

**Consistency check** (4 Nov 2026). Six texts left behind by the decisions above were fixed: the stage in D-94's case 2; main path 1 in §2 (the frame, fences, and structure before constraints; the place and recorded time given at storing, D-97; the answer filtered, D-98); main path 4 (an approved proposal rejected is ended, D-94); the kernel's door for request keys (also rejection records, D-97); the note on "find the entity" (D-96); and the hand-offs to C6 gathered in its notes in §2. Every open question has its place: Q-25 in the joint session on storage and speed; Q-30 answered (D-96); the hand-offs noted in C5, C6, C7, C10, C12, the joint session, and the graph's Approvals.

**Compared with the plan.** All seven parts were discussed as planned, and every question "to answer" was answered. Decided outside the plan, each named openly when proposed, with the texts it changed fixed when recorded:

| Part | Outside the plan | Changed or widened |
|---|---|---|
| C | The system as a fourth kind of actor; one fixed list of limits checked by the gate; "the responsible party"; a handover list | D-80 (the reaction as actor), D-21 (limits checked by a rule); base modules; a note for C7 |
| D | A limit per period across tasks | D-83, the form of a workflow |
| E | Retracting a type; "find (or create)" inside the gate | D-56; D-81 and D-89 |
| G | The door "check only" | — |
| Closing | A blind test by a fresh agent, at Fareza's request | D-78's text on the time a rejection names |

**The write gate is closed** (D-99).

**Widened by C13** ([part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279, D-280): a refusal names the part of the action at fault, never a closed value; the writing of formatted text checked; a pointer's document existing and open to the actor (D-290), its place's form checked; approvals of a list recorded apart, referring to one confirmation.

## Open

*Answered:* Q-25, the speed target for the write gate and the kernel — at the closing of the joint session ([C1 closing](c1-kernel/06-closing.md#closing), D-155): the targets set (D-115) and met at Nusantara's volume, writing one after another thin; when hot items are queued is set in implementation.

### Discussion plan

Agreed by Fareza on 3 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). **Boundary:** the write gate does not compute (C3), does not establish who acts (C7), and does not store (C1).

| Part | Main question |
|---|---|
| **A. Concept and boundaries** | **Decided (D-92)**; see Specification |
| **B. Checking one action** | **Decided (D-93)**; see Specification |
| **C. Who acts, and approval** | **Decided (D-94)**; see Specification |
| **D. Agents and workflows at the gate** | **Decided (D-95)**; see Specification |
| **E. Special actions** | **Decided (D-96)**; see Specification. Q-30 answered |
| **F. Order and actions at the same time** | **Decided (D-97)**; see Specification. Both questions answered: rules b and a of request keys |
| **G. Rejections, answers, and doors** | **Decided (D-98)**; see Specification. The three sources answered by point 2 |
| **Closing** | **Done (D-99)**: blind test, consistency check, and comparison with this plan; see Specification |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| Filling in the parts of an action and a fact: identifiers, order number, recorded time, version used; checking new identifiers, the approver, the kind of action, attachments | [C1 content](c1-kernel/03-content.md) (D-43, D-44, D-46, D-34) |
| Checking that a value fits its property (the model's side; the kernel checks form) | [C1 content](c1-kernel/03-content.md) (D-44) |
| Type corrections checked against references from other entities | [C1 content](c1-kernel/03-content.md) (D-56) |
| The warning on retracting a correction; the kind of action "restore the previous value" | [C1 content](c1-kernel/03-content.md#reading-at-two-times) (D-76) |
| The order guard ("this follows order number *N*"); finding an action by its request key | [C1 doors](c1-kernel/04-doors.md#doors) (D-48, D-28); how the gate uses them: D-97 |
| The proof of approval; three forms; approved proposals recorded automatically | [§2 Approval](../2-architecture.md#approval), [§2 Main paths](../2-architecture.md#main-paths) (D-21, D-30) |
| An advance approval covers a setting only if it names it | [C2 settings](c2-model-store/06-settings.md#the-marker-for-settings) (D-79) |
| A workflow's fences and limits per task; no agent changes its own workflow's settings | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83, D-89); what the gate checks: D-95 |
| "Find (or create) the entity" for incoming mappings | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81, D-89); resolved inside the gate (D-96) |
| The kind of an actor; generic kinds of action only in the configuration layer | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-85) |
| A minimal redaction action | [C1 personal data](c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction) (D-55) |
| The birth action; example kernels accepting stated times, actors, and approvers | [C1 content](c1-kernel/03-content.md) (D-43, D-88) |
| The cut of an installation, one fact in the write gate's order | [§2 Module lifecycle](../2-architecture.md#module-lifecycle) (D-23) |
| The graph's doors for the write gate | [C2 doors](c2-model-store/03-doors.md#doors), doors 6 – 13 (D-90) |

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created.*

- **From mappings (D-81):** "find the entity" — an outside identifier → the entity that holds it — zero or two matches reject with a reason; resolved inside the gate (D-96). Its index on such properties, or kernel door 3 with a filter, goes to the joint session on storage and speed.
- **Flows are written in modules,** using `form/06` §2.12 ("Reading the action"): `before_action(…)` reads the state before the action, so status transitions can be written as constraints; `this_action.actor` and `this_action.approver` read who records and who approves. A flow is made of events (facts), state (computed values), and transition rules (constraints). What the standard does not have is "and then the system does what" — that is a reaction (C5).
- **Constraints** are checked before and after every action, for the entities and times it touches (CALC-38, §2.12); every rejected action is recorded as a rejection record (CALC-42, §2.13). Every fact is recorded by exactly one action, all or nothing (FACT-18).
- **Human approval at two levels:** (1) when the graph or a module is built — people approve a module version, and the module states what agents may do and which actions need an approver; (2) at run time — the graph decides; an action that needs approval is refused until there is a valid approver. Approval rules are data that people approved, not hidden code.

### From the draft of the module format (D-152)

- **Holes the draft hands to the write gate**, kept there, not copied: what an agent may do is not tied to the subject of its task ([agent workflow, hole 16](../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)); with the evaluator, the message of a constraint that holds values ([mappings, hole 24](../../test/Q-15-module-format/format.md#holes-of-the-mappings)). Taken up at the paper test across the main paths: the first by D-159 (only the subject of the task), the second by D-160 (a message may hold values).
