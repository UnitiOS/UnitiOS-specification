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

Chosen before the test; none added during it. Samples are in [`test/Q-15-module-format/samples/`](../test/Q-15-module-format/samples/system/demo.sales@v1.json).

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
