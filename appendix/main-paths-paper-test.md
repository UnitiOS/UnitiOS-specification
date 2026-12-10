# Paper test across the main paths

*Planned 25 Nov 2026 (D-157). In the order of work after the joint session on storage and speed (D-91, D-155). Cited by [§2 Main paths](../spec/2-architecture.md#main-paths). The result is written in this file when the test is run.*

## Goals

| # | Goal | Question |
|---|---|---|
| 1 | **Seams** | Do the components designed — the kernel, the graph, the write gate, the evaluator — work together along the paths, with no gap, no contradiction, and every step owned by one component? |
| 2 | **Promises** | What must each component not designed yet — doors in, identity, the read gate, reactions and clock, the module lifecycle, doors out — deliver for the paths to hold? A list per component, kept in its notes; nothing of it designed here |
| 3 | **Three forms enter** | The mark for settings, the kind of action, and the extensions of the rule language enter the specification from [the draft](../test/Q-15-module-format/format.md#the-systems-forms) (D-152) |
| 4 | **Holes** | The holes of the draft handed to this test are sorted, and those of the components designed are decided ([below](#holes-handed-to-this-test)) |

**What it does not prove:** the paths whole. Of the three judges at the boundary, only the write gate is designed; the read gate and the module lifecycle are traced as black boxes that apply only what is decided, as the stand-ins of the core did (D-133). Nothing of a component not designed is decided here: what a trace needs from one becomes a promise.

## Paths

| Path | In this test |
|---|---|
| 1. Write | Whole, through doors in and identity as black boxes |
| 2. Read | Whole, through the read gate as a black box applying the read rules decided |
| 3. Reaction | Whole, through reactions and clock as a black box applying what is decided of reactions |
| 6. Effect out | Up to the hand-over to doors out, and the answer coming back as facts in; doors out itself a black box |
| 5. Installing a version | Not in this test: the module lifecycle |

## Method

1. **Inputs, prepared by Claude:** the cases and their expected results.
2. **A blind trace by a fresh agent**, as at the closings of the write gate (D-99) and the evaluator (D-108). It reads only the system's specification, the standard's normative text, [the draft format](../test/Q-15-module-format/format.md) as the reference for the system's forms (D-152), and the sample modules with the results of their examples removed. Not: the results in the conformance files, the reference calculator, the guides, the decisions, or the reports of the checks. Cases are given without title, explanation, or result.
3. **The agent reports, per case:** the steps, component by component, by [the main paths](../spec/2-architecture.md#main-paths); the outcome; the facts recorded; and every point where the specification is silent, contradicts itself, or relies on a component not designed.
4. **Compared** with the expected results. Differences and gaps discussed with Fareza; fixes and holes brought as cards, each with a proposed answer, agreed together.
5. **Closing:** the three forms into the specification; the promises into the notes of the components not designed; a consistency check ([`CLAUDE.md`](../CLAUDE.md) §8, rule 11); a comparison with this plan.

**Where the expected results come from:**

| Cases | Source |
|---|---|
| The standard's conformance cases | Their files, each confirmed by running the reference calculator |
| The system's forms | The examples of the sample modules, proved in the check of the module format (D-131), by the small compiler (D-138), and in the core (D-140) |
| The steps of a path | [§2 Main paths](../spec/2-architecture.md#main-paths) as written |
| The insurer's story | Written by Claude from the specification before the run, and marked so: no proved example exists |

## Cases

Chosen before the test; none added during it. Samples are in [`spec/conformance/module-text/`](../spec/conformance/module-text/system/demo.sales@v1.json).

| # | Path | Case (source) | Domain | What it tests |
|---|---|---|---|---|
| 1 | Write | `order_with_two_lines` (`demo.sales`) | Sales | A call with repeating lines → the facts recorded; the kind of action |
| 2 | Write | `approve_a_cancelled_order` (`demo.sales`) | Sales | A status flow: a kind of action and a constraint; the rejection and its reasons, filtered |
| 3 | Write | `limit_lowered` (`demo.config`) | Inventory | Changing a setting with a reason; the mark for settings |
| 4 | Write | `approved_two_hours_later`, `an_agent_approves_for_sari` (`demo.registry`) | Registry of parties | Approval later; approval never through an agent |
| 5 | Write | `approved_through_the_general_door`, `approved_through_its_kind` (`demo.approval`) | Approvals | The general door against a kind of action |
| 6 | Write | `violating_backdated_correction` (conformance 14) | Inventory | A backdated correction; the time a rejection names |
| 7 | Write, read | `limit_of_steps_reached` (`demo.loan`) | Loans | An extension at its limit of steps: the answer on the read path, and the gate when a constraint meets it |
| 8 | Read | `june_change_learned_late` (conformance 19) | Finance | Reading at two times; a projection or computing directly |
| 9 | Read | `sales_staff_get_the_price_and_not_the_cost` (`nusantara.pricing`) | Trade | Read rules; a trace with a closed part |
| 10 | Read | `rights_are_judged_when_reading` (`demo.hr`) | Personnel | Rights judged when reading; the time of the question |
| 11 | Reaction | `price_raised_at_most_once_a_day` (`demo.pricing`) | Retail | Knowledge grows → the reaction's own action through the gate, the system as actor |
| 12 | Reaction, effect out | `reminder_on_the_first_day` (`demo.dunning`); `a_reminder_in_indonesian` (`demo.reminder`) | Billing | Time passes → a decision to send → the content at the position of the decision → hand-over |
| 13 | Reaction, effect out | `result_corrected_to_critical` (`demo.ward`); `a_message_with_a_closed_part_is_not_sent` (`demo.clinic`) | Clinic | Late knowledge; the recipient as reader; nothing released |
| 14 | Reaction, agent | `two_points_of_one_supplier` (`demo.reorder`); `small_is_direct_and_large_is_proposed` (`demo.purchasing`); `a_stock_point_outside_its_task` (`demo.tuning`) | Inventory | Gathering; waking an agent; direct and proposed actions; an approved proposal recorded automatically |
| 15 | Effect out, answer | `an_invoice_sent_to_stripe`, `stripe_answers_with_its_number`, `a_payment_from_stripe` (`demo.stripe`) | Payments | The answer back as facts in, through an incoming mapping |
| S1 | All four | **Nusantara:** an order → stock below its point → the purchasing agent proposes → a manager approves → the purchase order goes out → the supplier answers (`demo.trade`) | Trade | The paths chained |
| S2 | All four | **The insurer:** a claim → a large claim wakes an agent → approval → the payment goes out; a correction of the policy learned late | Life and health insurance | The paths chained at the insurer; expected results written from the specification |

## Holes handed to this test

The holes of [the draft](../test/Q-15-module-format/format.md) that the specification hands to this test — from the graph, the evaluator, and the write gate (D-152). 22 after duplicates are joined. The other holes of the system's forms stay with the components that own them.

**Decided here (18)** — brought as cards, each with a proposed answer:

| # | Hole | Owner |
|---|---|---|
| 1 | Which part turns a call into facts and makes a new entity's identifier ([system's forms 1](../test/Q-15-module-format/format.md#holes-of-the-systems-forms)) — the write gate's side of the seam with doors in | The write gate |
| 2 | Facts stated only when an entity is created (system's forms 3) | Kinds of action |
| 3 | The fence of a kind whose facts are given as written (system's forms 4) | The write gate; base modules |
| 4 | Which generic kinds the base modules hold (system's forms 5) | Base modules |
| 5 | What no kind of action writes (system's forms 6) | Kinds of action |
| 6 | The same value twice in a property with many values (system's forms 7) | Kinds of action |
| 7 | A label unique along "facts as in" (system's forms 9) | The compiler |
| 8 | The most a limit of steps, and the finest a precision, may be ([extensions 1](../test/Q-15-module-format/format.md#holes-of-the-extensions)) | The evaluator; base modules |
| 9 | `text` of an instant, a choice, yes or no (extensions 3; [mappings 25](../test/Q-15-module-format/format.md#holes-of-the-mappings)) | Rules |
| 10 | A text worked out is not normalised again (extensions 4) | Rules |
| 11 | Upper and lower case; the language of a joined text (extensions 5) | Rules |
| 12 | An odd root of a negative number; the other functions (extensions 6) | Rules |
| 13 | A rejection does not say "no" or "not computable" (extensions 8) | The write gate; the evaluator |
| 14 | A kind of action of another module named in a formula (extensions 9) | The compiler |
| 15 | A message of a constraint that holds values (extensions 10; mappings 24) | The evaluator; the write gate |
| 16 | Two names taken from the notation's own words (extensions 11) | The format |
| 17 | A computed property that gives a personal value ([read rule 16](../test/Q-15-module-format/format.md#holes-of-the-read-rule)) | The compiler |
| 18 | What an agent may do is not tied to the subject of its task ([agent workflow 16](../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)) — the write gate's side only; the form of the workflow with the graph's part D | The write gate |

**Pointed to their owner (3):** the valid time when a caller names none (system's forms 2) and hints for the doors (system's forms 8) — doors in; a step that does not round (extensions 2) — the Studio, with the module lifecycle and the graph's part E.

**Proposed to the standard (1):** whether `each_merged` keeps the order of its parts (extensions 7) — a candidate finding.

## Budget

About **2 working days**, the brake at **3**: the inputs about half a day; the blind trace; the comparison and the cards about one day; the closing about half a day.

## Result

*Run 25 Nov 2026 (D-158). Cards decided the same day (D-159, D-160); the forms entered and the rest pointed to its owners (D-161).*

**The run.** The inputs were prepared as planned: the 17 sample modules and the two conformance modules copied with the results, titles, and explanations of their examples removed and their names hidden; the specification and the draft copied with the tables and the three examples that held the expected results removed. One case was sharpened before the run: in case 6 the person gives a reason, or the trace would stop at the rule that a correction names one (FACT-21) and never reach the constraint the case is about. A fresh agent traced all 17 cases and reported 46 findings: 9 contradictions, 14 ambiguous, 16 silent, and 7 groups of promises.

| # | Traced by the specification as written | Expected | Same? |
|---|---|---|---|
| 1 | Accepted; the 11 facts | The same | ✓ |
| 2 | Rejected by `only_a_draft_is_approved`, o2, 12 Oct | The same | ✓ |
| 3 | Accepted; a statement in an example kernel, a replacement of the default in a main kernel | The same | ✓ |
| 4 | Accepted; draft, then approved; approved by Sari | The same | ✓ |
| 5 | Accepted through its kind; rejected through the general door | The same | ✓ |
| 6 | Rejected by `stock_not_negative`, t4, 5 Oct | The same | ✓ |
| 7 | Not computable, limit of steps reached; a constraint reading it rejects | The same | ✓ |
| 8 | 120 IDR; 100 IDR | The same | ✓ |
| 9 | The eight questions; the trace with cost and markup closed | The same | ✓ |
| 10 | The salary closed; the name visible | The same | ✓ |
| 11 | Fires at 10,300 IDR; three times nothing; fires at 10,600 IDR; the system as actor, the installer as approver | The same | ✓ |
| 12 | Fires on 1 Nov; the content as expected, but **not sent** | Sent | ✗ — no read rule in the sample |
| 13 | Fires on the correction; not sent, the patient closed | The same | ✓ |
| 14 | **The issues of stock rejected** (VALUE-18), nothing fires; as expected once accepted; the eleven attempts and the approvals as expected; the change outside the task recorded | Fires twice | ✗ — a negative quantity of no direction in the sample |
| 15 | The content as expected, but **not sent**; the answer and the message in exactly as expected | Sent | ✗ — no read rule in the sample |
| S1 | The chain as expected; the modules do not fit; the purchase order not sent; the confirmation not traceable | As expected | ✓ |
| S2 | As expected; reaction C fires late and marked; the notice not sent, the story giving no read rule for the manager | As expected | ✓ |

**Every outcome the inputs allowed was the expected one.** The three differences come from the samples, not the specification: the gate rightly rejects a negative value of no direction, and closed unless opened (D-25) rightly sends nothing that no read rule opens.

**The findings, sorted** (D-158):

| Sort | What was done |
|---|---|
| **Faults of the samples** — no read rules where messages go out; names of mappings and workflows not in the module; a negative quantity of no direction; settings with no rule on who may change them; generic kinds outside the configuration layer; an agent typed as a person; the modules of story S1 not fitting | Fixed now only where the three forms entering the specification are touched: an agent's call names its task; a reason on a correction in an example. The rest noted with the components that own them (D-161) |
| **Not a fault of the samples** — no personal mark on properties | The standard's own conformance modules leave it out, the mark being provisional (appendix A); when the system requires it is for the module lifecycle (D-161) |
| **The standard** | The reference calculator checks VALUE-18 only for computed results (CF-41) |
| **Gaps of the components designed** | Decided as cards: 10 of 11 for the write path (D-159), 11 for the rule language (D-160); card A10 decided against (D-162) |
| **Promises of the components not designed** | In the notes of each, in §2 (D-161) |

**The cards.** Write path (D-159): A1 the gate turns a call into facts and makes new identifiers; A2 `when_new`; A3 the fence of a merge; A4 "correct a value" and "retract a value"; A5 what no kind writes, left to the general door; A6 `add` of a value in force refused (CF-42); A7 an agent's action with no task refused, also in an example kernel; A8 warnings with a rejection; A9 in an example kernel the source filled in by the system, a reason on any action; A11 "only the subject of the task". Rule language (D-160): B1 labels unique along `as_in`; B2 bounds of steps and precision in the mandatory quality rules; B3 `text` of an instant, a choice, yes or no; B4 text results in NFC; B5 no upper and lower case in v1; B6 an odd root of a negative number; B7 a rejection says no or not computable; B8 a kind of another module by the rules of address; B9 a message holds values, filtered; B10 `count` and `with` kept; B11 a computed property states the personal mark (CF-43).

**Card A10 held.** Proposed: installing in an example kernel records the defaults of settings, as in a main kernel. Found while recording: the bare birth of an example kernel has no organisation (C4, closing, fix 11), so a default of the organisation has no entity to be recorded on. Brought back to Fareza, 26 Nov 2026: **kept as it is** (D-162) — an example kernel records no defaults, and an example states the settings it needs; its results are the same in meaning, a statement there where a main kernel records a replacement of the default.

**Run again.** The proofs of the module format, after the fixes: all eight tools pass, no difference. The small compiler's reader (Rust) changed in the same two places — a reason on any action of an example, a task in a call — not built or run again on 25 Nov 2026, Docker not running. **Run again on 26 Nov 2026:** the small compiler built and run — no difference from the reference or the standard's reader, all 12 planted faults caught; the core built and run — every example as the reference's, 0 differences, all 42 planted faults caught.

## Second run — the whole system (step 5a)

*Planned 9 Dec 2026, agreed by Fareza (D-294).* Step 5a of the order of work: **one paper test across the main paths, the shell and documents included**, once every component is designed. The first run traced six components as black boxes; this one has none. Every component was closed by its own blind test, so this run tests **the seams, end to end**, not the components again.

**Method:** as at the closing of presentation ([its test](presentation-blind-test.md)) — a fresh agent in a folder outside this repository, with a copy of `spec/` (the tables of cases removed) and the standard's normative text; no log, no expected results. The expected results were written from the specification before the run, approved by Fareza, and kept hidden.

**Eight chained stories**, each crossing at least three paths; together all seven paths:

| # | Story | Domain | The chain |
|---|---|---|---|
| 1 | A clinic is born, installs a community module set, registers a patient, a nurse opens the list of patients | Clinic | Birth → installing → page → write → read |
| 2 | A lab result corrected to critical: the doctor told, then opens the patient | Clinic | Message in → reaction → effect out → page |
| 3 | Nusantara: an order, stock below its point, an agent proposes, a manager approves five on a phone, the purchase order out, the supplier's answer in | Trade | Write → reaction → agent → a list approved → effect out → answer in |
| 4 | Monthly invoices issued by a reaction; a payment from Stripe | Insurance | Reaction → issue → effect out → message in |
| 5 | A claim refused by a letter citing the policy wording; a year later, the customer asks to be erased | Insurance | Page → issue → erasure |
| 6 | A regulator changes a limit; the association freezes a new copy; an insurer installs new versions with their views | Insurance | Installing at two homes |
| 7 | Sari, through an agent in a chat with MCP Apps: a list of salaries, a bonus proposed, then approved | Personnel | Page through MCP → proposal → confirmation |
| 8 | Month-end: read "as of the end of last month", a report issued with commentary, a backdated correction, an auditor | Finance | Read at two times → issue → correction → signal → the door of corrections |

**Budget:** about one working day, the brake at one and a half.

### Result of the second run

*Run 9 Dec 2026. Decided the same day (D-295 – D-298).*

**The run.** A fresh agent traced the eight stories from the copy alone and reported **27 seams and holes**. It read the main files whole and the large component files by the sections the stories touch.

| # | Expected | Traced |
|---|---|---|
| 1 | Birth package installed; the set checked with its views; a form refusing a future date naming the field; the nurse's list with the title, other personal values not columns | ✓ — *found:* no way to found an organisation in v1 (D-295); the birth package's list stale |
| 2 | The correction in through a mapping; the reaction fires; content at the decision, the doctor as reader; record of releases | ✓ — by e-mail, internal communication being outside v1 (D-278); *found:* work lists stated two ways |
| 3 | The agent only proposes; one confirmation for five, recorded apart; the order out after approval; the answer traceable | ✓ — *made clear:* what makes the order leave |
| 4 | Issued by a reaction, the recipient the reader, the file fingerprinted; the payment in through a mapping | ✓ — *found:* a refused issue stated two ways |
| 5 | The clause opened to holders or refused; at erasure the letter's content destroyed, its fingerprint kept; tax invoices held | ✓ — *found:* the prose not within erasure's reach |
| 6 | The copy frozen; rules on changed clauses confirmed; views checked; the report names what changed | ✓ — *found:* a clause's name against CHANGE-7 (D-296) |
| 7 | Read as the agent's session; approval only through identity's page | ✓ — *found:* no approver of record for a chat agent's proposal (D-297) |
| 8 | *T* resolved by the door; the report frozen; the signal "the numbers have changed"; the auditor sees what they may read | ✓ — *made clear:* the signal's *T*; the door's period |

**Every story ended as expected.** The seams found: **no way to found an organisation in v1**; two texts that did not meet (a refused issue; work lists); the prose of a document out of erasure's reach; a clause's name against the standard; no approver of record for a chat agent's proposal.

**The notes sorted:**

| # | Note | Sort | Done |
|---|---|---|---|
| 1 | No way to found an organisation in v1 | Hole | **D-295**; Q-38 |
| 2 | The birth package's list stale | Stale | D-298, C2 base modules |
| 3 | Roles of a community module; the founder's default rights | Unclear | D-298: a role a condition over the reader; the administrator's defaults |
| 4 | The nurse may see no names | Already stated | The title through the read gate (D-289) |
| 5 | Late knowledge handled by the module's choice; a reason required | Already stated | C5; the incoming mapping |
| 6 | No notices inside; work lists stated two ways | Contradiction | D-298: work lists apart (D-239); e-mail only, a limit of v1 (D-278) |
| 7 | Which doctor: at *since* or now | Content | The module's author |
| 8 | One task or two; one action or two | Content; small | The module's key of gathering; left as written |
| 9 | What makes the purchase order leave | Unclear | D-298, §2 path 6 |
| 10 | A confirmation naming only the supplier's number | Already stated | Matched by our number or a reply on the call |
| 11 | Visibility checked again at approval | Already stated | Every stage again, except the task's life and limits (D-95) |
| 12 | One consequence for two jobs; the document's link to the invoice | Unclear | D-298: a document issued belongs to its view's subject |
| 13 | A refused issue: a rejection record, or a result | **Contradiction** | D-298: the result "not issued" |
| 14 | Invoices never delivered; the one who downloads | Limit stated | D-298: the one who downloads must be allowed to read it |
| 15 | Stripe in v1 | Scope | A showcase module (D-27) |
| 16 | "The rule that refused" | Already stated | Cited through a computed value, or in the refusal itself |
| 17 | Preview and issue by different readers; opening a clause | Unclear | D-298: a read rule over the meta view |
| 18 | Erasure and the prose | **Hole** | D-298: the prose as facts of the document, personal |
| 19 | What the hold covers | Content | As expected: only what a duty of law holds |
| 20 | A clause's name against CHANGE-7 | **Difference** | **D-296** |
| 21 | Sharing a copy with member organisations only | Limit stated | D-298: a community module, open to all |
| 22 | Where the changed limit lives | Content | The module's author |
| 23 | Views bound differently; an address moved | Already stated | D-268; the old address stays |
| 24 | Salaries without a workflow | As expected | D-180, D-281 |
| 25 | The approver of record of a chat agent's proposal | **Hole** | **D-297** |
| 26 | The signal's *T*; the report personal; no prompt to issue again | Unclear | D-298: the document's *T*; the rest as decided |
| 27 | The period of the door "corrections" | Unclear | D-298: by recorded time |

**Decided by Fareza:** founding an organisation by v1's own door, run by the operator (D-295); a clause's name names the provision, its review forced — a difference from CHANGE-7 stated openly (D-296); a chat agent's proposal covered by the person's one-time permission (D-297). **The rest by Claude** (D-298). **Step 5a is done.**

#### The cases, as given

1. **Clinic.** A founder signs up and creates a new organisation for a clinic. She installs a community module set for clinics, which holds logic modules and a view module. A receptionist then registers a new patient in the web shell and books a first visit. A nurse opens the list of patients.
2. **Clinic.** The laboratory's own system, outside, sends a corrected result for a test done three days ago: the value is now critical. The clinic's module has a reaction that tells the patient's doctor of a critical result. The doctor then opens the patient's page.
3. **Trade.** A customer's order is recorded. It takes the stock of two items below their reorder points. A purchasing agent is woken, and proposes two purchases. Then three more proposals come that day. A manager approves all five at once from a phone. The purchase orders go out to the suppliers; one supplier answers with a confirmation that names its own order number.
4. **Insurance.** On the first day of the month, a reaction issues the monthly premium invoices to policy holders. A week later Stripe sends a payment for one of them.
5. **Insurance.** A claims handler refuses a claim. She previews and issues a letter to the policy holder; the rule that refused points to a clause of the insurer's own policy wording. A year later the former customer asks to be erased; tax invoices must by law be kept ten years.
6. **Insurance.** The regulator, which does not use the system, publishes a new version of a circular that changes a limit. An association that keeps a copy of the circular for its members freezes a new version of its copy. An insurer whose logic module points to the circular's clauses brings its module up to date and installs the new versions, together with a view module showing the limit.
7. **Personnel.** Sari works with an agent in a chat host that supports MCP Apps. She asks it to show the salaries of her team, then to propose a bonus for one employee. She approves it.
8. **Finance.** On the 3rd of the month a controller reads the figures "as of the end of last month", then issues the monthly report with her commentary. Two weeks later a sale of last month is corrected with a backdated correction. An auditor, who is not an administrator, then uses the door for corrections.

#### The trace, as returned

**How references are written.** File names are shortened. All are under `system/spec/` unless they start with `standard/`:

- §1 = `1-scope.md`, §2 = `2-architecture.md`, §4 = `4-cross-cutting.md`
- C1 = `3-components/c1-kernel/…`, C2 = `3-components/c2-model-store/…` (`11-base-modules.md`, `08-mappings.md`, `09-read-rules.md`, `10-agent-workflows.md`, `12-module-text-format.md` = "fmt")
- C4 = `c4-write-gate.md`, C5 = `c5-reactions-and-clock.md`, C6 = `c6-doors-in.md`, C7 = `c7-identity.md`, C10 = `c10-module-lifecycle.md`, C11 = `c11-doors-out.md`, C12 = `c12-read-gate.md`, C14 = `c14-web-shell.md`
- C13 = `3-components/c13-presentation/…`, by part file (`02`, `03`, `04`, `05`, `06`, `07`, `08`, `09`, `10`)

"Pn" means main path *n* of §2 "Main paths". Rule IDs are the standard's (`standard/rules.md`). The seams are numbered **S1…** and gathered in the list at the end.

---

#### Case 1 — Clinic: founding, installing a module set, registering, booking, listing

**Result, step by step**

1. **The founder signs up.** A main kernel is born "when its organisation account is made"; the founder is "the person named when the account was made" (C1 `02` Life cycle, D-41). An organisation is "one organisation account registered on the MVP and Community OS" (C1 `02`, D-38). The founder gets her first invitation "from Community OS when the organisation account is made" (C7 "The life of an identity" pt 1, D-176). She registers a passkey on identity's page; she has no password and no SSO (C7 "Who comes" pts 2–3, D-174). The organisation gets its own address, by default a subdomain (C7 "Who comes" pt 5). → **S1**.
2. **The birth action** goes through the write gate as a special action: once only, into an empty kernel, with its two exceptions (C4 "Special actions", D-96; C1 `02`, D-41). C10 plans it as it plans every installation (C10 Concept, D-163; §2 crossing "the model in").
   - It installs one frozen version of the birth package as the first application (C2 `11` D-88 pt 2).
   - It records the organisation, its time zone, the founder as *Person* and administrator (her login mapped by C7), the system entity, and the defaults of the settings.
   - From the first action the normal permission rules apply.
   - → **S2** (the list of the package's content).
3. **She brings in the clinic package.** The package (logic modules plus a view module) comes from a file or an address. It goes through the door "bring in a package", which needs "who may install". C10 judges it with four checks, the fourth being the home's signature (Community OS signs community modules). Only then does it enter the local store (C10 "Modules in and out" pt 1, D-168/D-169; §4 "Authenticity" D-218). A property with no personal mark in a package frozen elsewhere is treated as personal (C10 Freezing pt 3, D-165). Downloading is not installing (§2, D-39).
4. **She installs it** — P5 (§2 "Module lifecycle", D-23; C10 "Installing", D-167).
   - **The draft.** The application's next draft is made by the closed step "add a module", once per module. C10 computes the chain plan.
   - **The preparation.** It is built beside the old set.
   - **What she sees before deciding:** the behaviour-change report; every outgoing effect, with incoming mappings apart; what fires at once; what each workflow may see, its personal properties apart; settings with no value, which she may fill; the responsible person of reactions and workflows, by default herself (C10 "Installing" pt 2).
   - **The view module's checks.** Its installation checks and its `shows` examples run at stage 3 against the new set; a break is refused naming the part (C10 Freezing stage 3; C13 `05` D-268, D-269 pt 2).
   - **One confirmation.** Freezing the application and installing it are one confirmation of will, made on identity's confirmation page with a passkey (C10 "Installing" pt 1; C7 "A person's own door", D-173).
   - **The cut.** One fact enters through C4, with her as actor. Through it she gives the advance approval for the reactions, the direct workflow actions, and the incoming mappings of those versions (C10 pt 3; §2 D-167).
   - **After the cut.** Clean-up follows; reactions take a baseline (C5 "Deciding what fires" pt 2). The MCP tool list changes and listeners are told (C6 "MCP tools" pt 6).
5. **She brings in the staff.** Navigation per role is content of the application (C13 `05` D-269 pt 1); what the application does not choose follows the generated base (C13 `04` D-266 pt 6). For the receptionist and the nurse, an administrator records each as an entity through the write gate and makes an invitation. Inviting is a confirmation of will on the confirmation page. Each person registers a passkey (C7 "Life of an identity" pt 1; C7 Closing gap 1, D-178). Their roles are facts (§2 D-17). Who may do what is content in Permissions and in the clinic modules (C7 Concept; §2 "Approval" D-21). → **S3**.
6. **The receptionist registers a patient** in the web shell.
   - **The form is shown** by P7: the shell asks through C6; C7 recognises her; C13 chooses the view (the clinic view module's form, or the generated form for the kind of action); content is asked as her through C12/C3 (§2 P7; C13 `01`; C13 `04` pt 4).
   - **While she types**, "check only" runs. The shell is registered as a person's own application from birth (C13 `08` D-279 pts 2–3).
   - **Submitting is P1 (write).**
     - C6 carries the call with a request key, which the shell must make (C6 "Writing in" pt 3).
     - C7: the actor is the receptionist, taken from the login (I-S3).
     - C4 checks stages 0–7. The call is turned into facts at the frame; the patient's identifier is given or made; constraints are checked by C3; the action takes its place and recorded time (C4 "Checking one action", D-93, D-159).
     - C1 stores the facts. C3 follows the stream.
     - C6 answers "recorded", naming the new identifier. A refusal names the part at fault, never a closed value (C13 `08` pt 1).
   - **Personal values.** The name and other personal values are facts whose values are kept apart from the frame (C1 `02` "Personal data", seam 1).
7. **She books the first visit.** This is another P1 action, whose visit references the patient (VALUE-16 at stage 4). Both may be sent in one request through "submit several", each action with its own key (C6 "Writing in" pt 3). Search for "which patient" matches only values she may read (C6 "Reading out" pt 5).
8. **The nurse opens the list of patients** — P7.
   - **The view.** C13 chooses it from the application's navigation for her role, else the view module, else the generated base.
   - **What she can see.** Every content is asked as the nurse (C13 `01` pt 2). The list ranges only over patients "there" for her, judged by the concept's read rule. The answer states its scope, "as far as you may see" (C12 "What is released" pt 1; C2 `09` pt 6). Each personal property must be named by a read rule to open (C2 `09` pt 2).
   - **Columns.** In a *generated* list, no personal property is a column, except the concept's title (the patient's name) (C13 `04` D-267, D-289).
   - **Signals.** Closed cells show "closed to you"; the locked signals are always present (C13 `06` pt 6).
   - **The record of releases.** Every personal value released, the title included, is written there before the answer leaves (C12 Concept; C12 Speed pt 2; C13 `04` D-289).
   - **Rendering.** The shell renders the page description (C14).

**Seams:** S1, S2, S3, S4.

---

#### Case 2 — Clinic: a corrected lab result, a reaction, the doctor's page

**Result, step by step**

1. **The lab's message arrives.** The lab's system posts to its own incoming address (C7 Closing gap 5). C7 checks the signature with a secret from the vault (kept per kind of kernel), or checks a key issued by an administrator. The sender is the lab's outside-system entity (C7 "Agents and outside systems" pt 4; C7 "Who comes" pt 7).
2. **C6 carries it** (C6 "Messages from outside", D-197; fmt "The incoming mapping"):
   - The `match` chooses exactly one incoming mapping.
   - The message number gives the request key (sender + number).
   - Fields become parts through the fixed changes. Text is put in NFC.
   - The test entity is found by the lab's identifier, "as known when the message arrives" (fmt incoming rule 5).
   - With `keep_raw`, the raw message is attached as evidence.
3. **C4 records the correction** — P1, through the mapping (fmt "From a call to facts").
   - The kind of action has the mode `correct`, which gives a **correction** of the value in force.
   - It takes the valid time of the fact it targets, three days ago (rule 5), and must name a reason (FACT-21; rule 6), taken from the mapping's `reason` (fmt incoming rule 11).
   - Actor: the lab's entity. Approver: the installer's advance approval, covering only the mapping's kind of action (C4 "Who acts" table; C2 `08`).
   - The answer is 200 "received". Had the action been rejected, it would be the same answer to the lab, and the module's responsible person would be told on "my list" (C6 D-197 pt 5).
4. **C3 notices the change.** It follows the stream and updates the condition's timeline from *T* = three days ago (§2 P1 step 9; C3 "kept values" pt 2). The change begins before the start of the day the action was recorded, so it is **knowledge arrived late** (C5 Closing gap 1, D-193).
5. **C5 decides what fires** (C5 "Deciding what fires", D-189). The condition becomes yes from not-yes. What follows depends on the reaction's `late` choice:
   - **"Current only"** (the default): it fires if the value is yes at the recorded time. Then *since* = *learned* = now.
   - **`fire_marked`**: it fires marked late, with *since* = three days ago.
   - **`skip`**: it does not fire.

   → **S5**.
6. **The reaction's own action** — P3 step 3 (C5 "A reaction's own action", D-190).
   - Actor: the system. Basis: the reaction. Approver: the installer.
   - Valid time = *since*. The reason is filled in by the system. The request key is the reaction + entity + *since*.
   - The consequence names one of: a kind of action, a mapping, or a workflow (fmt "The reaction").
7. **"Tells the doctor."** In v1 this can only be an **effect out by e-mail**: a notice inside an application is a computed value, not an effect (§2 D-22). Communication between people inside is outside v1 (§1 Out of scope, D-278). The steps are P6:
   - C4 records the decision to send.
   - C11 asks C12. C12 asks C3 for the content and the recipient, computed at the position of the decision. The recipient is "the patient's doctor", read at *since* unless the author reads it at `learned` (C5 Closing gap 9).
   - C12 judges with the doctor as reader. **A part closed to the doctor means nothing is sent**, even though the doctor is the organisation's own person (C5 Closing gap 8; C12 Closing gap 5).
   - C11 sends one e-mail through the organisation's SMTP: subject and plain text, the Message-ID derived from the decision (C11 "Channels" pt 3).
   - C4 records the result, with the fingerprint of what left (C11 "Delivering once" pts 3, 7). If the doctor has no address, the result is "not sent, no address" and the responsible person is told (C11 Closing pt 4).
   - The personal values sent are written in the record of releases (C12 "Messages out" pt 4).

   → **S6**.
8. **The doctor opens the patient's page** — P7.
   - The detail (view module's, or generated) is asked as the doctor.
   - The detail pattern locks "the history of facts in two times", so the original value and its correction both show with their recorded times. "Explain" is on every number (C13 `02` Page patterns, Detail).
   - A kept result is marked "computed as of position *X*; *n* new facts since" (C3 "kept values"; §2 locked signals).
   - An open page is refreshed through the door pushing "this page changed" (C13 `08` pt 4).
   - Personal values shown are written in the record of releases.

**Seams:** S5, S6, S7.

---

#### Case 3 — Trade: low stock, a purchasing agent, five approvals, POs out, a supplier's answer

**Result, step by step**

1. **The customer's order is recorded** — P1, through the shell, an agent, or a web shop's incoming mapping. Stock is a computed value, "right at once" (§2 P3 note).
2. **The reorder reaction fires.** C3 updates the projected-stock timelines. The reorder condition (e.g. `projected < reorder_point`) becomes yes for two stock points. The reaction wakes a workflow and **gathers**: a window of e.g. 15 minutes, keyed by preferred supplier (fmt "The reaction" example; C5 "Gathering", D-191).
   - At the close, one group makes one firing, with the group's members and their `since`/`learned`/`late`.
   - C5 starts at most as many tasks per period as the workflow's limit allows (C5 Closing gap 3).
   - Assumption: both items share the gather key, so one task. → **S8**.
3. **The reaction's own action** (P3) starts the task — a kind of action of System (C2 `11`). Identity issues the task's token, or, for a platform like Claude Managed Agents, the workflow uses **a key per workflow** (C7 D-175 pt 3; C11 "Waking agents" pt 2, D-212).
4. **The wake call** — P6. The wake mapping is about the Task. Its fields hold only the task's identity, the token, and fixed values or settings; anything else is refused at freezing (fmt outgoing rule 6). It is "not meaning, not judged" by C12 (C12 "Messages out", D-184). C11 calls the platform, with no ceiling for waking. The result is recorded.
5. **The agent comes in by MCP.**
   - C6 carries; C7 recognises the agent entity and the task.
   - Its tool list holds its workflow's `may_do` kinds, each marked direct or proposal, plus "my task" (C6 "MCP tools" pts 1, 4).
   - It reads by its **workflow alone** (C12 "Who reads" pt 2). "My task" gives the group key and the members (C6 "Agents at work" pt 5).
6. **The agent proposes two purchases** — P1, two "propose" actions.
   - **C4 stage 3:** the task is alive; the kind is in `may_do`; limits are checked, and a proposal counts as one action, its value not counted; "only the subject of the task" applies; every entity touched must be there for the agent (C4 "Agents and workflows" pts 1–4, 9; fmt workflow rules 5, 10).
   - **How the proposals are kept:** as facts of their properties (C2 `11` D-171). The installer's advance approval is their approver of record (C7 Closing gap 3).
   - **Where they wait:** on the approver's "my list" (§4 "What the organisation sees", D-239; C4 D-94 pt 7).
7. **Three more proposals arrive that day**, through the same mechanism. All five wait on the manager's "my list".
8. **The manager approves all five at once from a phone.**
   - The shell works in a phone's browser (C13 `10` D-283).
   - An "action on several rows" hands over **one link to identity's confirmation page**. The page shows every item with its main values and totals, "does the condition still hold", and "would be rejected now". The fingerprint covers the whole list; one passkey touch confirms (C13 `08` D-280; C7 D-173 pts 3–4, D-178).
   - **Each approval is recorded apart**, the manager as actor.
   - **Then each approved proposal is recorded automatically** by the write gate: the agent is actor and the manager approver. Every stage is checked again with the frame of the approval, except the task's life and limits (§2 P4; C4 D-93 pt 5, D-95 pt 7).
   - One rejected leaves the others recorded, and the page shows which (D-280). A rejected proposal is ended; the proposer is told through its workflow's summary (C4 D-94 pt 7; §4 D-245).
9. **The purchase orders go out** — P6.
   - A decision to send is recorded per order and per supplier, one recipient each (C11 "Channels" pt 3). → **S9**.
   - C11 asks C12. The content is computed at the decision's position and judged with **the supplier as reader**: one line closed means the whole message is not sent (C12 "Messages out" pt 1).
   - The address is a property of the supplier's entity (fmt outgoing `destination`).
   - C11 delivers by HTTP with the decision's identity in the key header, or by e-mail. The ceiling per mapping per day applies. The result is recorded (C11 "Delivering once").
   - Between two Unitis, the supplier's side keys the message by the number derived from the decision (C2 `08`).
10. **The supplier answers with its own order number** — C6, P1. There are two cases:
    - **A reply on the same call** is read by the `answer` mapping. `{"about": true}` finds the order, and the key is derived from the decision (fmt incoming; C6 D-197 pt 1).
    - **A later message** is a new message through an ordinary incoming mapping. The sender is the supplier, possibly a sender of the concept Supplier; the key is the sender + its number. The order is found by **our** number, and the supplier's number is recorded as a part. A constraint of the module ties the actor to the order's supplier; the Studio warns if none does (C6 Closing pt 3; fmt example `supplier_confirmation`).
    - If the message names **only** the supplier's own number, "find" fails. The write gate rejects; the supplier gets "received"; the responsible person sees it on "my list" and may send it again once the mapping is fixed (fmt incoming rule 5; C6 Closing pt 2). → **S10**.

**Seams:** S8, S9, S10, S11.

---

#### Case 4 — Insurance: monthly premium invoices by a reaction; a Stripe payment

**Result, step by step**

1. **Time passes.** C5's tick runs on the whole minute. At the first tick of the 1st, in the organisation's time zone, a timeline point is reached (C5 "The clock" pt 2). The reaction fires, for example **once per key and period (month)** or once per policy (C5 "Deciding what fires" pt 4).
2. **The reaction's own action is "issue"** — P8 by P3 (§2 P8 step 1; C13 `07` D-272 pt 5).
   - The kind of action is "issue", in the base module Documents.
   - Its parts: the view (pattern "document") and its version; parameters; the position (*T*, *R*); fields of prose; **one recipient**, the policy holder, taken from a property; the language.
   - Actor: the system. Approver: the installer. Valid time: *since*.
   - → **S12**.
3. **The content is computed** at the position of the decision, as a frozen rule, never cut. It is released by C12 **with the policy holder as reader** (C13 `07` D-273).
   - A clause of a private module cited in it must be opened to the holder by a read rule, or the issue is refused naming the clause (D-262/D-273).
   - A refused issue ends as a rejection record naming the parts. The module's responsible person is told (D-291; §2 P3 note). → **S13**.
4. **C13 renders the file** and computes its fingerprint. **A fact of result attaches the file**, which is the legal copy (§2 P8 steps 3–4). The document is a "document" entity whose origin is "issued" (C13 `07` D-274 pt 1). Personal values leaving to an outside recipient are written in the record of releases (D-272 pt 6).
5. **Nothing is delivered to the policy holders.** "Sending the file stays outside v1: downloaded and sent by hand. The recipient is still recorded" (C13 `07` D-272 pt 8; §1 Documents; C11 "Channels" pt 5, "a file sent with a message" not in v1). A separate plain-text e-mail reaction (P6) is possible. It needs its own reaction, and at ~100,000 bills the default ceiling of 1,000 a day must be raised (C11 "Limits" pts 2, 5). → **S14**.
6. **A week later Stripe sends a payment** — C6, P1. Stripe is a "showcase module after the core is stable" (§2 D-27). → **S15**.
   - Stripe's own incoming address; the HMAC signature checked with the vault secret for the kernel's kind (C7 D-175 pt 4, D-177).
   - The mapping matches `invoice.paid`. The event id is the key, so a duplicate gets the first result (C2 `08` case 1).
   - The amount is changed from cents to IDR. The invoice is **found by Stripe's invoice id**, recorded earlier from the answer to an outgoing "create Stripe invoice" call (fmt examples `create_stripe_invoice`, `stripe_answers_with_its_number`, `a_payment_from_stripe`).
   - The kind of action is "record a payment". Actor: Stripe's entity. Approver: the installer's advance approval, limited to that kind (C4 D-94 table, case 6).
   - The answer is 200 "received". The invoice's paid status is computed.

**Seams:** S12, S13, S14, S15.

---

#### Case 5 — Insurance: refusing a claim, a letter citing a clause, erasure with a ten-year hold

**Result, step by step**

1. **The handler refuses the claim.**
   - She opens the claim (P7).
   - She records the refusal by a kind of action (P1), herself as actor (C4 D-94).
   - "The rule that refused" is a rule card whose `clauses` pointer names a clause of the insurer's policy wording. The compiler checks the clause exists (C13 `03` D-262 pts 1–2).
   - The policy wording is general text: clauses in a module, here the insurer's private module (§1 Documents role 3; C13 `03` D-260).
   - → **S16**.
2. **Preview** — P7, the letter view, pattern "document". It shows what **the issuer** may see, the rest locked (C13 `07` D-272 pt 4, D-273). The item "citation" shows the clauses of the rules on the trace path that decided the value. Their number and title are those of the module set at the *R* of the computation (D-262 pts 3–4).
3. **Issue** — P8.
   - **The action.** C4 records "issue" with the view and its version, the claim as parameter, (*T*, *R*), her **fields of prose** (formatted text, facts with author and time), the recipient (the policy holder), and the language (D-272 pt 1).
   - **The content** is computed at the decision's position and released **as the policy holder**. The private clause must be opened to holders by a read rule, or the letter is refused naming the clause (D-273, D-262). The default for a private module's model is closed to outsiders (C2 `09` pt 7).
   - **The file.** The file is rendered and its fingerprint computed. Citations and logo are frozen in it. A fact of result attaches it, as the legal copy (D-272 pts 2, 7).
   - **The record of releases** gets the personal values leaving.
   - **Sending.** The letter is downloaded and sent by hand (pt 8). The document's text and file are marked personal (D-275, D-277).
   - → **S17**.
4. **A year later: "erase a person."** This is one kind of action, a confirmation of will by a person holding the right, on the confirmation page with a passkey. An agent may only propose (C7 Closing gap 1; §4 "Rights" pt 1; §4 Closing of part C, case 4). The page shows:
   - the person's own personal properties;
   - the entities referring to them, **grouped by the property they refer through** ("Claim, as insured", "Invoice, as holder", "Document, as recipient"), chosen per group;
   - what is held, until when, and why;
   - the recipients, from the record of releases (§4 D-228 pts 1–2, 4; C13 `07` D-277).
5. **The hold.** Tax invoices are held 10 years by a `hold` in a module: its concept, the properties held, a formula giving the date, and a reason. "Not computable means held" (§4 Closing of part C pt 1). For documents issued, the hold is on the document's file and text; a kind not held gets its own date, a hold already ended (C13 `07` D-276 pt 4, D-291). Held values are **left out of the action**, so it is not refused whole (`held_by_law`; §4 D-228 pt 2, D-245).
6. **What is erased.**
   - The redaction destroys the chosen personal values, the same values in rejection records, the claim letter's file content and text, and derived stores. The frame and the **fingerprint** stay (C4 "Special actions" Redaction; C1 `02` "Personal data"; C13 `07` D-276 pts 2–3).
   - It never fires a reaction (C5 D-189 pt 2).
   - Producing the letter again shows "redacted" (§4 Closing of part C pt 2).
   - The login, if any, ends in the same act (C7 pt 5).
   - The record of releases entries are kept (§4 D-228 pt 4).
   - Backups keep values ≤ 30 days. The copy already sent by hand cannot be called back (C1 `02`).
7. **When the hold ends** (in ~9 years), a default reaction in System proposes the rest of the erasure, with the same confirmation (§4 "How long things are kept", Erasure by time pt 2).

**Seams:** S16, S17, S18, S19.

---

#### Case 6 — Insurance: a regulator's new circular, an association's copy, the insurer updating and installing

**Result, step by step**

1. **The regulator publishes.** "Nothing in v1 watches an issuer outside the system: a new circular reaches the copy only when a person of the copier brings it in" (C13 `03` D-291 pt 4).
2. **The association drafts.** It owns the copy under its own name, marked "copied by X from …" with the source and the fingerprint of the original file (D-263). A person or the Studio's agent drafts the new version by draft operations; an agent never sends a whole text (C6 "Building through the Studio" pt 3; C13 `03` D-264).
   - The original file is an attachment in the association's kernel; the module holds only its fingerprint (D-265).
   - A changed provision keeps its clause name, and its new text starts review; a new provision takes a new name (D-291 pt 1).
   - "Translation behind" is computed at freezing (D-291 pt 2).
3. **The association freezes** at its home, by a person with "may freeze" from the confirmation page (C10 "Freezing", D-165).
   - The stages run: 0 admission, 1 compiling, 2 against the previous version (CHANGE-6/7), 3 per set, 4 mandatory quality, 5 examples confirmed by a person, 6 the person decides.
   - The D-263 review covers only rules **in its own draft** that point to changed clauses (C13 `03` D-263).
   - The package is signed by the association's home key (§4 D-218).
   - → **S20**.
4. **The package reaches the insurer**, through the door "bring in a package": a file, or fetched from its home. Who may fetch follows the read rules of the model: "a community module open to everyone, a private one only to its organisation's members" (C13 `05` D-269 pt 8). The four checks follow; the association's public key is registered in Community OS (§4 D-218 pt 2). → **S21**.
5. **The insurer's module.** It names the association's version exactly (CHANGE-14, ADDRESS-11), so the new circular changes nothing for it until it freezes a version naming the new one (CHANGE-15). The insurer drafts its module against v2 and freezes it at its own home.
   - At stage 6, **every rule pointing to a clause whose text in the language that holds, or whose place, differs between the version used before and after** is changed in the draft or confirmed "still right" by a person. This is one confirmation on the page of freezing, kept in the freeze record (C13 `03` D-263; C10 Freezing stage 6; C13 `08` D-279 pt 8).
   - The changed limit is data, not text: "data used by rules is not text" (C13 `03` D-258). So the number must change in the insurer's rule or a setting ("change a setting", reason required; C2 `06`).
   - → **S22**.
6. **Installing** — P5 (C10 "Installing").
   - **The draft.** The application's draft moves the association's module and the insurer's module to their new versions and adds the view module. The chain plan follows CHANGE-16. If any other installed module still names the old association version, the install is refused naming it, and the plan shows the newest set installable now (C10 pt 1).
   - **Before deciding**, the behaviour-change report names **the clauses changed and the rules pointing to them** (D-262 pt 6), and the views changed or broken (C13 `05` D-269 pt 3).
   - **The view module** records the versions it was written against. Its installation checks and `shows` examples run against the new set at stage 3. A break is refused, with three ways out (C13 `05` D-268, D-269 pt 2).
   - **The view shows the limit** by pointing to a property, computed value, or setting address in a logic module. A view cannot hold a formula, or a number from clause text (C13 `02` "Pointing").
   - **One confirmation**, then the cut through C4, then clean-up. Readers of the clause see "copied by X from the circular …" (C13 `06` pt 6).

**Seams:** S20, S21, S22, S23.

---

#### Case 7 — Personnel: Sari, an agent in an MCP Apps host, salaries, a bonus proposal, approval

**Result, step by step**

1. **Connecting.** The host's agent connects by OAuth. Sari is sent to her organisation's login page (passkey) and the page "allow this client". There she opens **one chat task**: the workflow if any, its life, and optionally an advance approval for that task. One agent entity exists per client per organisation (C7 D-174, D-175 pts 1–2).
2. **"Show the salaries of my team."** The request for a page comes as a tool of the MCP server (C6 Closing, D-291) — P7.
   - C13 composes the same page description; the host renders it in an isolated frame (C13 `09` D-281 pts 2–3).
   - **Content is read as the agent's session**: Sari's rights ∩ the workflow, **never as Sari alone** (D-281 pt 3).
   - **With no workflow**, the agent never gets values of personal properties. Salaries show "closed to you", and the schema hides personal fields (C12 "Who reads" pt 1, D-180; C12 "What is released" table).
   - **With a workflow** whose `may_see` names salary, and a read rule opening the team's salaries to Sari, they show. Each is written in the record of releases, MCP Apps included (D-281 pt 8). They enter the model's context outside v1, which cannot be called back (C1 `02`; §1 "Stated openly").
   - → **S24**.
3. **"Propose a bonus for one employee"** — P1, the agent as actor on behalf of Sari (§2 D-26; C7 table).
   - The kind of action comes from Sari's kinds, or the workflow's `may_do`. The employee must be there for the agent (C4 D-95 pt 9).
   - The agent says it is unsure by proposing (C6 D-201 pt 6).
   - The proposed facts are kept as facts of their properties, the bonus marked personal (C2 `11` D-171).
   - The proposal waits on the approver's "my list" (§4 D-239).
   - → **S25**.
4. **Approval.** Inside the agent's frame, the approving card holds **only a link to identity's confirmation page** (D-281 pt 4).
   - Sari logs in with a passkey before anything is shown. The page shows exactly the proposal, released with **Sari as reader**, so the salary and bonus are visible to her. She confirms with a second touch bound to the fingerprint (C7 D-173 pt 3, D-178 gap 3).
   - The approval is recorded through C4, Sari as actor.
   - The approved proposal is then recorded automatically, the agent as actor and Sari as approver, all stages checked at that frame (§2 P4; C4 D-93 pt 5). Her own limits, as content, still bind (C6 D-201 pt 2).
   - An agent can never approve, even with Sari's token (C6 "MCP tools" case 3; C7 case 2).

**Seams:** S24, S25.

---

#### Case 8 — Finance: figures "as of the end of last month", a report, a backdated correction, an auditor

**Result, step by step**

1. **On the 3rd, the controller reads the figures** — P7, or P2.
   - "The end of last month" is a relative time from a closed list, resolved **by the door** in the organisation's time zone to its last instant. It is shown as the page's *T* ("as of …"); *R* is the latest knowledge by default (C13 `02` "Pointing", D-255, D-291; C6 "Reading out" pt 1).
   - The frame holds the control of time "as we knew it on …" (C13 `02`; C13 `10` pt 7).
   - A kept result is marked "computed as of position *X*" (C3; §2 locked signals). C12 filters what she sees.
2. **She issues the monthly report** — P8.
   - Preview (P7), then the action "issue" by her: the view and its version, parameters, (*T*, *R*), and her **commentary as a field of prose** (formatted text, a fact with author and time). There is no recipient, so **the reader is the issuer** (C13 `07` D-272 pt 1, D-273).
   - The content is computed at the decision's position. The file is rendered and its fingerprint computed; a fact of result attaches it as the legal copy (§2 P8).
3. **Two weeks later, a sale of last month is corrected** — P1, kind "correct a value" (C2 `11` D-159).
   - A reason is required (FACT-21). The correction takes the target's valid time (fmt rule 5). Every later time is checked again (§2 Migration; C4 case of conformance 14).
   - C3 updates timelines from *T* on.
   - Any firing set off by the old value goes on the list of firings set off by knowledge later corrected (C5 D-192 pt 4).
4. **What happens to the report.**
   - **The issued file does not change.** Produced again from the action's parts, it is the same content (D-272 pt 3).
   - **"A correction is a new issue"**; the earlier issue stays, and the document's page lists every issue (D-291).
   - **The signal** "the numbers have changed since this text was written" is **computed, not recorded**: the values of the section the commentary belongs to, at the *R* the prose was recorded and now. It is **shown on the document's page in the shell beside the file, never in the file** (C13 `06` D-270 pt 7, D-291).
   - **"Why it changed"** explains the difference between the two points: "differs … by a correction by X on …, +amount" (C3 "Five kinds of explanation").
   - → **S26**.
5. **The auditor uses the door "corrections"** — P2, a door of the system's own (C6 "Reading out" table; C6 "Learning loop" pt 1, D-205; C6 Closing pt 4, D-207).
   - The door gives corrections and retractions grouped by concept and property, counted per period, each opened page by page, with their reasons.
   - **"Anyone may open it, filtered."** Being an administrator gives nothing: "No role, the administrator included, reads all data by default" (C12 Concept).
   - The correction appears and counts **only if** the corrected sale value is readable by the auditor. Its reason is readable only where every fact of its action is (C12 table, D-207).
   - The actor is shown only if the actor's entity is there for the auditor (C12 "Provenance").
   - Rights are judged now, by the read rules installed now (C12 "How it judges" pt 1, Closing gap 3).
   - → **S27**.

**Seams:** S26, S27.

---

#### Seams and holes

1. **S1 (case 1) — no sign-up path in v1.**
   - **The texts:** the birth of a main kernel and the founder's first invitation hang on "the organisation account" made in **Community OS** (C1 `02` D-38/D-41; C7 D-176 pt 1). But Community OS "is not part of v1" and is built only once v1 is mature (§1 D-247; §2 D-247). No v1 door, kind of action, or main path creates an organisation account, adds it to C7's "list of organisations", or starts the birth action. The birth action is not on any of the paths P1–P8 by name.
   - **Assumed:** some operator or Community OS process makes the account and calls the birth.
2. **S2 (case 1) — the birth package's list is stale.**
   - **The texts:** its content list (C2 `11` D-88 pt 1) omits the configuration module **Presentation** (D-270), which the table D-85 includes. It also omits **the Studio's own view module**, said to be "a view module of the birth package" (C13 `05` D-269 pt 6).
   - **Assumed:** both are in the package.
3. **S3 (case 1) — staff rights and navigation per role are not tied to the community module.**
   - **The texts:** roles are facts (§2 D-17) and rights are content in Permissions (C7). The clinic module's read rules and constraints must read some role, but nothing says how a community module's notion of "receptionist" or "nurse" is bound to the organisation's role facts. Navigation per role is the application's (D-269), and its "role" is not defined against Permissions. Nor is it stated that the administrator holds "may freeze" and "who may install" by default.
   - **Assumed:** the module defines its roles, the founder records them, and the administrator holds both rights.
4. **S4 (case 1) — the nurse may see no names.**
   - **The texts:** the title of Patient (the name) shows in a generated list "always through the read gate" (D-289). If the clinic module's read rules do not name it for nurses, the list shows the concept's label and "closed to you" per row. Each title shown is a release recorded (D-179). What the community module opens by default is not given.
   - **Assumed:** the module opens Patient and its title to clinical roles.
5. **S5 (case 2) — whether and how it fires depends on content.**
   - **The texts:** with the default "current only", the reaction fires as if now (*since* = *learned*), losing the fact that the result is three days old. `fire_marked` is the choice the texts use for critical lab results (C5 D-189 cases), but nothing makes it the default or advises it for this condition.
   - **Also:** an incoming correction needs a `reason` in the mapping; with none, the write gate rejects it (fmt incoming rule 11). The lab is told only "received".
6. **S6 (case 2) — "telling the doctor".**
   - **The texts:** there is no in-system notification. A notice inside an application is computed, not an effect (D-22), and internal communication is outside v1 (D-278). The consequence can only be a kind of action, a mapping, or a workflow (fmt). So the doctor is told by **e-mail**, through an outside mail service that "sees its content" (C12 Closing, accepted). Either the health data must be opened to the doctor or nothing is sent. Or the module records a fact shown in a named reading.
   - **Contradiction:** C13 `04` D-266 pt 2 says a named reading marked as a work list goes "into the list of things to handle". §4 D-239 pt 2 says the business's work lists **stay apart** from "my list" ("two places, stated openly").
7. **S7 (case 2) — the doctor at *since* or now.**
   - **The texts:** the recipient of a late message is read at *since* (three days ago) unless the author reads it at `learned` (C5 gap 9). Which doctor is "the patient's doctor" is therefore the module author's choice, and the Studio only advises it for `fire_marked`.
8. **S8 (case 3) — one task or two.**
   - **The texts:** gathering is by a key the module chooses (e.g. preferred supplier). Two items of different suppliers give **two** tasks, not the one woken agent of the story. It is also not stated whether "starting a task" and "the decision to send" the wake mapping are one action of the reaction or two (C2 `11` lists both as kinds the mechanisms record).
9. **S9 (case 3) — what makes the purchase order leave.**
   - **The texts:** §2 P6 step 1 allows a decision to send "as an approved proposal for a message that needs judgement". But "the decision to send" is a kind of action that **the mechanisms record themselves** (C2 `11`; C11 "Delivering once" pt 3), and approving a "purchase" proposal records a purchase, not a sending. The texts do not say how an approved purchase becomes a decision to send.
   - **Assumed:** a separate reaction on the recorded purchase order, with a mapping consequence.
10. **S10 (case 3) — a confirmation that names only the supplier's own number.**
    - **The texts:** a later message can find our order only by a property we hold. The supplier's own number is unknown to us until recorded, so "find" fails and the action is rejected (fmt incoming rule 5). The supplier gets "received" and the responsible person must fix the mapping. Only a reply on the same call (`about: true`) avoids this.
11. **S11 (case 3) — re-approving a proposal the agent cannot see.**
    - **The texts:** each approved proposal is checked again at approval "except the life and limits of its task" (C4 D-95 pt 7). "An agent acts only on what it may see" is checked at stage 3 for agents; at approval the actor is still the agent, but its task may have ended. Whether the "there for the agent" check runs again at approval, with which agent rights, is not stated. Nor is the most items per list (D-280, "a number at implementation").
12. **S12 (case 4) — one consequence for two jobs.**
    - **The texts:** a reaction's consequence names **exactly one** thing (fmt "The reaction"). "Issue" records a **document** entity (D-274 pt 1), not the receivable invoice whose amount a payment later settles. Recording the invoice as facts, issuing its document, and creating it at Stripe are three consequences, so three reactions. How the document issued links to the invoice entity is not stated.
13. **S13 (case 4, case 5) — where a refused issue is refused.**
    - **The texts:** P8 says "the decision first, the result after": the action "issue" is recorded (step 1), and then the content is released (step 2). But D-291 says "a refused issue ends as any refused action — a rejection record (C4)". So either the write gate asks the read gate while checking "issue" (no such step in C4 "Checking one action"), or the decision is recorded and the result is "not issued", which then is not a rejection record. The two texts do not meet.
14. **S14 (case 4) — invoices never reach the policy holders.**
    - **The texts:** the file is not delivered in v1 (D-272 pt 8; C11 limit). At ~100,000 invoices, "downloaded and sent by hand" is the only way. The recipient is recorded in the record of releases as the reader, while the person who downloads the file reads it under their **own** rights (file follows the document's read rules, D-290). So what really leaves is not judged as the recipient.
15. **S15 (case 4) — Stripe in v1.**
    - **The texts:** Stripe is a showcase module "after the core is stable" (§2 D-27). For the payment to find its invoice, an outgoing "create Stripe invoice" call and its answer mapping must have run earlier. This is not part of "the reaction issues the invoices", and nothing in the texts says how the policy holder came to pay through Stripe.
16. **S16 (case 5) — what "the rule that refused" is.**
    - **The texts:** a refusal by the handler is an action, not a rule. If "the rule that refused" is a **constraint** that rejected an action, its citation is "in the refusal itself" (D-291 pt 5), which is a rejection record. A document view cannot point to a rejection record: its items point to properties, computed values, and readings (C13 `02` "Pointing"). The letter can cite the clause only through a computed value whose trace passes the rule.
    - **Assumed:** a computed property such as "covered".
17. **S17 (case 5) — preview and issue differ by reader.**
    - **The texts:** the preview shows the issuer's view, while the issue is judged as the policy holder (D-273). The letter may fail at issue after a clean preview, for example on the private clause. Opening "the policy wording to its holders" needs a read rule over the **meta view** whose condition relates the reader to the clause. The texts give the example but not how such a rule reads kernel facts about the reader.
18. **S18 (case 5) — whether erasure reaches the prose.**
    - **The texts:** the fields of prose are facts of the action "issue" (D-249, D-272). Erasure reaches documents "whose recipient is the person, or whose subject refers to them" (D-277), and the document's **text and file** are marked personal (D-275). It is not stated that the **prose facts** themselves are personal properties of the document, and so within the reach of "erase a person". Names written freely in prose are a limit stated openly (D-277).
19. **S19 (case 5) — what the hold covers.**
    - **The texts:** the hold is "per kind of document" through the `hold` form (D-276 pt 4, D-291). The tax-invoice hold protects invoices, not the claim letter, so the letter's file is destroyed after one year. Whether a claim letter should be held (as evidence in a dispute) is content the texts leave to the insurer; nothing flags it.
20. **S20 (case 6) — keeping a clause's name when its meaning changes.**
    - **The texts:** a changed provision **keeps its clause's name** (D-291 pt 1). Yet "a meaning changed at its root takes a new name" (D-260 pt 5), and CHANGE-7 forbids changing the meaning of an address at that address. Whether a changed **limit** in a clause is a change of meaning is not decided.
    - **Also:** the association's freeze triggers no review for rules in **other owners'** modules. Their review happens only when each insurer moves.
21. **S21 (case 6) — how the insurer gets the association's copy.**
    - **The texts:** an association's copy "for its members" is either a private module, which only the association's **own** members (persons with logins there) may fetch, or a community module open to everyone (D-269 pt 8; C2 `09` pt 7). Member *organisations* are not "members" in the system's sense. There is no way to share it with member organisations only.
    - **Also:** the original file of the circular stays in the association's kernel, unreadable by the insurer (D-265).
22. **S22 (case 6) — where the changed limit lives.**
    - **The texts:** the limit as a number cannot live in the clause text ("data used by rules is not text", D-258). Whether it lives in the association's module (a computed property or setting) or only in the insurer's rule is not said. If it is a setting, its value is a fact the insurer records by "change a setting", not something a version brings.
    - **Assumed:** a value in the insurer's own rule, changed in its new version. The view module can show it only if it is a property, computed value, or setting.
23. **S23 (case 6) — views are bound differently from logic modules.**
    - **The texts:** a view module is bound to versions "written against" and checked at installation, a range in effect (D-268). Logic modules need exact versions (CHANGE-14/16). This difference from the standard is named openly (CF-55). The texts do not say what happens to the view if the limit moves from a fixed value in a rule to a setting under a new address.
24. **S24 (case 7) — salaries without a workflow.**
    - **The texts:** with no workflow, "show the salaries" can only return "closed to you" (D-180, D-281 pt 3), though Sari may see them in the shell. The story works only if Sari's chat task uses a workflow whose `may_see` names salary. The story does not say she chose one.
25. **S25 (case 7) — the approver of record for a chat agent's proposal.**
    - **The texts:** every agent action needs an approver (FACT-20; C4 D-94 kind "Agent: always"). For a **woken** agent, the installer's advance approval covers recording its proposals (D-178 gap 3). For a **chat** agent, nothing names the approver of record of the "propose" action itself, unless Sari gave an advance approval for the task covering it.
    - **Also:** with no workflow, "direct or proposal" is undefined (it is a workflow notion, fmt rule 4), and the agent cannot read back the personal bonus value it proposed.
26. **S26 (case 8) — the "numbers changed" signal is not fully defined.**
    - **The texts:** it compares section values "at the *R* the prose was recorded and now" (D-270 pt 7), and does not state the *T*. The document's *T* (end of last month) is assumed.
    - **Also:** the issued report's text and file are **marked personal always** (D-275, D-291). Anyone but the issuer, the auditor included, needs a read rule opening that kind of document.
    - **And:** "a correction is a new issue" is left to the controller; nothing tells her or proposes it, since the signal only shows on the document's page.
27. **S27 (case 8) — the "corrections" door's period.**
    - **The texts:** the door counts corrections "per period" without saying whether the period is by **recorded time** or by **valid time** (D-205 pt 1). A backdated correction of last month made this month falls in different periods depending on which. The auditor's view of the door depends entirely on read rules opening the sale values; the texts give no default for auditors.

## Third run — the closing (11 Dec 2026)

*Planned 11 Dec 2026, agreed by Fareza.* The blind paper test at the closing of the specification (CLAUDE.md §8, item 15 (e)). **Two aims:** show that `spec/` alone, after the build-ready cleaning and the split from `implementation/` (D-333 – D-340, D-359 – D-363), still carries the whole meaning end to end; and that the seams decided since the second run (D-295 – D-374) hold.

**Method:** as the second run — a fresh session in a folder outside this repository (`claude -p --restricted`, tools Read, Glob, Grep only), with a copy of `spec/` (the 97 blocks of "Tested"/"Checked" and the 2 "Traced" removed, checked by a search and a diff) and the standard's normative text; no log, no guide, no expected results. The expected results were written from the specification before the run, approved by Fareza, and kept outside the folder. **New measure:** every link from `spec/` into a folder not copied — 107 links, 55 into `implementation/` — leads nowhere; a step answerable only behind one is a finding "lost in the split".

**Nine stories:** the second run's eight, story 5 widened — the letter from a view of the insurer's **private** module to an outside recipient (D-373) — and **story 9, new**: a view module built with the Studio's agent, previewed, frozen, and installed with a navigation for nurses (D-353 – D-355, D-364 – D-366, D-372, D-374).

**Three holes expected before the run:** A — community modules before Community OS; B — the navigation card checked only at installing; C — "would be rejected now" on identity's page with no door.

**Budget:** about one working day, the brake at one and a half.

### Result of the third run

*Run 11 Dec 2026. Decided the same day (D-375 – D-379).*

**The run.** The fresh session traced the nine stories from the copy alone and reported **37 notes**. It read §1, §2 and eight components whole, and the others by the sections the stories touch.

| # | Expected | Traced |
|---|---|---|
| 1 | Founded by the operator's command; the birth package; four checks, the community set signed by its home; one confirmation; default navigation; the title the one personal column | ✓ — *found:* no base kind records a staff person (D-379); the default navigation against §2 "then the community's views" (D-378); a clinic in its own installation founded unregistered, as D-312 says |
| 2 | The correction in; late by the day of recording; the doctor told by e-mail, a part closed → `closed`; the fingerprint by identity | ✓ — the stale text of C5 ("follows 'not sent'") met and not seen (D-375) |
| 3 | Gathering; the token per attempt; the fences; five approved in one confirmation, recorded apart; the orders sent by a reaction; the answer in | ✓ — *not reached:* who computes "would be rejected now" on identity's page (hole C, D-375) |
| 4 | Issued by a reaction, the holder the reader, `not_issued`; the Stripe payment | **Partly** — the tracer chose a kind of action and a mapping, an author's choice; *found:* how a reaction's issue gives *T* and *R* (D-375) |
| 5 | Preview as the issuer; issued as the holder; the view's text, labels and brand out by the issuer's act, a private name leaking, stated openly; the clause by a read rule; erasure with a hold | ✓ — *found:* no check keeps views apart from logic (D-375); rights when produced again (D-375); who is told of `not_issued` (D-375) |
| 6 | The copy frozen at its home; the insurer's review at stage 6; the views checked | **Partly** — *found by the tracer:* the copy "a community module" has no home before Community OS (hole A, D-376); the copy is the association's own module (D-377) |
| 7 | Read as the agent's session; the proposal covered by the one-time permission; approval only through identity's page | ✓ — the page tool missing from C6's list (D-375); hole C not reached |
| 8 | *T* by presentation's door; the report frozen; the signal at the document's *T*; corrections by recorded time | ✓ |
| 9 | Drafted by operations; `shows` confirmed by a person; preview through the module lifecycle; frozen from the confirmation page; installed with `navigation` in the application, `navigates` as acceptance tests | **Partly** — the card put in the right module, so hole B not met as foreseen; *found:* how a card enters the application's draft, draft operations not listed for views, no home in the navigation (D-375) |

**Every story ran end to end from `spec/` alone.** Hole A confirmed and met by the tracer; holes B and C confirmed in the text, not met. **Nothing lost in the split:** of three steps the tracer placed behind missing links, two are answered in `spec/`, one is on no story's path. The order of phases — Community OS built before production — was stated only in the implementation guide; its observable part enters `spec/` with D-376.

**The notes sorted:**

| # | Note | Sort | Done |
|---|---|---|---|
| 1 | Files at the folder's root | Method | — |
| 2 | A certificate for an installation of its own | Already stated | D-312 rule 3 |
| 3 | "An unregistered organisation has none" | Unclear | D-375: a key, no certificate |
| 4 | No base kind records a staff person | **Hole** | **D-379** |
| 5 | A module set has no form | Already stated | D-247 |
| 6 | Community views against the default navigation | **Contradiction** | **D-378** |
| 7 | The birth package's navigation | Already stated | No card: the default |
| 8 | No code for a second birth | Already stated | Only the module lifecycle submits it |
| 9 | `late` | Content | — |
| 10 | Which module holds the lab's mapping | Content | — |
| 11 | No sending service set | Already stated | A setting with no value |
| 12 | One wake or two | Content | — |
| 13 | How a proposal reaches its approver | Already stated | D-375: one sentence |
| 14 | A confirmation by e-mail | Scope | §1, Later |
| 15 | The ceiling at an insurer's volume | Limit stated | A setting |
| 16 | An issue by a reaction | Unclear | D-375: *T* = *since*, *R* = the decision |
| 17 | Base content not written | Scope | At implementation |
| 18 | Steps behind missing files | Lost in the split — not confirmed | D-375: a stale pointer |
| 19 | A view in a logic module | Unclear | D-375: checked at freezing |
| 20 | "Its own logo" | Already stated | The organisation's brand |
| 21 | Who is told of `not_issued` | Unclear | D-375: the issuer's "my list" |
| 22 | An erasure asked from outside | Limit stated | — |
| 23 | Rights when a document is produced again | Unclear | D-375: at the decision |
| 24 | The home of the association's copy | **Hole** | **D-376**; **D-377** |
| 25 | Where the limit lives | Content | — |
| 26 | The page tool missing from the list | Stale | D-375 |
| 27 | Sari approving her own agent | Content | PROOF-32 |
| 28 | Moving a valid time | Already stated | The general door |
| 29 | The report's reader | Content | — |
| 30 | The auditor and the record of releases | Already stated | D-186 |
| 31 | "The door for corrections" | Already stated | C6 |
| 32 | Agent-written `shows` | Already stated | C10 quality |
| 33 | Draft operations omit newer forms | Stale | D-375 |
| 34 | How a card enters the application's draft | Unclear | D-375 |
| 35 | Where the preview appears | Already stated | — |
| 36 | Dewi's rights | Already stated | Permissions |
| 37 | No home in the navigation | Stale | D-375: the first entry |

**Found by the comparison besides:** hole B — `navigation.1` checked only at installing (D-375, with note 19); hole C — the confirmation page asks "check only" and the read gate's door 4, as presentation does (D-375); the key of presentation's fact of result (D-375).

**Decided by Fareza:** no organisation lives before Community OS, so the specification keeps no mechanism for a time before it, and the preview's tests sign their community modules with the preview's own key (D-376); an association's copy of a regulator's text is the association's own module, as D-263 says (D-377); the views of installed view modules in the default navigation (D-378); a base kind recording a person (D-379). **The rest by Claude** (D-375). **The closing test is done.**
