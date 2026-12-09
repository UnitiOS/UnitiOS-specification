# C4 — Write gate

*In short:* the write gate is **the recorder in the standard's sense** and **the one way in for new testimony**: it gives every action its place in the order and its recorded time, judges it in fixed stages — frame, fact form, fences, structure, constraints asked of C3, proof of approval — and gives **exactly one outcome per action**, recorded or a rejection record holding every reason. It computes nothing, establishes no identity, and stores nothing; who may do what is content in modules. Its main decisions: fences stop before constraints, so whoever may not try learns nothing; four kinds of actor, the system among them, and one fixed list of limits for workflows and advance approvals alike; a closed list of special actions, each derived from a form, a rule of the standard, or a mechanism; checking in parallel, every outcome equal to checking one at a time; three doors — submit, the result by request key, and "check only" for persons. Its place: [§2 Components](../2-architecture.md#components) (D-20); its path: [§2 Main paths](../2-architecture.md#main-paths), path 1 (D-30).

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
| 2 | **Mechanism, not policy.** The list of special handling in the gate is **closed**; each item derives from **a form in the graph, a rule of the standard, or a mechanism of the system** (the kernel's life cycle, kinds of kernel, installing) — **never from the needs of one business** | The two exceptions of the birth action (D-41) and what an example kernel accepts (D-43, D-88) come from mechanisms, not forms (case 6) |
| 3 | **Accept as written, or reject.** The gate never changes what the writer claims: no rounding, no conversion of units, no repair. It fills in only the system's parts (D-43) | An approved proposal is recorded exactly as proposed (D-21); changes of shape happen in incoming mappings, before the gate (D-81) |
| 4 | **Every action the gate takes up ends in exactly one outcome**: recorded, a rejection record, or the first result for a request sent again | **Per action**, not per request (case 5). An action not taken up — after a stop in a request of several — is not an attempt; the door answers "not tried" (D-93) |
| 5 | **Deterministic.** The same action, on the same state, with the same module set and the same recorded time, always gets the same outcome | Which of two actions comes first is a fact the gate gives, not a result; the outcome follows from it. Needed for scenarios, conformance, and sending rejected actions again in a scenario (Q-26) |
| 6 | **One order per kernel; the recorded time never goes back** (D-43, D-48); *D-188:* read from the kernel's one clock, the instant ([C5](c5-reactions-and-clock.md#the-clock-and-now); [door 1](c5-reactions-and-clock.md#its-doors)) | The valid time may go back; only the recorded time may not |

**Where an attempt starts.** A request with **a known actor that reads as an action** is an attempt (in an example kernel, the actor the example names, D-99): if refused, a rejection record is kept, also for a wrong form. A request with no login, or one that cannot be read as an action, is **an error at the door**, not recorded, so the kernel cannot be flooded. The closed list of refusals at the door, and everything about content going on to the gate: [C6](c6-doors-in.md#concept-and-boundaries) (D-194).

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental | Two cashiers rent out the last tent at the same moment (conformance 21) | ✓ The second is checked against the first and rejected; one outcome each. *Found:* a request sent again with the same key returns the same rejection, even if the tent is free later ([order and actions at the same time](#order-and-actions-at-the-same-time), rule b) |
| 2 | Inventory | A receipt corrected backdated, before a later sale (conformance 14) | ✓ Checked at every later time; accepted at 9, rejected at 7 though the sale is not touched; the gate adjusts nothing |
| 3 | Purchasing | A large purchase changed without an approver; then with an approver who has not approved (conformance 14, with D-21) | ✓ The constraint rejects the first; the gate's proof of approval rejects the second. The threshold is content; the gate only proves |
| 4 | Customer data | An ending that states a value (conformance 22) | ✓ A known actor, read as an action: a rejection record; the gate does not repair by dropping the value |
| 5 | System | Migrating three years of data (D-29) | ✓ Through the gate; shape changed in the mapping; recorded on the import date. *Found:* one request carries many actions; outcomes per action → discipline 4; requests of many actions → [checking one action](#checking-one-action), point 4 |
| 6 | System | The birth action into an empty kernel (D-41, D-88) | ✓ Through the gate. *Found:* its two exceptions come from the kernel's life cycle, not a form or a rule → discipline 2 |

### Checking one action

*(D-93)* Root question: **in which steps is one action judged, when does checking stop, and what is reported?**

**Kept from the standard:** a rejection record holds **every** rejection (`form/06` §2.13); a reject example passes only if **every** rejection reported comes from the rule it names (PROOF-32), so the set of rejections must be **the same as the reference calculator's**; the reference calculator checks the form of facts first and, if any fails, reports only those, since the state after a wrong action has no defined reading — **a choice of the calculator, not a rule** (decision 0058, item 4), which v1 keeps for its reason and for equal results; form rules and constraints are then reported together. *Noted:* the standard keeps its fact-form examples free of this choice by giving their module no constraint (decision 0058, item 2).

| Stage | Content | If it fails |
|---|---|---|
| **0. Admission** | A request key seen before → the first result (D-28); not an attempt → an error at the door (D-92) | No new record |
| **1. Frame** | The place in the order, the recorded time, the module set in force at that place (D-46), the kind of kernel (the exceptions of birth and examples, D-41, D-88). *(D-159)* **A call of a kind of action is turned into facts here**, with the state at this place, by the rule of [the format](c2-model-store/12-module-text-format.md#from-a-call-to-facts); the identifiers of new entities given or made | — |
| **2. Fact form and fit of values** | The standard's rules of fact form; a new entity's identifier never used (FACT-5); source and reason where required (FACT-19, FACT-21; in an example kernel only for examples in the system's structured form, which carry them, D-99 — not for examples in the standard's notation, which cannot carry them (`form/08` §2.3), as the reference calculator; in the structured form the source is filled in by the system, the example itself, and a reason may be written on any action and is checked, D-159); an approver where required (FACT-20), through the kinds of actor (D-94); a value fits its property — type, unit, choice list, direction (D-44); the concept referred to (VALUE-16) belongs to stage 4, as the reference calculator gathers it with CONCEPT-6, CONCEPT-18, and the constraints (D-99) | **Stop**; report only these |
| **3. Fences** | The kind of action, if one is named, exists and the action fits it (D-71, D-99); attachments exist (D-34) — *D-196:* each uploaded by this actor within the waiting time; an action with no kind only by a person holding "may add facts directly"; a workflow's fences — kind allowed, the task alive, limits per task, not its own settings (D-83); **every check of limits, also an advance approval's** (D-95); no approval through an agent's door (D-26); *(D-159)* a kind given as written holds only the steps of its own procedure (point 4 of special actions); only the subject of the task, where it limits (point 5 of [who acts, and approval](#who-acts-and-approval)) | **Stop**; report only these |
| **4. Structure** | Properties apply to the entity's type; references point to the right concept; required properties at every time touched (`form/04` §2.7); a type correction leaves no reference broken (D-56) | Continue; gather |
| **5. Constraints** | C3 decides the entities and times touched (D-109) and reads every constraint before and after, by the standard's steps (`form/06` §2.12) — after, as the kernel plus the action being checked (D-104); never with a kept value behind the latest position (D-106) | Continue; gather |
| **6. Proof of approval** | A named approver approved from their own login, in one of the three forms (D-21); the closed list in D-94; its limits are checked at stage 3 (D-95) | Continue; gather |
| **7. Outcome** | All passed: the system's parts filled in, added through the order guard (D-48), warnings returned (D-76, D-98); the evaluator learns of it from the kernel's stream (D-109). Otherwise: one rejection record with every reason gathered | Exactly one outcome |

1. **Fences stop before constraints, so nothing leaks.** An agent trying an action outside its authority must not learn "the stock would become negative". Whoever may not try need not learn the result of checking the content. The stage is also cheap.
2. **Rejected, never turned into a proposal.** A direct action of a kind that the workflow marks "as a proposal" is rejected; the agent must send the action "propose" (discipline 3).
3. **Every reason is reported** when stages 4 – 6 fail together — for example a constraint met while the proof of approval is missing, beside another constraint failing — so the writer can fix everything at once.
4. **Several actions in one request.** The unit of all or nothing is **the action**: what must enter together is one action, which kinds of action with repeating parts allow (D-71, D-81). A request **may carry several actions**, a convenience of the door; the gate takes them one at a time, in the order given, each with its own outcome. The writer chooses to **stop at the first rejection** (the default, as the PoC's agent steps did) or to **continue**. Actions not taken up are **not attempts**: the door answers "not tried", with no record. The gate **does not promise** that the actions sit next to each other in the order. The form of such a request belongs to C6.
*D-196* ([C6](c6-doors-in.md#writing-in)): **the valid time when the caller names none is given by the gate, equal to the recorded time**; **an action with no kind** (the general door) is accepted only from a person holding the right "may add facts directly", in the base module Permissions — checked at stage 3; **a file is attached only by an actor who uploaded it within the waiting time**, also when the store already holds it — proof of holding it — checked at stage 3.
5. **An approved proposal is checked through every stage again** when the approval comes in (D-30), with the frame of that moment: its recorded time and the module set in force then — except the life and limits of its task (D-95, point 7).

**Checks for the shell** ([C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279): the writing of formatted text checked; for a pointer to a place, its document existing and open to the actor (D-290), and its place's form checked.

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | An unbalanced journal from a typo in the VAT (conformance 01); variant: one line also has no amount | ✓ Only "balanced", as the reference calculator. Variant: the missing amount (stage 4) and "balanced" not computable, so not met (CALC-39), reported together |
| 2 | Organisation | A draft posted directly (conformance 10, ordered status); variant: an agent whose workflow lacks the kind "post a document" tries the same | ✓ The constraint rejects at stage 5. Variant: stage 3 stops, "outside your workflow"; the agent learns nothing of the status rule or the document |
| 3 | Inventory | A second quantity stated while one is in force, in a sale that would also make stock negative | ✓ Stage 2 stops; stock is not checked; only the fact-form rejection, as the reference calculator |
| 4 | Rental, two modules | A return by another module's cashier pointing to a rental of the wrong concept (conformance 18) | ✓ Stage 4 rejects without stopping; no other reason; as the conformance result |
| 5 | Purchasing | An agent's proposal approved two days later, after a stricter module version was installed in between | ✓ The approval is recorded; the proposed action is checked with the frame of the approval and rejected, unchanged; both told. *Found:* what becomes of such a proposal ([who acts, and approval](#who-acts-and-approval), point 7); pending proposals affected by a new version (C10) |
| 6 | Migration | One request with three actions: a customer without a required phone, an order for that customer, a payment | ✓ Stop: the customer rejected, the rest not tried. Continue: the order rejected (its reference finds no customer), the payment accepted. *Found:* "not tried" is not an outcome of the gate (discipline 4); request keys per action ([order and actions at the same time](#order-and-actions-at-the-same-time), rule a) |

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

1. **A reaction is not an actor.** A reaction is a form in the graph, not an entity; the standard asks for an entity. Its own actions have **the system** as actor, the address of the reaction and its module version as **basis of authority** (`form/01` §2.4), and the action that set it off as source.
2. **An agent acting for a person stays the actor**; the person is "on behalf of" (D-26). **No new mechanism in the gate.** A permission rule that reads only the actor fails safely, since an agent is never a *Person*. The Permissions base module offers a **content pattern, "the responsible party"**: the approver if there is one, otherwise the actor. Rules written with it make **authority = the rights of the person represented ∩ the workflow** (D-83) follow by themselves. A person may give **an advance approval for one chat task**: kinds of action, limits, the life of the task.
3. **"At once" is a proposal approved at once** — one mechanism for the three forms (D-21): the approval comes from the approver's own login, then the action is checked and recorded as proposed. *D-297:* **an agent in a chat recording a proposal is covered by the one-time permission the person gave when the task began** — as a woken agent's proposals are by the installer's advance approval (C10). The proposed action is recorded only once the person confirms. *Not chosen:* a proposal needing no approver — simpler, but an exception to "an agent's action always has an approver".
4. **The proof of approval is a closed list:** the approval exists; it was recorded **by the approver named, from their own login and through a door a person uses directly**, never an agent's door (D-26) — *D-173:* the system's confirmation page with a passkey, bound to what was shown ([C7](c7-identity.md#a-persons-own-door)); the approver is a *Person*; it is not withdrawn and not expired; **an approval of a proposal is used once**; an advance approval **covers the kind of action, stays within its limits, and names every setting changed** (D-79) — its limits checked at stage 3, as fences (D-95). **Approvals given in one confirmation for a list are recorded apart**, each referring to that one confirmation ([C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-280). In an example kernel the approver is only named (D-88).
5. **One fixed list of kinds of limit, for workflows and advance approvals alike**, checked by the gate: value per action, **naming the property that carries the value, per kind of action**; total and number of actions (per task, or per approval); life; per period across all tasks of a workflow (D-95); kinds of action covered; settings named (D-79); **only for these entities**; and **only the subject of the task** (D-159) — an existing entity whose facts the action changes must be in the subject of the task, or be its key; on by default in a workflow woken by a reaction, while a chat task has no subject; *D-206:* switched off per kind of action with `beyond_subject` ([the format](c2-model-store/12-module-text-format.md#the-agent-workflow)). That an agent acts only on what it may see is a promise to the read gate. The limits are checked by the gate, not by a rule in the module (D-21): a rule cannot read which approval an action uses. The workflow's list (D-83) holds "only for these entities" too.
6. **A limit the list cannot state** — relative ("a raise of at most 10%") or conditional — is written as **a kind of action of its own, with a constraint that reads the kind of action** (D-89); the advance approval covers only that kind. A pattern for module authors, not a mechanism.
7. **An approved proposal whose action is rejected at approval is ended.** Trying again is a **new proposal** ("propose again"). Its status is computed: approved and its action recorded → done; approved with no action → failed to record. Never computed from rejection records (CALC-43). *D-245:* an agent that proposed is told through its workflow's summary. *D-239:* **a proposal waiting is on the approver's "my list"** ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)).

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Organisation | A purchase of 12 million approved by a manager, by a staff member, by the actor themselves (conformance 10) | ✓ The manager's approval accepted; the staff member and the actor themselves rejected **by the constraint**, as the conformance results. In an example kernel the approver is only named. *Found:* the gate adds no "approver differs from actor" → stated under "Kept" |
| 2 | Sales | Sari gives her agent an advance approval for one chat task: "record a quotation", at most 5 million each, one hour | ✓ Three quotations accepted; a fourth of 7 million rejected at stage 3 (D-95). A rule written with "the responsible party" reads Sari, so what Sari may not do, her agent may not either |
| 3 | Purchasing | An agent woken by a reaction proposes an order; the manager taps "approve" twice; variant: the action fails to record | ✓ The same request key → the first result; another key → rejected by the Approvals module's rule and by "used once". Variant: "failed to record", then "propose again" |
| 4 | Payroll | The director's advance approval: "raises of at most 10%, until 31 December" | ✓ With the pattern of point 6. *Found:* a relative limit is not in the list → point 6 |
| 5 | Subscriptions | A reaction records monthly invoices; later its installer leaves the organisation | ✓ Actor the system, approver the installer. A module requiring an approver who is still a manager rejects the next invoice — failing safely. *Found:* the responsible person is the same one who left, so no one is told → handing over (C7) |
| 6 | Payments | Stripe records a payment through an incoming mapping; then sends a refund | ✓ The payment accepted under the installer's advance approval; the refund, a kind of action not covered, rejected at stage 3 (D-95) |

### Agents and workflows at the gate

*(D-95)* Root question: **how does the gate keep an agent inside its fences, so that it cannot escape them by splitting its work?** The form of a workflow is the graph's (D-83); here, only what the gate checks.

1. **Every action of an agent names its task**, filled in by the door from the one-time permission (D-26) — *D-215:* under a key per workflow (D-212), named by the call itself; a task that has ended is rejected here, its rejection record kept ([C11, waking agents](c11-doors-out.md#waking-agents)). Stage 3 checks: the task exists; it belongs to this agent; it is alive at the recorded time; the kind of action is in "may do" of the workflow version in force at the frame (D-93). The recorded time is the gate's own, so the outcome stays deterministic. *(D-159)* So also in an example kernel: an agent's action with no live task is refused at stage 3.
2. **Tasks are opened only by mechanisms**: by the system when a reaction wakes an agent, or from a person's door when a chat session starts (D-83) — when the person allows the agent on the page "allow this client"; connecting again uses the same task (D-175, [C7](c7-identity.md#agents-and-outside-systems)). **An agent never opens a task**, or it could reset its limits per task at will. A task ends when its life runs out (computed), or when a person or the system ends it. An advance approval given for one task ends with it (D-94).
3. **Limits are counted from the actions recorded that name the task**, never from rejections (CALC-43). The totals are fixed formulas of the mechanism, computed by C3; the gate only decides (D-100). A proposal counts as one action; its value does not count against value limits, since a person approves it. Attempts rejected again and again are a matter for the doors' rate limits (C6).
4. **Every check of limits is a fence** (stage 3, stop): the workflow's limits and those of an advance approval alike. *D-193:* before waking, C5 starts at most as many tasks in a period as the workflow's limit of actions ([C5 closing](c5-reactions-and-clock.md#closing)). Stage 6 checks only that the approval is real. An agent over its limit learns nothing of the constraints.
5. **One approval per workflow:** the installer's advance approval **points to** the workflow's limits instead of copying them, so no two sets of limits can disagree.
6. **A kind of limit per period, across all tasks of a workflow** (for example at most 200 actions a day), so that a reaction firing often cannot open a thousand tasks a day, each within its own limits. **The period is a fixed window by recorded time, in the organisation's time zone** (D-54), so the outcome stays deterministic. **A chat task counts per workflow and per person**; a task woken by a reaction across all tasks of the workflow ([C6](c6-doors-in.md#agents-at-work), D-201).
7. **An approved proposal is not checked against the life and limits of its task.** Those fences guard what an agent does alone; the approval is a person's act. The kind of action, structure, constraints, and the proof of approval are still checked (D-93, point 5).
8. **In an example kernel, the actor is only a name** (D-88): no approver is required by kind of actor, and no fence of agents applies. The gate enforces FACT-20 through the kinds of actor, so FACT-20 is not checked there (D-99). Otherwise the standard's examples with a machine actor and no approver fail (conformance 13, `b1_sales_forecast`).
9. *(D-186)* **An agent's action may only touch entities there for the agent** — the check is the write gate's, using the read gate's verdict through a declared door between components — its door 9 ([C12](c12-read-gate.md#its-doors)) ([C12](c12-read-gate.md#closing), gap 9): the subject of every fact and every entity referred to, in a proposal as in a direct action; an entity the action creates excepted; a refusal reads as "the entity is not there" ([C6](c6-doors-in.md#agents-at-work), D-201). *D-207:* **an entity that does not exist counts as not there**, so both are refused `not_there` at stage 3, and checking stops; a call of a person naming an entity that does not exist is rejected at stage 4 by VALUE-16. **A change of the workflow's own settings is refused also as a proposal** (`own_setting`). A message refused may be sent again by a person from "my list", under a request key derived from its rejection record ([C6](c6-doors-in.md#closing)).

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Forecasts and schedules | A forecast model records a forecast with no approver; an automatic scheduler records a schedule approved by the head nurse (conformance 13) | ✓ As the conformance results, in an example kernel. In a main kernel the model is an agent, woken nightly, with the installer's advance approval. *Found:* point 8; the standard does not say who judges "responsible alone" (CF-30) |
| 2 | Finance | A dunning agent woken for 1,000 overdue invoices in one day | ✓ The period limit stops the 201st action at stage 3. *Found:* the fixed window (point 6); 800 rejections would mean 800 notices to the responsible person (C5) |
| 3 | Sales | Sari's agent tries to open a new task of its own, to reset its limits | ✓ Stopped at stage 3: "start a task" is never an agent's. Sari's advance approval for the task ends with it |
| 4 | Purchasing | An agent proposes three orders of 30 million each, with a limit of 50 million per task; the approval comes two days later, after the task expired | ✓ Three proposals recorded, counted as actions, not by value. *Found:* checked again at every stage, the approved action would be rejected for an expired task → point 7 |
| 5 | Studio | The Studio's agent changes the limit of its own workflow, then of another workflow; then tries to install a version | ✓ Its own: stopped (D-83, fence 3). Another: only if its advance approval names the setting (D-79), at stage 3. Installing: a person's act (D-23); the agent may only propose |
| 6 | Inventory | A manager lowers a task's limit from 50 to 20 million while 30 million is already used | ✓ The next action is rejected: limits are read at the frame, so narrowing applies at once. Actions already recorded are not judged again |

### Special actions

*(D-96)* Root question: **which actions does the gate handle in a special way, and where does each special handling come from?** The closed list of discipline 2, gathered in one place.

| Action | Its basis | What the gate does beyond the usual stages |
|---|---|---|
| Correction and retraction | The standard's rules of fact form (FACT-9 – FACT-14, FACT-21) | Nothing, beside the warning on retracting a correction (D-76). **Retracting a type** is accepted only if no reference to the entity and no other fact of it stays in force (point 2) |
| Restore the previous value | A generic kind of action in the configuration layer (D-76, D-85) | The value stated must equal **the value read just before the correction being undone was recorded**; otherwise rejected — a plain correction is the way |
| Redaction | The standard's rules of redaction (FACT-23 – FACT-25) | A person present only — no agent, no advance approval; **the values in rejection records of the same entity and personal property** made unreadable too, found by entity and property, not by an equal value: a mistyped phone is still the person's (D-55; D-245, [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section)). The mark "personal data" is read from **the version used by the target fact**. *D-228:* refused while **a hold for a duty of law** is in force (`held_by_law`, [§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)) |
| Birth action | The kernel's life cycle | Its two exceptions (D-41); once only, into an empty kernel |
| Cut of an installation | The module lifecycle (D-23) | The cut names **the state of installations its preparation was built on**; rejected if another cut has entered since. New constraints do not judge the old state: an old violation does not block and is reported apart (`form/06` §2.12 step 4; `form/04` §2.7) |
| Import and migration | — | **None.** Ordinary actions with the source "import" (D-29) |
| Example kernel | The kinds of kernel | Times, actor, and approver as stated; the actor only a name (D-88, D-95). **Starting facts loaded unchecked** (PROOF-30): only the action passes the gate; they are loaded at the birth of the example kernel, **one action per recorded time, in the order of their recorded times**, so that the order never goes back (D-108); FACT-19 – FACT-21 checked only for examples in the system's structured form; no request key; the bare birth records only installations — no organisation, founder, or system entity (D-99), so no defaults of settings either; an example states the settings it needs (D-162) |
| Scenario | The kinds of kernel | **Every check as in the main kernel**, so that it behaves like the real thing; applying it means recording again (D-40). An agent's attempts there leave rejection records its responsible person can see, and count against the rate limits of the agent's doors with real attempts — not against its workflow's limits (point 3 of D-95) (D-105) |
| Incoming mapping | The form of mappings (D-81) | "Find (or create)" resolved **inside the gate** (point 3) |
| Merge of duplicate entities | A generic kind of action in the configuration layer | No check of its own: the rule for retracting a type proves it complete (point 4) |

1. **Facts of a property no longer in the model** — in a main kernel this does not arise, since no address disappears (CHANGE-6) and no module used by facts is uninstalled (CHANGE-17); the rule stays as a guard (D-169) — may still be **retracted and redacted**, since neither states a value; **not corrected**, since a new value must fit a property in force. The standard checks "the property applies to the type" only for facts that state a value (`form/04` §2.7). Otherwise wrong or personal data could be locked in forever.
2. **Retracting a type** (as correcting a type, D-56): accepted only if, after the action, **no fact of another entity refers to it and no other fact of it stays in force**; the kernel's door 10 finds the references. **An extension, stated openly:** the standard checks only entities the action touches, so its text would leave such references hanging; no conformance example rests on it, and retracting a whole wrong record in one action still passes (conformance 19, `wrong_record_retracted_entirely`). See CF-11.
3. **"Find (or create)" is resolved inside the gate, at the action's place in the order**, with the state before the action — not in the mapping before the gate. Two messages for one new customer arriving together would otherwise each find nothing and create two entities. Preventing duplicates is cheaper than merging them.
4. **Merging duplicate entities:** one action of the generic kind **"merge entities"**, using **only the standard's kinds of fact** — every reference to B corrected to A; B's facts retracted and, where A lacks them, stated on A with the same valid time; B's type retracted; B's identifier kept on A as **a former identifier**, so that links from outside still resolve. A reason and a person present. The gate does not build the action — a tool or an agent's proposal does — and checks it with point 2. *(D-159)* **Its fence:** every fact must be one of these steps; any other fact — a change of salary slipped in — rejects the action at stage 3. A new kind given as written enters only with such a check of its own. **No new rule of reading**, so every defined result stays (CF-15). Reading "as known before the merge" still shows two entities, which is true.
5. **Patterns for those who write merges and modules:** merge into the **older** entity, or move A's type earlier in the same action, or references at earlier times are rejected (VALUE-16). A constraint such as "open invoices within the credit limit" may reject a merge, rightly: the merged truth breaks it. The person raises the limit in the same action, or the constraint exempts the kind "merge entities" by reading the kind of action (D-89).

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory | A receipt recorded twice and retracted whole; a retraction that makes stock negative; a retraction of a retraction; a phone retracted by mistake and stated again (conformance 19, 22) | ✓ As the conformance results, with no special handling. *Found:* retracting only an item's type while a sale refers to it leaves the reference hanging by the standard's text → point 2 |
| 2 | Rental | Version 3 removes a property "deposit note" holding personal data; then the customer asks for erasure (conformance 15, reversed) | ✓ Redaction accepted, a correction rejected (point 1). *Found:* the mark "personal data" must be read from the version used by the target fact (CF-31) |
| 3 | Clinic | An allergy corrected by mistake from "penicillin" to "none", then restored | ✓ "Penicillin" accepted; "amoxicillin" rejected. *Found:* "the previous value" defined as the value read just before the undone correction was recorded |
| 4 | Payments | Two Stripe messages for one new customer in the same second | ✓ The first creates, the second finds (point 3). After a merge, Stripe's identifier is stated on A, so the next "find" gives A |
| 5 | Sales | Toko Maju recorded twice: A from sales, B from Stripe with 120 invoices and another phone | ✓ 120 references corrected, a phone chosen by the writer, B's identifier kept on A. *Found:* A younger than B's first invoice, and a credit limit rejecting the merge → point 5; the completeness check is point 2 → no check of its own |
| 6 | System | Budi prepares a new version of sales; before his cut, Eva installs a new version of inventory | ✓ Budi's cut rejected; a new required phone does not block old records (`form/04` §2.7). *Found:* prepare again automatically and tell Budi (C10) |

### Order and actions at the same time

*(D-97)* Root question: **how does an action take its place in the order, how may checking run in parallel without changing any result, and what happens to a request sent again?** The logic only. The numbers belong to storage and speed (D-49): the targets for the write gate and the kernel set (D-115) and met at Nusantara's volume, writing one after another thin ([C1 closing](c1-kernel/06-closing.md#closing), D-155).

**Kept:** storing is one at a time, and the kernel's order guard accepts an action only if it "follows order number *N*" (D-48); a request sent again with the same key gets the first result (D-28); an implementation may compute in any way if the result is exactly the same (CALC-19); actions are checked one at a time in the order recorded, also with the same recorded time (`form/06` §2.12).

1. **One rule of equality:** every outcome is **exactly** the one that checking all actions one at a time, in the order, would give. Parallel checking is a way to be fast, never a meaning.
2. **The place in the order and the recorded time are given when the action takes its place**, not when it arrives. An action checked again gets its frame again: recorded time, module set, life of its task, the limit per period (D-93, D-95).
3. **Optimistic checking with a read set.** The gate checks at state *N* and keeps what it read: entities and times, counts of limits, the approval used, the search of "find (or create)". The read set of constraints is returned by C3 with the check, and names **the collections gone through with their condition** ("every rental whose item is this tent"), so that a new member counts as touching it (D-107, [C3 doors](c3-evaluator.md#the-evaluators-doors), door 3). If other actions entered before it is stored, it asks the evaluator, door 11 "still valid?", whether they touched its read set; the evaluator reads those actions from the kernel directly ([C3](c3-evaluator.md#knowing-what-changed), D-109). If not, the outcome stands; if so, it checks again. **A cut of an installation in between always forces a new check.**
4. **The read set keeps a condition with its outcome where it can** — "count < 200: yes", "stock ≥ 0: yes" — not the exact number, so that counters of limits and balances touched by every action do not put everything in a row. A new check is needed only when that outcome could change; the standard allows skipping what is proved the same (`form/06` §2.12, decision 0047). The grain stays as decided here (D-155); it is reopened only if writing fails its targets ([§6](../6-implementation.md#targets-and-failure-criteria), failure criterion 2) (D-346).
5. **A rejection passes the same check before it is kept.** A rejection made on an old state may be wrong — stock just received. A rejection record names **the order number of the state it was checked against**.
6. **Hot items:** when actions on one item keep colliding, the gate **queues** the actions on that item and checks them one at a time. **No promise of "first come, first served"**; the standard asks for none. When the queue starts is set in implementation, in the load test ([C1 closing](c1-kernel/06-closing.md#closing), D-155).
7. **Request keys** (D-28):

| # | Rule | Why |
|---|---|---|
| a | **One key per action**, not per request | A request may carry several actions (D-93, case 6) |
| b | The same key after a rejection returns **the same rejection**, even if the state has changed; trying again needs a new key, and the answer says "the first result for this key" | Safe to send again means never recorded twice (D-92, case 1) |
| c | **The same key with other content is an error at the door**, not recorded. The content is compared by a **fingerprint of what the writer sent**, never of the parts the gate fills in | Otherwise a sender's bug loses the second action silently |
| d | **A key is unique per actor**; between organisations, the key is the identity of the decision fact (D-22) | Two senders may pick the same key |
| e | A key **still being checked** that comes again **waits for the first result** | No action is checked twice |
| f | An action "not tried" uses no key; it may be sent again with the same key (D-93) | It is no attempt |
| g | Keys are kept with the action **and with the rejection record**, and looked up in both | A crash after storing still gives the first result |

*D-231:* a rejection record is never removed whole, only its personal values (D-229), so its key stays.

**Tested on six cases**, chosen before the test:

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

1. **The content of a rejection record:** the standard's parts, plus the system's: the order number of the state it was checked against (D-97), the kind of action, the task, on behalf of, the request key and its fingerprint, and **the stage of each reason**, with where checking stopped if it stopped (D-93, D-99).
2. **Every reason has one of three sources, each with a stable identifier:**

| Source | Identifier | Example |
|---|---|---|
| A constraint in a module | Its address and module version (CALC-41) | `approved_if_large` in conformance 10 |
| A rule of the standard | **Its rule ID exactly as in the standard**, as conformance results name it | VALUE-16, FACT-14, CONCEPT-18 |
| A check of the system | **A code from the gate's closed list**, published and versioned with the system — *D-223:* **from the system's one catalogue of codes** ([§4](../4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes)) | the proof of approval; a workflow's fence; retracting a type (D-96) |

   Each also holds the entity and the valid time — for a rule of the standard, the subject of the fact and its valid time; for a constraint, the time at which it was read and failed (`form/06` §2.12 steps 1 – 2) (D-99) — **the part of the action at fault** — which entity, which part given, which property —, never a closed value ([C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279) — a message in human words, and **whether the constraint gave no or was not computable**, with the reason of the latter — the limit of steps reached, for one (D-160). The closed list of discipline 2 is thus visible to everyone. *Noted:* conformance results name a constraint by its short name; the record keeps the full address, so the test runner matches its last part.
3. **The answer to the writer** is one of six (D-346): **recorded** — the action's identifier, order number, recorded time, and warnings; **rejected** — every reason, and the warnings (D-159); **the first result for this key** (D-97); **not tried** (D-93); **an error at the door**, not recorded (D-92); **a system error**, not recorded — `system_error` (D-102), or `writing_closed` while the organisation's kernel is closed for writing (D-240, [§4](../4-cross-cutting.md#the-catalogue-of-codes)). *D-224:* every reason, and every answer that does not succeed, carries **whether it may be tried again** — `as_is`, `after_wait`, `after_change`, or `person_needed`, the heaviest for the whole ([§4](../4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again)). If C3 cannot finish a frozen rule — **a fault of the system**, never a limit on cost, since frozen rules are never cut — the action is not taken up, as with "not tried": no outcome, no record, and the answer is **a system error**; it may be sent again with the same key, and it is never reported as a rejection by the rule (D-102). **Warnings are never recorded:** retracting a correction (D-76); **an old gap in a required property** (`form/04` §2.7, D-99); and **an old violation** — a constraint already not met before the action, which the standard reports apart (`form/06` §2.12 step 4); old violations at installing are also listed in the behaviour-change report (C10).
4. **The answer is filtered.** The record is kept whole; the answer, and every later reading of the record, pass the read gate (C12): entities, times, and values the reader may not read are marked **"closed to you"** (D-30, path 2). **A constraint's address and message stay**, so the writer knows which rule refused. *(D-160)* **A message may hold values**, written as formulas on the entity that failed and computed by C3 at the same position and time as its constraint; each value passes the read gate as any meaning out, so a closed one shows "closed to you".
5. **A door "check only"** — "would this be accepted now?": the same stages, no place in the order, nothing recorded; the answer names the state *N* and promises nothing. **Only through doors a person uses directly**, as approvals (D-26); never an agent's door. Used by forms, before saving, and by **the approver**, to see whether a proposal would still pass now.
6. **The gate has three doors:** submit (one or several actions, D-93); the result by request key (D-97); check only — *D-169:* C10 may give it the next set, to find the waiting proposals a new version would affect. The cut and the birth action come through submit as kinds of their own (D-96). *D-355:* **the doors out (C11) submit the result of sending, and presentation (C13) the result of an issue** (D-354); the doors out with a request key derived from the decision's identity, so that a resubmission after a crash records one result. Rejection records are read **through the kernel's door under the read gate, not through the gate**.

**Limit stated openly:** a rejection always tells **one bit** — "this rule failed". A module that must hide even that makes the kind of action a proposal for agents.

**Tested on six cases**, chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Across domains | A rejection by a constraint (conformance 10), by rules of the standard (conformance 18, VALUE-16; conformance 22, FACT-2), by a check of the system (an approver named who never approved) | ✓ Each with its source and identifier; as the conformance results. In an example kernel no check of the system occurs, so conformance never meets a system code. *Found:* the short names of constraints in conformance (point 2) |
| 2 | Sales | A sales agent that may not see customers' debts records an order rejected by "credit limit exceeded"; variant: the entity is a warehouse it may not read | ✓ It sees the constraint and its message, not the debt; the warehouse "closed to you". *Found:* one bit always leaks → limit stated openly |
| 3 | Rental | A cashier's form calls "check only" at every change; variant: an agent calls it again and again | ✓ The form works; a pass at *N* may still be rejected at saving. *Found:* an agent could search a hidden value by halves — 10 million, 5, 7.5 … — with no trace, where real attempts leave rejection records → only through a person's doors (point 5) |
| 4 | Purchasing | A manager opens a proposal two days old, after a stricter version was installed | ✓ The approver's screen shows "would be rejected now"; fewer proposals that fail to record (D-94) |
| 5 | Sales | A new version requires a phone; 37 old customers have none; a cashier then corrects one name | ✓ The cut accepted, the 37 listed once in the report; the correction accepted (`form/04` §2.7) with a warning, not recorded |
| 6 | Personal data | A customer asks for erasure; the phone appears in 3 rejection records and in 1 proposal | ✓ Rejection records redacted (D-55). *Found:* a proposal must keep its proposed facts in a form that keeps the marks of their properties, or redaction cannot reach them (Approvals, C2) |

### Closing

*(D-99)* Closed by **a blind paper test**: a fresh agent traced 14 examples of the standard's conformance cases through this specification, reading only the system's specification and the standard's normative text — not the conformance files, the reference calculator, the guides, or the decisions; the examples given **without** their kind, title, explanation, or result. The expected results came from the conformance files, each confirmed by running the reference calculator. Chosen before the test, across domains; the standard has no example that names several reasons at once, so an example of an old violation took that place.

| # | Example (conformance) | Standard |
|---|---|---|
| 1 | `unbalanced_journal` (01) | Rejected by `balanced` |
| 2 | `violating_backdated_correction` (14) | Rejected by `stock_not_negative`, t4, 5 Oct |
| 3 | `old_violation_does_not_block` (14) | Accepted |
| 4 | `wrong_record_retracted_entirely` (19) | Accepted |
| 5 | `reference_to_item_not_yet_there` (19) | Rejected by VALUE-16, j5, 15 Oct |
| 6 | `last_tent_same_moment` (21) | Rejected by `no_overlap`, r2 |
| 7 | `correct_name_of_old_record` (21) | Accepted |
| 8 | `large_approved_by_manager` (10) | Accepted |
| 9 | `large_approved_by_self` (10) | Rejected by `approved_if_large` |
| 10 | `draft_straight_to_posted` (10) | Rejected by `ordered_status` |
| 11 | `return_through_other_cashier` (18) | Rejected by VALUE-16, x1 |
| 12 | `second_statement_of_the_phone` (22) | Rejected by FACT-14, c1, 1 Nov |
| 13 | `state_the_phone_again` (22) | Accepted |
| 14 | `b1_sales_forecast` (13) | Accepted |

Every outcome as the standard's. Example 3 is accepted with a warning; example 6 is rejected by `no_overlap` also at r1 — allowed, since every rejection comes from the rule named (PROOF-32); in example 9 the gate adds no rule of its own. The gaps it found are decided in the sections above, marked D-99.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | **Submit** — one or several actions, stop or continue ([checking one action](#checking-one-action), point 4): from the doors in (C6) for persons, agents, outside systems, and migration ([C6](c6-doors-in.md#writing-in)); from reactions (C5), their own actions (path 3); from the module lifecycle (C10), the cut of an installation and the accept and reject examples in their example kernel (D-108); from identity (C7), its acts (D-344, [C7](c7-identity.md#concept-and-boundaries)); *D-355:* from the doors out (C11), the result of sending, its request key derived from the decision's identity ([C11](c11-doors-out.md#delivering-once), point 3), and from presentation (C13), the result of an issue (D-354, [C13](c13-presentation/01-concept.md#its-doors), door 2); the birth action, a kind of its own (D-96). **The result by request key** (D-97) — its callers not stated. **Check only** (D-98) — only through doors a person uses directly, never an agent's; to C10 with the next set (D-169) |
| **Doors it uses** | **The kernel (C1)** ([C1 doors](c1-kernel/04-doors.md#doors)): door 1, add an action under the order guard "follows order number *N*" (D-48); doors 2, 5, and 10 — facts that hold, a whole entity, who refers to an entity; door 7, whether an attachment exists; door 8, rejections; finding an action by its request key, also among rejection records (D-28, D-97). **The graph (C2)**, doors 6 – 13 ([C2 doors](c2-model-store/03-doors.md#doors), D-90). **The evaluator (C3)** ([C3 doors](c3-evaluator.md#the-evaluators-doors)): door 3, check constraints plus this action, with its read set; door 4, the totals of limits (D-100); door 11, "still valid?" (D-109). **The read gate (C12)**, door 9: its verdict whether an entity is there for an agent (D-186; [C12](c12-read-gate.md#its-doors)). **The clock (C5)**, door 1: the instant, for the recorded time (D-188), and for comparing a move of a scenario's clock (D-354) ([C5](c5-reactions-and-clock.md#its-doors)). **Identity (C7):** who acts — received through the doors in (C6), from identity's door 1, not established ([C7](c7-identity.md#its-doors)) |
| **What it keeps** | Nothing stored of its own — storing is C1's. Through the kernel: actions, and rejection records with the system's parts, each with its request key and fingerprint ([order](#order-and-actions-at-the-same-time), rule g). While checking: the read set of each action, and the queue of a hot item |
| **Kinds of action or forms it owns** | No kind of action stated as its own; it handles specially those listed in [special actions](#special-actions). Forms: the system's parts of a rejection record and the six answers to the writer ([rejections](#rejections-answers-and-doors), points 1 and 3) |
| **Codes of refusal** | ([§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes)) **Shared:** `key_reused`, `not_tried`, `system_error`, `writing_closed`. **Its own checks**, stage 3: `unknown_action_kind`, `action_not_fitting_kind`, `file_not_uploaded`, `no_right_add_facts`, `not_in_may_do`, `proposal_only`, `own_setting`, `setting_not_named`, `outside_subject`, `not_there`, `task_life`, `actions_per_task`, `actions_per_period`, `value_per_action`, `total_per_task`, `only_for`, `approval_through_agent_door`; stage 4: `reference_broken`; stage 6: `approval_missing`; special actions: `type_still_used`, `not_previous_value`, `redaction_not_present`, `held_by_law`, `cut_overtaken`; *D-354:* `clock_backwards`, a move of a scenario's clock back, compared with C5's door 1. **Warnings:** `correction_retracted`, `old_gap`, `old_violation`. Beside these, a constraint's address and a rule ID of the standard (D-98) |
| **Stages** ([§6](../6-implementation.md#stages)) | **1** — the write gate's stages; approval at once, through the confirmation page for one act (D-341); **3** — approval later and in advance; one confirmation for a list (D-280); proposals; agents and workflows at the gate; special actions; "my list". Other stages: not stated |
| **Tests** | The cases of every section above, and the 14 conformance examples of the [closing](#closing). The fit of values: the mechanical conformance tests in implementation ([checking one action](#checking-one-action), limit stated openly) |

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of the write gate were decided outside this file. Not new decisions.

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

- **From mappings (D-81), a note not taken into the specification:** "find the entity" — an outside identifier → the entity that holds it — zero or two matches reject with a reason; resolved inside the gate (D-96).
