# C3 — Evaluator

*Component file, started 4 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20). Its paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1, 2, 3, 5, and 6 (D-30, D-110). Its place in the order of work: D-91.*

## Specification

### Concept and boundaries

*(D-100)* Root question: **given what the organisation knows as of *R*, and how it works by its module set, what is true at *T*?** Reading, judging an action, reacting, and anticipating are all forms of this one question.

**Why an evaluator.** The kernel keeps only testimony; a computed value is never recorded as a fact (I-A3). So everything an organisation needs to know — stock, balances, statuses, what is overdue — must be **derived**, by the meaning written in the graph, not by code, and reproducibly. The first design (Aug 2026) stated it as "the ontology is the source, the schema is derived" and "AI never owns numbers"; both prototypes derived numbers by translating the graph into SQL, so the database computed, and the graph was shaped to fit the compiler. The standard gives calculation a language of its own (`form/06`), with a meaning set by its text, not by a database.

**The picture** (stated by Fareza): **the standard is the language; the graph holds the rules, the logic, and how the organisation works; the kernel is the book of record; the evaluator is the one that reads the book through the rules** — the place of thinking and computing, in the brain metaphor of D-50.

**Definition.** The evaluator is **the one component that runs formulas** — for reading, judging, reacting, and anticipating. *Widened by D-109:* it also knows when their results change, as time passes and as knowledge grows ([knowing what changed](#knowing-what-changed)). What counts as a formula:

| Formulas — run by the evaluator | Not formulas — stay where they are |
|---|---|
| Calculation rules and constraints | Checking the form of facts: value type, fit, required parts (C4, D-93) |
| Conditions of reactions | Which facts hold at two times (C1, D-45) |
| Conditions of read rules, and "may see" of agent workflows | Whether a module or a formula is valid (the compiler, C2, D-52) |
| The content and the recipient of outgoing messages | |
| Quality rules over the meta view (D-73) | |
| Module examples | |
| Free questions (below) | |
| **Fixed formulas of the system's mechanisms:** totals per task and per period of agent limits, the life of a task, "does the condition of this proposal still hold" (D-85), the summary of a task (D-83) | |

**Eight disciplines**

| # | Discipline | Note |
|---|---|---|
| 1 | **The one place where formulas run.** Other components ask; none computes on its own | A lesson of the PoC: two judges end in disagreement (D-52). C4 already does not compute (D-92) |
| 2 | **Meaning only in the evaluator.** The kernel and the database only find and filter facts as written. Whatever needs a rule, a conversion of units, or a computed value is computed here | The kernel says which facts hold; the evaluator what they mean (D-37). Which filters the kernel may run is set in the joint session on storage and speed |
| 3 | **Only reads.** Never records a fact; its results are not facts; a projection may be dropped at any time | I-A3; CALC-16; CALC-45..47 |
| 4 | **Always the same.** A result depends only on the facts, the module set, parameters, *T*, and *R*. No "now", no randomness, nothing from outside, no call to an AI model | I-A4, I-A5; CALC-14, CALC-15 |
| 5 | **One reading of the language.** *D-233:* a relaxing of a later version of the standard read by the version the content was written for — a module's by its form versions, the kernel's by System ([§4](../4-cross-cutting.md#the-versions-of-the-module-text-format)). Reads only the compiler's intermediate representation, never interprets rules on its own; may compute in any way if the result is exactly the same, measured against the conformance cases and the reference calculator | D-64; CALC-19 |
| 6 | **Names its sources and its formula.** Every answer names what, for which entity, *T*, *R*, the module set, and how fresh it is; a free question also names its formula | CALC-44, CALC-47 |
| 7 | **Honest.** Empty or not computable, with a reason, never a guess; an estimate is not a computed value but a fact with an actor and an approver | CALC-28..30; D-15 |
| 8 | **What judges or acts comes only from frozen rules.** Constraints, conditions of reactions, and read rules are frozen and proved by examples; a free question only answers | The read gate judges a free question **before** it is computed, and it reads only details the asker may read (sharpened by D-101, point 5) — *sharpened by D-107:* in two layers, before computing and, before anything is released, on what was really read |

**The direction of speed.** The evaluator is fast because it **keeps results ready and updates them step by step**, per action — not because of where the arithmetic runs. Computing outside the database does not make it faster by itself: data must still be brought to it. The numbers are measured in the joint session on storage and speed (D-49, D-91), including a scale that does not fit in memory (the large insurer).

*(D-148)* **Who computes: the evaluator in memory, alone.** Rules are never translated into SQL or into another engine's language, also for heavy reports: one reader of the rule language. Heavy reports read the two-range cards (D-147) and are computed by the evaluator in batches. Measured in the joint session: about 3.4 ms a policy against about 1 ms assumed (D-117), while one simple rule runs at about 9 million evaluations a second per core (D-129) — the cost lies in how the evaluator handles data, so making it faster is work for implementation. Reports asked again and again use **summaries kept ready** (D-117), the step that comes after the cards by failure criterion 5 ([§6](../6-implementation.md#targets-and-failure-criteria)). Nusantara's heavy report keeps its target of 10 seconds; reading the cards alone took 15 – 20 seconds a time, so it is reachable only with summaries kept ready. **An open risk with a trigger:** measured again in the load test of the whole system ([§6](../6-implementation.md#testing), stage 3).

**Free questions are in v1.** Five kinds of question, and what v1 does with each:

| # | Kind | Example | In v1 |
|---|---|---|---|
| 1 | The formula exists in the graph | "The remaining credit of every customer, smallest first" | An ordinary reading, also as a list, a filter, or an order |
| 2 | **Composed from the graph**, with no formula in any module | "Total sales per region last quarter", when sales and region exist | **A free question**: a formula in the standard's language over the installed model; detail in part B |
| 3 | The structure is not in the graph | "Customer satisfaction", with no such property | Not computable: answered "not in the model", with the way out — extend the graph (C10, the Studio) |
| 4 | The entities are not in the system | "A competitor's prices" | Not computable: outside knowledge; if needed, recorded as facts with an actor and an approver |
| 5 | An estimate or a judgement | "Will this customer pay?" | Not computable: a fact marked as an estimate (D-15) |

A free question is **only an answer**: never used by a constraint, a reaction, or a read rule, and never recorded as a fact. A number from it that is sent outside is recorded as the act of reporting it (`form/06` §2.16). It extends the standard: a computed value in the standard names a computed property of a module (`form/06` §2.14), a free question names its formula instead.

**Role**

| For | The evaluator's role |
|---|---|
| **Capability levels** (D-05) | Remember: reading at two times. Understand: facts turned into meaning — stock, balances, statuses. **Answer & Explain: almost wholly** — answers with their trace, reasons for what cannot be computed (D-14). Notice: computes conditions of reactions and keeps them as timelines, reporting when they change (D-109), statuses such as "overdue", and "still holds?" of proposals. **Anticipate: almost wholly** — a future *T*, what-if in scenario kernels, the impact of a change to the graph; estimates are not its own. Act & Learn: constraints that judge agents' actions, summaries computed from actions recorded, evidence for learning (traces, rejections), quality of the graph |
| **People at the end** (through the shell — *D-246* — or applications built by others, D-07, D-11) | Every number shown; every rejection message; "why is this number so" (the trace); honesty ("not computable, because…", "computed as of 09:15, 3 new facts since"); the content of messages they receive; what-if and the preview before installing; speed as felt |
| **Agents** (D-08) | An agent reasons on the graph and asks the evaluator to compute from the facts; it never owns a number. The evaluator is its calculator and its source of evidence, how it knows what it does not know (results not computable), where it tests its proposals (examples, scenarios; an agent never proves itself, D-77), and a fence it feels (constraints, traces filtered by its narrowest rights, D-25) |

**Boundaries**

| Component | It… | The evaluator… |
|---|---|---|
| C1 Kernel | Returns the facts that hold, and filters values as written | Gives them meaning |
| C2 Model store (the compiler) | Judges whether every formula is valid, a free question included | Only runs formulas |
| ~~C9 Change tracker~~ | Withdrawn by D-109; its duty is the evaluator's | Knows what an action affects ([knowing what changed](#knowing-what-changed)) |
| C4 Write gate | Decides the outcome: recorded or rejected | Computes constraints and the fixed formulas of limits |
| C12 Read gate | Alone calls the evaluator for outside askers; judges a question before it is computed and on what it really read; filters the output (D-107); *widened by D-110:* for every reader outside, the recipients of messages included | Computes everything for frozen rules |
| C5 Reactions and clock | Holds the clock and gives *T*; decides what fires (D-109) | Never knows "now"; keeps the conditions of reactions as timelines and reports their changes (D-109) |
| C10 Module lifecycle | Decides freezing and installing | Computes the preview, the examples, and the behaviour change |
| Agents and people | Reach it only through the doors (C6) and the read gate, which alone calls it for them (D-107) | Is never called directly |

**Tested on eight cases** (4 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory (conformance 02) | A manager reads the stock | ✓ Computed from facts, never stored |
| 2 | Organisation (conformance 10) | A large purchase approved by the buyer alone | ✓ C4 asks; the evaluator checks the constraint before and after the action; C4 decides |
| 3 | Purchasing | An agent with a limit of 50 million per task | ✓ *Found:* a total of money per task is arithmetic with units and exact numbers; if C4 summed on its own, money would be computed in two places → the fixed formulas of limits run in the evaluator, C4 only decides (sharpens D-95, point 3) |
| 4 | Finance | Dunning on day 15 | ✓ The clock gives *T*; the evaluator judges the condition without knowing "today" |
| 5 | Clinic | A critical lab result sent to the doctor on duty | ✓ Content and recipient computed by the evaluator; the content filtered by C12 by the recipient's read rules (D-80, case 3) |
| 6 | Studio | The quality rule "every setting has sensible bounds" (D-79) | ✓ Computed over the meta view. *Found:* **a second source** — facts about modules come from the graph, not from the kernel |
| 7 | School | A teacher's agent asks the average grade per class, with no formula in any module | ✓ With discipline 8: the teacher may read only the grades of their own class, so the averages of other classes are refused, not summarised |
| 8 | Insurance | A policy's cap read by every claim, at scale | ✓ In principle: the cap kept ready and updated per claim. The numbers in the joint session |

### The questions that can be asked

*(D-101)* Root question: **what can be asked of the evaluator, and how does every question stay deterministic?**

**From the standard.** The standard knows one form of question: a property of one entity, at (*T*, *R*), with parameters if any (`form/06` §2.3; `form/08` §2.1). Lists, reports, and free questions are not questions there — collecting entities exists only inside a rule (`all`, `group`, `form/06` §2.5). So they **extend** the standard. A rule never reads facts as of another *R* (CALC-16), so "what we knew last month" and "what we know now" cannot be compared in one formula.

1. **One form of question:** **a formula + the points of asking + the asker.**

| Part | Content |
|---|---|
| **Formula** | In the standard's language. The smallest is "property *P* of entity *E*"; a list or a report is a formula whose result is a collection — rows per entity or per group |
| **Point of asking** | *T*, *R*, the module set, which kernel (main, scenario, test, example; D-40), and parameters; for the write gate only, "plus this action being checked" (*sharpened by D-104*) |
| **Asker** | For the read gate (C12) |

Ordinary questions and free questions run on the same machinery; they differ only in whether the formula reads values that exist or also computes something new.

2. **One question may be asked at several points at once** — two *R*, the rules of then and of today, the main kernel and a scenario. Each point is computed on its own; the evaluator shows the results side by side, with their difference. *Added by D-108:* a scenario is compared with the main kernel at the same position of the main kernel. The formula itself **never reads two *R*** (CALC-16 kept), yet comparison is possible.

3. **The kinds of question, in that one form:**

| Kind | How | Note |
|---|---|---|
| One value | The smallest formula | Exactly as the standard |
| Lists and reports | A formula whose result is a collection | The answer is **a table**: rows, columns, and every cell may be empty or not computable with its own reason. The bridge between the prototypes' tables and the standard's values per entity |
| History over a range | Recorded properties: `history`; computed values: `split` and `at` (`form/06` §2.7) | For example, stock per day in October |
| A future *T* | *T* after *R* | The answer is marked **"based on the plans and promises recorded, not a forecast"** |
| Inside a scenario | The point of asking names a scenario kernel | A scenario has its own installations; a draft only there (D-40, D-57) |
| Comparison | One formula, several points | Last month and now; old rules and new; the real kernel and a scenario |
| Free question | A formula composed for the question | Point 6 |

***R* is never later than the latest knowledge**: nothing can be known that is not yet recorded. *T* is free, past or future. *Sharpened by D-108:* an *R* given as a clock time is resolved to the position of the last action recorded at or before it, so an *R* after the last action but not after the present asks the latest knowledge, as the standard requires; **only an *R* after the present is refused**, as a malformed question. An example kernel has no present, so there no *R* is refused.

4. **The module set for a question about the past.** Installing is a cut in the kernel's order (D-23), so **at every *R* there is exactly one module set**, the set installed as known at *R* (decides the proposal of D-63, decision 6) — *D-186:* for its values; its rights are judged by the read rules installed now ([C12](c12-read-gate.md#closing)):

| What is wanted | How it is asked |
|---|---|
| The past as understood today (normal reports) | *R* = now; today's rules follow by themselves |
| Exactly what was computed then (audit) | *R* = then; the rules of then follow by themselves |
| The knowledge of then with today's rules (a restatement) | *R* = then, with the choice **"with today's rules"**, always marked |
| A draft on real data (a preview) | A chosen module set, always marked "preview" (*widened by D-105*) |

These are the first design's two ways of computing again (`../../../archived/01-ARSITEKTUR.md` §5.5), with no added mechanism. **Guideline for module authors:** a rule that changes by law from a date is written as **a dated rule** ("11% before 1 January, 12% from it"), never only as a changed value in a new version — otherwise a question about December asked in February is computed with the new rate (the guideline in [the boundary with the kernel](c2-model-store/01-concept.md#the-boundary-with-the-kernel), now with its reason).

5. **What a question may read.** **Every value a formula reads must be readable by the asker, values used to filter included; a computed property of a module counts as one value, under its own read rule.** So "a summary open while its details are closed" (D-25) holds where the module's owner made the summary a computed property; a free question cannot make a new summary over closed details; and filtering is reading ("employees with a salary above 20 million" reveals salaries even if they are not shown). Enforced by C12, before computing (D-100) — *sharpened by D-107:* and, before anything is released, on what was really read, per cell.

6. **Free questions — five conditions:**

| # | Condition | Detail |
|---|---|---|
| 1 | A formula tree in the standard's closed language — no SQL, no code, no text run as a formula ([discipline 3 of the graph](c2-model-store/01-concept.md#disciplines)) | May name intermediate results (`let`); **may not** use the operations of constraints (`before_action`, `this_action`; `form/06` §2.5) |
| 2 | Reads only the content of the module set at its point of asking | A helper of a calculation library only if that library is in the set (as CALC-17). *Sharpened by D-202:* read as if it used every module of the set, since an agent cannot write `uses`; the calculation library is in every set from birth (D-86) |
| 3 | *T* and *R* stated; "now" fixed at the moment of asking | |
| 4 | Checked by the same compiler: value types, units, direction | A name not in the set → the answer **"not in the model"**. *Sharpened by D-202:* any other refusal names the rule and the name at fault, in words an agent can act on, so it corrects the formula and asks again ([C6](c6-doors-in.md#the-form-of-the-model-for-agents)) |
| 5 | The answer names its formula and its points of asking | So that it can be asked again exactly |

**The evaluator cannot tell the five kinds of question of D-100 apart:** it sees only formulas. Outside knowledge (kind 4) and estimates (kind 5) are recognised by the agent, at the level of language; the evaluator's one signal is "this formula names something not in the model". This keeps the evaluator small. *D-205:* the evaluator also **counts the shapes of free questions per period** — a formula with every fixed value taken out — for the door "repeated questions"; not facts, no personal values ([C6](c6-doors-in.md#the-learning-loop)).

7. **Two sources in one formula.** A formula may read facts in the kernel and facts about modules through the meta view (D-73) together; the meta view's entities are read like any entities, and its module set follows *R*. For example, the prototype's health report: "properties with facts in the kernel that no rule in the set reads" (`PoC/DESIGN_NOTES.md` §8.4). *Made possible by D-203:* a formula cannot count the facts of a property known only as a meta entity, so the meta view of an installed set carries, per property, how many entities hold a value and when one was last recorded, at the question's *R*, as far as the asker may see ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)).

**Tested on eight cases** (4 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental (conformance 03) | The total due of one rental | ✓ The smallest formula, as the standard |
| 2 | Finance (conformance 01) | Balances of all accounts at month end, as known at the close and as known now | ✓ A list at two points, with the difference; the formula reads one *R* |
| 3 | Tax | An invoice of 3 January read today, and as known when it was sent ([kernel–graph paper test](../../appendix/kernel-graph-paper-test.md), case 3) | ✓ The set follows *R*. *Found:* a rule set by law must be dated (point 4) |
| 4 | Inventory (conformance 02) | Stock per warehouse per day in October | ✓ The range split per day. Heavy → part G |
| 5 | Clinic (conformance 07) | "Patients with no follow-up in 30 days", as a free question | ✓ A doctor may; the receptionist is refused, since **the filter reads personal data** (point 5) |
| 6 | Subscription (conformance 05) | Subscription revenue next month; and "who will stop" | ✓ The first: a future *T*, marked "based on what is recorded". The second: an estimate, not computed |
| 7 | Studio | Properties with facts that no rule reads | ✓ Two sources in one formula |
| 8 | Scenario | "If prices rise 10%", compared with reality | ✓ One formula, two points: the main kernel and a scenario |

### Honest answers

*(D-102)* Root question: **when is an answer honest?** When it claims no more than it knows, and its reader can judge it.

**From the standard.** Every expression gives a value, empty, or not computable with a reason kind from a closed list, a description, and its location — rule, entity, and *T*; not computable never silently becomes 0 or empty, and it spreads (`form/06` §2.9). A computed value names the computed property and entity, parameters, *T* and *R*, the module set, the result, and a trace that can be shown on request (`form/06` §2.14, CALC-44). A value kept to speed up reading names the last fact taken into account, and its reader must be able to know whether it is current (`form/06` §2.15). Whether a limit on resources is needed that is the same in every implementation is open (`form/06` §8, question 6).

1. **The parts of an answer:** the standard's parts, **plus three:**

| Added | Why |
|---|---|
| ***R* named as an exact position in the kernel's order**, not a clock time | Two facts may be recorded in the same second; with a position the answer can be asked again exactly |
| **The formula, for a free question** | It has no property name; its formula is its identity (D-101, point 6, condition 5) |
| **Marks:** "not a forecast" for a future *T* (D-101), "with today's rules" for a restatement (D-101), and "from a kept result" (point 5); *added by D-108:* **"what-if"** for an answer from a scenario kernel, and **"rests on estimates"** when a value read an estimated fact (`form/06` §2.1) | The reader sees what kind of answer it is |

A table has **one head** — *T*, *R*, the module set, and *(added by D-108)* the kernel — shared by every cell; **each cell has its own result**.

2. **Four outcomes, not three:**

| Outcome | A result of the formula? | Kept, or used as a value? |
|---|---|---|
| A value | Yes | Yes |
| Empty | Yes | Yes |
| Not computable, with its reason kind and location | Yes | Yes — always the same |
| **Not answered** — refused by a read rule, or too costly for the evaluator | **No** | **Never** |

"Not answered" **extends** the standard: a failure that is not a property of the facts never passes for a result. Were a refusal for cost reported as not computable, the result would differ from one machine to another, against discipline 4 of D-100. **A refusal is never shown as empty or 0**; whether an unreadable row is marked or left out of a list is C12's.

3. **New reason kinds from the extensions of the language** (D-73). Both are deterministic, so both are results — not computable:

| Extension | New reason kind |
|---|---|
| Level 4, bounded iteration (IRR, solving an instalment) | **Limit of steps reached** — the condition still not met after the written limit |
| Roots, exponent, logarithm, trigonometry; text operations | **Outside the domain of the function** — the logarithm of 0, the root of a negative number, cutting text beyond its length |

4. **Limits on cost — two kinds:**

| Limit | Its nature | Outcome |
|---|---|---|
| **Written in the formula** (the limit of steps of level 4) | Part of the meaning | Not computable, "limit of steps reached" |
| **The evaluator's own** | Not part of the meaning | Not answered, "too costly". **Measured in counts of work** — facts read, members gone through — never in seconds, so the same question on the same facts is always refused in the same way |

**The evaluator's own limit applies only to free questions and to reports asked ad hoc.** **Frozen rules that judge or act are never cut** — otherwise the write gate would reject an action because the machine is slow, not because of a rule. Their cost is a matter of speed (part G): the standard already allows computing only where a value changes (CALC-19), as for a daily constraint on a rental of one hundred years (`form/06` §8, question 6). If the evaluator still cannot finish a frozen rule, it is **a fault of the system**: the write gate does not take the action up, and never reports it as a rejection by the rule ([C4](c4-write-gate.md#rejections-answers-and-doors), D-102). **The answer to the standard's question:** a limit the same in every implementation is not needed for meaning, provided no limit ever becomes a value.

5. **How fresh an answer is — two axes:**

| Axis | Rule |
|---|---|
| **New facts** | What judges or acts — the write gate, reactions, read rules — **always reads the latest state**. People and agents may be served a kept result, marked "computed as of position *X*; *n* relevant new facts since" — **relevant** by the dependency index (D-73), not every new fact, or the mark would always show |
| **The module set** | A kept result of another module set **is never served** — prototype 2's stock table that kept showing an old number, silently, after a module swap (`PoC/P2.md` §6.1) |

The default for people and agents: **the latest state when it is cheap; otherwise a kept result, marked**. What is cheap is set in the joint session on storage and speed (D-91). *D-155:* its number, and that of "too costly", set in implementation, in the load test. An answer at an *R* already past is never stale (`form/06` §2.15); the exception is redaction **[provisional]**: a kept result that used a redacted value is discarded.

**The standard's gaps left in the reference calculator** (`../../../uniti-standard/reference/README.md`, Findings): almost all are decided in the standard. What is left belongs elsewhere, or here:

| Left | Belongs to |
|---|---|
| The reports before freezing — a zero with no unit (CALC-55), a comparison of an optional value without `exists` (finding A32) | The compiler (C2) |
| The history of a computed property (`form/06` §8, question 2) | Answered by D-101: `split` and `at` |
| Different rules for child concepts (`form/06` §8, question 5) | The graph (C2) |
| **Limits on cost; the new reason kinds; "not answered"** | **Here**; proposed to the standard ([CF-32](../../standard-findings.md)) |

**Tested on seven cases** (4 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance (conformance 01) | September revenue in rupiah, with no exchange rate yet | ✓ Not computable, "not single", with the rule, the entity, and *T* — as the standard |
| 2 | Loans (conformance 06) | An IRR not found within 50 steps | ✓ Not computable, "limit of steps reached"; always the same |
| 3 | Rental (conformance 03) | A daily constraint on a rental of one hundred years | ✓ Never cut; computed only on the days that change |
| 4 | Module swap (conformance 18) | Stock after a module is replaced | ✓ A kept result of the old set is not served |
| 5 | Clinic (conformance 07) | A list of patients, with the diagnosis closed to the asker | ✓ Refused, never empty; how it is shown is C12's |
| 6 | Logistics, an agent | "The average delivery time of every shipment ever", as a free question | ✓ Not answered, "too costly", with a hint to narrow it |
| 7 | Inventory, a dashboard | Stock on the screen | ✓ "Computed as of position *X*; 3 relevant new facts since" |

### Traces and explanations

*(D-103)* Root question: **why is this number what it is** — answered from evidence, never made up.

**From the standard.** A trace is "the facts that formed it"; it does not have to be stored, but must be possible to show on request (`form/06` §2.14, CALC-44). A list of facts does not say how they were combined, so it is not yet an explanation. **From prototype 2:** no second path of computing for explaining a cell; a mismatch must show on the screen, not be hidden (`PoC/DESIGN_NOTES.md` §11).

1. **A trace is a tree that follows the formula:**

| Part | Content |
|---|---|
| Root | The answer, with its points of asking (*T*, *R*, module set) |
| Node | One step of the formula with its value — named intermediate values included; for an `if`, the branch chosen |
| A node for another computed property | Can be opened: its own trace |
| Leaf | A fact with its provenance — who, source, valid time, recorded time, action, position in the order (from the kernel, D-45) — or a value from the content of a module, with its version |

2. **Rebuilt, not stored.** Since the result is always the same at the same points of asking, a trace is made by computing again **along the same path**, with recording turned on. So it costs no storage; the trace of a report sent last month can be made at any time; and **if computing again differs from a kept result, it is a fault of the system, shown** — never hidden. A redacted value shows as "redacted".

3. **Depth in levels:** first the answer and its formula, with the value of each input ("1,350,000 = 3 nights × 450,000"); any node opened on request; **a large collection** shown as its count, its largest contributors, and a list opened page by page. For people and for an agent's context alike.

4. **The formula is always visible.** A trace names its rule exactly — module, version, fingerprint (D-73) — shown in the standard's notation. A formula closed to the reader still shows **that there is a formula**, and from which module and version, marked "closed to you" (D-82). **A free question** is marked "an ad hoc formula, not the organisation's definition"; if its formula is **identical** to a computed property of a module, by fingerprint, the answer says "this equals property *X*". Similar meaning is not judged by the evaluator; that is the agent's.

5. **Five kinds of explanation, from the same machinery:**

| Kind | Example |
|---|---|
| Why this value | The total due of a rental |
| **Why not computable — every part** | "Three items have no price: A, B, C" — every part that failed among those the formula computes; the reason reported stays the first (CALC-52) |
| **Why not** | "Why is visit *V* not in this month's bill?" — the filter's condition computed for *V* alone: it was cancelled |
| **Why it changed** | One question at two points (D-101, point 2) and the difference of their traces — facts added, corrected, or retracted, and a change of module set ("differs from the October report by a correction by Alex on 3 Nov, +500,000") |
| Why rejected | Decided: a rejection carries the place it failed, from the trace (D-78); yes/no questions in part E |

"Why not", "why it changed", and every failing part **extend** the standard; none changes a result.

6. **From a trace to words — three layers:**

| Layer | Who | Rule |
|---|---|---|
| A structured trace | The evaluator | Every node has an address, so it can be cited |
| Labels and text | The graph | Names of properties in the business's language, explanations of rules, messages |
| A narrative | Doors out and agents | **Every number in it comes from the trace and cites its node**; an AI may phrase, never compute (D-32). *Stated by D-108:* for outside agents (D-08) this is a requirement of the agent's test ([§6](../6-implementation.md#open), Q-23), not something the system can enforce |

A mechanical explanation from the trace and the labels is always available and always the same; an AI's narrative is only a view on top of it. **The evaluator stops at the structured trace.**

7. **Filtering** (decided: D-25, D-82): the evaluator computes everything; C12 filters the trace, marking closed parts "exists, but closed to you". The evaluator's part: **every node is tagged with the readable thing it belongs to** (the graph's door 15), so that C12 can cut in the right place. *Not the evaluator's:* a total open while some of its details are open may reveal the rest by subtraction, with or without a trace — for C12 ([§2 Notes](../2-architecture.md#notes)).

**Tested on eight cases** (4 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental (conformance 03) | The total due | ✓ The formula and its inputs; the rate from a dated price fact |
| 2 | Finance, tax (`form/06` §2.16) | Today's number differs from the report already sent | ✓ "Why it changed": one correction, by whom, when |
| 3 | Inventory ([component map paper test](../../appendix/component-map-paper-test.md)) | The head of a warehouse asks the value of stock in Medan; cost prices are closed to that person | ✓ The trace stops at "made from 120 items, cost price closed to you" |
| 4 | Sales ([read rules](c2-model-store/09-read-rules.md#read-rules), case 5) | A private price formula | ✓ The price visible; the formula closed, its module and version named |
| 5 | Invoicing | Three items with no price | ✓ All three named; the reason reported stays the first |
| 6 | Clinic (conformance 07) | A visit not in the bill | ✓ "Why not", by the filter's condition for one member |
| 7 | An agent | "Active customers" as a free question | ✓ Identical to a module's property → named; otherwise marked "ad hoc" |
| 8 | Payroll (conformance 04) | The total of salaries open, the details closed | ⚠️ The trace is safe; inference by subtraction passed to C12 |

### Yes/no questions

*(D-104)* Root question: **what is special about a yes/no question?** Its formula is ordinary — a formula whose result is yes or no. What is special is that **its answer judges or acts**: it rejects an action, sets off a reaction, closes data. A small mistake becomes a wrong deed at once.

**From the standard and earlier decisions.** A constraint is read before and after an action, for the entities and times of `form/06` §2.12 steps 1 – 2, and one not computable or empty is not met (step 5, CALC-39); a reaction is judged "from no to yes" by C5 (D-80); a read rule reads the reader and the time of the question (D-82); "does it still hold" is computed when read, never recorded (D-85); what judges or acts comes only from frozen rules (D-100, discipline 8).

1. **The evaluator always answers honestly; each user maps the answer.** A yes/no formula gives yes, no, empty, or not computable; **the evaluator never turns not computable into no.** The mapping is fixed per user:

| User | Empty or not computable means | Source |
|---|---|---|
| Constraint | Not met, with its reason | The standard (`form/06` §2.12 step 5) |
| Condition of a reaction | Does not fire, **and goes on a list of conditions that cannot be computed** | New |
| Read rule | Closed | New — fails safe |
| "Does it still hold?" | **"Cannot tell"**, never "still holds" | New |
| A limit of a workflow or an advance approval — a fixed formula of the mechanism | **The limit counts as reached**: the action is rejected at the fences, with the reason (*added by D-108*) | New — fails safe |

Without the list, a reorder reaction whose reorder point was never filled **never fires, silently** — the kind of lie of prototype 2's stale table (D-102).

2. **Before and after an action not yet recorded.** A constraint needs the value **after** an action that is not in the kernel yet. **The point of asking may carry "plus this action being checked"** — a layer over the kernel for one action, not a scenario kernel (sharpens D-101, point 1). Used **only by the write gate**, when checking and through the door "check only" ([C4](c4-write-gate.md#rejections-answers-and-doors)); only in this mode may a formula use `before_action` and `this_action` (`form/06` §2.12). Which entities and times are read is decided by the evaluator itself (*changed by D-109*; before, named by C9); the evaluator **may skip** an entity whose result is surely the same before and after (`form/06` §2.12, decision 0047) **only when the dependency index proves it** — how fast, in part G.

3. **"When may this change?"** — a question the evaluator answers for **every formula**: **the earliest *T* at which its result may change, under what is known at *R*.** Sources of a point of change:

| Source | Example |
|---|---|
| *T* compared with a date | "Overdue" changes at the due date + 1 day |
| A fact valid from a future time | A cancellation of a subscription valid from the first of next month |
| The smallest unit used with *T* | Daily interest compared with a threshold: at the earliest, tomorrow |

So **every formula has a bound that can be computed** — at worst "tomorrow" for a formula in days; C5 schedules instead of checking periodically — *changed by D-109:* the evaluator keeps conditions as timelines, and C5 keeps no schedule; a new fact changes a timeline. "**May**" on purpose: the value may turn out the same at that point. Used by the timelines of conditions (D-109), by statuses on a screen ("valid until …"), and by the freshness of kept results (part G). *The claim that every formula has a bound* — the core operations and the extensions of D-73, bounded iteration included — **is proved by D-108** ([Closing](#closing)), on one condition: time has a smallest step — C5's clock gives *T* only on its tick.

4. **Knowledge that arrives late** — a condition found true in the past, such as a payment imported after the reminder was sent — is **one question at two points**: the past *T*, at *R* before and *R* after (D-101, point 2). The evaluator only answers; the policy "late" is the reaction's (D-80).

5. **Only frozen rules, and one bit.** What judges or acts comes only from frozen rules; drafts only in a preview (part F). A free yes/no question about a hidden value — searching by halves, "above 10 million? above 5?" — is refused, since its formula reads a closed value (D-101, point 5; in two layers, D-107); "check only" is a door for people only (D-98). What is left is the one bit of a rejection, stated openly at the write gate.

**Tested on nine cases** (4 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental (conformance 03) | Two cashiers rent out the last tent | ✓ The second action checked with "plus this action" over the first, and rejected; the failing day in the trace (D-103) |
| 2 | Inventory (conformance 02) | A receipt of last month corrected; a later sale now makes stock negative | ✓ The later valid times read again; other entities skipped only when proved the same |
| 3 | Finance | Staged dunning | ✓ "May change" at the due date + 1, then + 15; a payment on day 14 changes the condition's timeline, and day 15 is gone (*D-109*) |
| 4 | Inventory | A reorder point never filled | ✓ The reaction does not fire, **and is on the list** |
| 5 | HR | "A manager sees the salaries of their team"; an employee with no department yet | ✓ Closed |
| 6 | Purchasing | A proposal two days old; its price list since removed | ✓ "Cannot tell", not "still holds" |
| 7 | Subscription (conformance 05) | A cancellation valid from next month already recorded | ✓ The point of change is that fact's valid time |
| 8 | Loans (conformance 06) | Running interest passing a threshold | ✓ The bound is "tomorrow", from the unit of days |
| 9 | Billing | A payment imported after the reminder | ✓ Two *R* at a past *T*; the policy is the reaction's |

### Anticipating and testing

*(D-105)* Root question: **how can consequences be seen before they are real** — of time passing, of assumptions, of a change of rules — **with nothing leaking into the real record?** One machine; only the point of asking differs. No result of anticipating judges or acts (D-100, discipline 8).

1. **Four kinds of anticipating, in one form:**

| Kind | What changes in the point of asking | Status |
|---|---|---|
| A future *T* | *T* | Decided by D-101: marked "not a forecast" |
| What-if | The kernel: a scenario layer holding facts of assumption | The mechanism exists (D-40) |
| **A preview of a draft rule** | The module set: a chosen set holding a draft, on real facts | Point 2 |
| **The impact of a change** | Two module sets: the one installed and the next | Point 3 |

**Forecasts:** an AI guesses the inputs — a sales forecast — as **estimated facts** in a scenario, with an actor and an approver (`form/06` §2.1); the evaluator computes their consequences exactly, such as the cash needed. *Anticipate* works **without an AI owning a number** (D-32).

2. **A preview of a draft on real data** — prototype 2's most important property: real numbers change while a rule is typed; "a graph is not verified by reading it, but by running it" (`PoC/DESIGN_NOTES.md` §8.3). **The point of asking may name "a chosen module set"** holding drafts, and the answer is marked **"preview"**. **No scenario kernel is needed**, since no fact is added — fast enough for a loop while typing. *Widens D-101, point 4* — one module set per *R* — with a marked exception, like "with today's rules". *Added by D-108:* **a draft with holes** is previewed where the compiler accepts it; a value whose formula has a hole is "not answered", naming the hole (the graph's door 44).

| Fence | Why |
|---|---|
| Only answers; never judges or acts | Only frozen rules do (D-100) |
| **Read rules always from the installed set, never from the draft** | Otherwise a draft could open salaries |
| The draft's formula reads only what the asker may read | As for free questions (D-101, point 5) |
| The evaluator's own limit on cost applies | As for reports asked ad hoc (D-102) |
| A draft that needs new facts (a new property) → a scenario | Facts with drafts only in scenario and example kernels (D-57) |

3. **The impact of a change on real data.** The graph compares two sets statically — which rules changed (the graph's door d, D-65). The evaluator adds **the numbers**: the same questions at two sets, *R* now and *T* the valid time planned for the installation (*added by D-108*) — for the computed properties the change reaches (by the dependency index), how many entities differ and the largest differences; constraints that would **newly** fail; conditions of reactions that would change from no to yes, for information only, since installing fires none (D-23) — *D-189, D-193:* except a reaction added or changed with `fire_existing`, whose count C10 shows. It is heavy, so it runs **in the background, in the preparation phase of installing** (D-23), with the behaviour-change report of C10. Its result is **complete, or openly partial** ("covers 30,000 of 50,000 entities") — never partial silently.

4. **Running examples.** Each example runs in its own example kernel with exactly its module's set (D-40, D-88). The evaluator computes **and compares** with the expected result, by the standard's rules of equality (`form/08` §2.4: unordered collections, reason kinds) — it knows what equal means; the freeze gate (C10) decides. The same machinery runs an organisation's examples as acceptance tests before installing (D-77), and **the standard's conformance cases as the evaluator's own tests** (D-13). *Sharpened by D-108:* an example of the kinds accept and reject is an action: C10 submits it through C4 in the example kernel, and the evaluator compares the outcome with the expected one (PROOF-32). **The evaluator never calls C4.**

5. **An agent testing its proposals.** An agent may preview, run examples, make scenarios, and see the impact. **A run is evidence, not proof:** expected results written by an agent stay proposals until a person agrees (D-77). *Hole found:* an agent could try actions in a scenario — "buy 10 million: rejected? 5 million?" — and since the constraints there read real facts, the search by halves that closed "check only" to agents (D-98) would open again. **So an agent's attempts in a scenario leave rejection records the person responsible for it can see, and count against the rate limits of the agent's doors, together with real attempts** (C6; [C4](c4-write-gate.md#agents-and-workflows-at-the-gate), D-95 point 3) — never against the limits of its workflow, which count only actions recorded in the main kernel. **A scenario is never a cheaper door than the real one.**

**Tested on nine cases** (5 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental | "If prices rise 10%" | ✓ A scenario layer with facts of assumption, compared with reality |
| 2 | Subscription (conformance 05) | Revenue next month | ✓ A future *T*, marked |
| 3 | Outside calculation (conformance 13) | A sales forecast | ✓ An AI's estimated facts in a scenario; the cash needed computed exactly |
| 4 | Studio | An author types a new discount rule | ✓ The numbers of real invoices shown at once, marked "preview" |
| 5 | Payroll | An agent drafts a rule that reads salaries closed to it | ✓ Refused before computing |
| 6 | Tax | A new version with a 12% rate | ✓ Impact: how many invoices change and by how much, constraints newly failing; the organisation's examples run |
| 7 | Module swap (conformance 18) | A new inventory module | ✓ Impact: stock values that differ, per item |
| 8 | Sales, an agent | Searching a credit limit through a scenario | ✓ Recorded, seen by the person responsible, counted against the rate limits of its doors |
| 9 | The standard | The conformance cases | ✓ Run in example kernels, compared by the standard's rules of equality |

### What is kept ready

*(D-106)* Root question: **how to answer fast without ever answering differently** from computing from the facts? The shape only; numbers, where values are stored, and technology go to the joint session on storage and speed (D-91). *Answered there:* the evaluator a long-lived process per organisation, its kept values in memory with a limit, on disk past it (D-150), with snapshots for sleep and recovery (D-155).

**From the standard.** A kept value may be discarded and rebuilt at any time; if it differs from a calculation from the facts, the facts win (CALC-46); it names the last fact taken into account (CALC-45); any way of computing is allowed if the result is exactly the same (CALC-19). **Lessons:** prototype 1 was fast but fragile, on hints to the database's planner; prototype 2's stale table was silent (`PoC/P2.md` §6.1); the reactions paper test found that the cost is **one evaluation**, not the number of reactions — a dependency index plus step-by-step updates ([paper test](../../appendix/reactions-paper-test.md) §4).

1. **What is kept:**

| Kind | Example |
|---|---|
| A value per entity, for the latest knowledge | A balance, a credit exposure, the cap of claims per policy |
| **A timeline** — a value as a function of *T*, kept only at its points of change | Stock per day, availability of a tent per day |
| Intermediate summaries used again | Totals per account per month |
| **Timelines of the conditions of reactions**, per entity (*changed by D-109*, which replaced the schedule of "when may this change") | "INV-7 is overdue": no until 31 Oct, yes from 1 Nov |
| The dependencies of the data: which kept value read which facts (*D-109*; the dependencies of the model are the graph's, D-73) | The exposure of a customer, and the invoices it read |

**Only for the latest *R*:** a past *R* is never stale (`form/06` §2.15), so questions about the past are computed from the facts, or kept at closes if often asked. **Kept before filtering:** filtering per reader happens on the way out, since a result filtered for one reader is never used for another (D-25). **A timeline solves "*T* keeps moving":** a value is updated only at its points of change, not every day.

**Who chooses what is kept** — keeping changes no result, so it is not meaning:

| Source | Role |
|---|---|
| Values read by what judges or acts — constraints, reactions, read rules | **Always kept** |
| A hint from the module's author ("often used") | Advice |
| A log of use (the first design, `../../../archived/02-KERNEL-DAN-KOMPONEN.md` §5) | The system chooses |
| *D-198:* A named reading marked "work list" | **A ready list, always kept** ([C6](c6-doors-in.md#reading-out)) |
| The organisation | May pin — *D-198:* administrators, from a person's own door |

2. **Updated per action.** The gate records an action at position *N*; the evaluator reads it from the kernel's stream (*changed by D-109*; before, C9 named what it touches); the dependencies find the kept values that read it; each is updated **by adding a difference** where its operation allows (sum, count), or **computed again from the facts** (a minimum after a fact is retracted). A backdated correction updates a timeline from its *T* on.

**The guarantee for what judges:** the write gate **never uses a kept value behind the latest position**. Values read by constraints are updated in order; if one has not caught up, the gate computes from the facts ([C4](c4-write-gate.md#checking-one-action)). For people and agents, the rules of freshness hold (D-102).

**A change of module set:** the values for the next set are **built in the background during the preparation of installing** — with the machinery of the impact report (D-105) — so at the cut they are ready and the old ones are discarded. **Redaction:** a kept value that used a redacted value is discarded (`form/06` §2.15).

3. **Proof that a kept value equals a calculation from the facts — four layers:**

| Layer | Content |
|---|---|
| One path | The rules for adding a difference come from the meaning of the operation itself, never written by hand per property |
| Checks at random, in the background | Some kept values computed again from the facts; a difference is **a fault of the system, shown**, and the value discarded and rebuilt (as D-103) |
| A double run | **The standard's conformance cases run twice**, with and without kept values, and must give identical results; plus random sequences of actions comparing step-by-step updates with a calculation from the start |
| Always discardable | Rebuilding from the facts is always possible |

4. **Not kept:** **free questions** only for a while, keyed by the fingerprint of the formula and the points of asking — safe, since the result is always the same; one asked again and again becomes material for a formula proposed in a module, through the learning loop (Q-26). **Kept values are not facts**, so they are not exported as facts.

5. **What projections are for, and how the source is chosen** *(D-118, from the joint session's part S2, 10 Nov 2026)*:

| Point | Content |
|---|---|
| Purpose | **Speed for the write gate, for reactions, and for readers, without ever changing an answer.** Without them, the cost of an answer grows with the length of history; with them, with the number of changes — the only way to meet the rules of growth ([§6](../6-implementation.md#targets-and-failure-criteria)). Simplicity for people and agents does not come from projections, which add complexity inside: it comes from **one way of asking**, through doors generated from the graph |
| Two kinds of derived storage, kept apart in terms | **Facts rearranged** — the per-entity index and the two-range cards ([C1, result of S2](c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure)): the same facts in another order, no module needed, the kernel's, valid across module versions. **Projections** — kept values, timelines, summaries: results of formulas, the evaluator's, bound to the module set. "Projection" in this specification means only the second |
| Not truth | Nothing writes into a projection. A stock count that differs is recorded as an action (an adjustment), and the projection follows |
| Who uses which | Projections serve **the present**: writing, everyday screens, reactions. Cards serve **the past and large questions**: reports, audits, agents' free questions. The per-entity index serves **one item in detail**: traces, history, every calculation from the facts |
| Required or optional | Required: values read by constraints, reactions, and read rules, and the timelines of conditions (point 1); the per-entity index; the cards for large organisations. Optional, chosen as in point 1: values for screens, summaries; *added by D-119:* **ready lists** for work lists named in a module — the entities that meet the list's condition now, with the values it sorts by, kept by the same mechanism as the timelines of conditions ([C1, reading needs added after S2](c1-kernel/README.md#reading-needs-added-after-s2)). Operational: snapshots |
| Choosing the source | **The evaluator chooses**; the reader never does (main path 2 in [§2](../2-architecture.md#main-paths)). Three checks: is there a projection for this value in the module set in force; is the question about the latest *R* (point 1); is it fresh enough for the asker — exact for the write gate, marked for people and agents (D-102); *added by D-119:* a reader may ask **"at least as of position *N*"** — the position the answer to its own write carried — and the evaluator waits until its source reaches *N*, or chooses another source. Otherwise it computes from the facts. Matching is **by the name of a value in the graph**, not by analysing a query, so it is simple; free questions are the hard case — parts from projections, the rest computed, "not answered, too costly" beyond the limit |
| What a screen gets | The evaluator's answer with its position; it does not know the source, and one screen may mix projections, timelines, facts, and traces. Nothing reads the kernel directly: every reading goes through the doors and the read gate (D-110) |
| The test | **With all derived storage dropped, every answer stays the same — only slower.** Widens the double run of point 3 from kept values to all derived storage, in the session's tests |

6. **Kept values in little memory** *(D-150, from step 6 of the joint session)*: kept values have **a limit of memory**; past it they are **kept on disk as derived storage** and read back, not built again from the facts. Why: at 15 million actions in 2.5 GB — the data about ten times the memory, as at the insurer — writing one after another fell to 42 actions a second (failure line about 55), and building kept values again took 42% of the time of writing (16 – 18% at Nusantara's volume in 16 GB, where writing met its target, thin). The cause is kept values dropped from memory and built again, not the order of writing. Tested in implementation; at the insurer's scale **an open risk** (D-124), measured in the load test of the whole system ([§6](../6-implementation.md#testing), stage 3).

**Tested on eight cases** (5 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory (conformance 02) | Stock per item per warehouse | ✓ A timeline; a sale adds a difference; a correction of last month's receipt updates from *T* on |
| 2 | Insurance (paper test A, F12) | The cap of claims per policy, read by every claim | ✓ Kept per policy, since a constraint reads it; each claim adds a difference |
| 3 | Sales ([reactions paper test](../../appendix/reactions-paper-test.md) §4) | Credit exposure, 6,000 actions a day | ✓ Step by step; the gate never reads a value behind |
| 4 | Rental (conformance 03) | Availability per day | ✓ A timeline per tent; one booking updates one range |
| 5 | Finance (conformance 01) | Balances for the month-end report | ✓ A past *R* is not stale; from the facts, or kept at the close |
| 6 | Billing | The status "overdue" | ✓ A timeline of the status, changing at the due date + 1; no daily sweep (no schedule apart since D-109) |
| 7 | Installing | A new version | ✓ The next set's values built during preparation; the old discarded at the cut |
| 8 | A fault | A wrong update of a minimum after a retraction | ✓ Caught by a check at random, shown, rebuilt |

### The evaluator's doors

*(D-107)* Root question: **who asks the evaluator what, and how often?** As the kernel's doors (D-48) and the graph's (D-65, D-90): logical, each with its callers and its load (D-49).

1. **Two groups of callers.** The rules decided in parts C, E, and G split exactly along them:

| | **From outside** — people and agents | **From inside** — frozen rules and mechanisms |
|---|---|---|
| Formulas | Ordinary readings, reports asked ad hoc, free questions, drafts in a preview | Only frozen rules and the fixed formulas of mechanisms (D-100) |
| Limit on cost | Applies: "not answered, too costly" (D-102) | Never cut (D-102) |
| Freshness | A kept result may be served, marked (D-102) | What judges — constraints, conditions of reactions, read rules, "does it still hold" — always reads the latest state. **The content of an outgoing message is computed at the position of the decision to send it**, so that it can be produced again exactly (D-22; found in case 7) |

*Sharpened by D-110:* the content of an outgoing message and "does it still hold" are asked by C12, since they go out to a reader; they are still computed as the inside group computes — frozen, never cut — and released by C12 like any meaning out.
| Reading rights | Checked in two layers (point 3) | Everything computed; the output filtered on its way out (D-25) |

2. **The read gate wraps the evaluator.** For outside askers every door that answers — 1, 2, and 5 and 6 when people or agents ask — is called **only by C12**; the doors in (C6) never call them directly, and reach only door 10, for managing. As the write gate is the one path for facts in, the read gate is the one path for meaning out — *widened by D-110* to every reader: the recipients of messages, outside systems, and the organisation for an export too ([§2, Main paths](../2-architecture.md#main-paths)); nothing computed for a reader outside leaves except through C12. The rule is stated in the components' manifests, so that the checker in CI can enforce it ([§2, Component declarations](../2-architecture.md#component-declarations)), and does not rest on discipline alone. Components inside call the evaluator directly. **The graph and the kernel never call it**: quality rules over the meta view are computed at the call of C10, otherwise the graph and the evaluator would each depend on the other.

3. **Reading rights in two layers** — *sharpens discipline 8 of D-100 and point 5 of D-101.* "Judged before computing" alone cannot decide a read rule that depends on the entity: a teacher who may read only the grades of their own class asks the average grade per class, and before computing it is not known which classes the formula will touch.

| Layer | When | Who | What |
|---|---|---|---|
| 1 | Before computing | The compiler names what a formula **may** read (the graph's door 44); C12 judges | Refused at once if something it reads is wholly closed to the asker — *D-186:* something it **uses** to compute, filter, or sort; a value only shown is "closed to you" per cell ([C12](c12-read-gate.md#closing)) |
| 2 | After computing, **before anything is released** | The evaluator reports, **per cell**, the readable things it **really** read — from the tags of its trace (D-103, point 7); C12 judges | A cell that read something closed is "not answered" (D-102); the others are answered. *Sharpened by D-183:* a value closed on an entity that is there; an entity not there for the asker is left out of what a question ranges over, and every answer states its scope ([C12](c12-read-gate.md#what-is-released-and-how)) |

- **What was read stops at a computed property of a module**, which counts as one value under its own read rule (D-101, point 5); otherwise the read gate would refuse a summary the module's owner opened on purpose, such as a student's rank (found in case 2).
- **A free question identical to a computed property of a module**, by fingerprint (D-103, point 4), is judged by that property's read rule. Similar meaning is not enough (found in case 8). *D-186:* it is that property, computed over all, its scope stated as the whole organisation ([C12](c12-read-gate.md#closing)).
- **Not the way of row-level security in databases**, which leaves closed rows out silently: an average over part of the rows, unmarked, would break honest answers (D-102).

4. **Ten doors at first** (*D-109:* door 9 withdrawn, doors 11 and 12 added; *D-208:* door 13 added — twelve in use):

| # | Door | Callers | In → out | Load (assumed, Nusantara) |
|---|---|---|---|---|
| | ***From outside*** | | | |
| 1 | **Ask** | C12 only | A formula, one or several points of asking (D-101), the asker → a value or a table, with its head, marks, and freshness (D-102); for C12 alone, per cell, the readable things read (point 3) | **Unknown** (point 5). From very light — a number on a screen, kept — to heavy — a large report. **A person waits** |
| 2 | **Trace and explanation** | C12 only | An answer, a kind of explanation, a depth (D-103) → a tree, every node tagged with its readable thing | Rare, on request; costs about as much as computing the question again. A person waits |
| | ***From inside*** | | | |
| 3 | **Check constraints, plus this action** | C4 only, "check only" included (D-98) | An action not yet recorded and position *N*; the evaluator decides the entities and times to read (*changed by D-109*) → per constraint: met or not, its reason, the place it failed (D-78); and **the read set** (D-97): entities and times, **the collections gone through with their condition** ("every rental whose item is this tent"), and conditions with their outcome ("stock ≥ 0: yes"). Never a kept value behind *N* (D-106) | Once per action: about 6,000 a day — about 0.2 a second over a working day of ten hours, peaks about 2, migration 40; the insurer about 15, peaks about 150. **The writer waits** |
| 4 | **Compute a frozen rule** | C4 (the totals of limits); C5 (the totals before waking an agent; no longer conditions of reactions, D-109, nor "does it still hold", D-110); C12 (conditions of read rules; *since D-110* the content and the recipient of a message, and "does it still hold" when a proposal is read — before, C11 and C5); C10 (quality rules over the meta view of a draft) | A frozen formula, its entity and parameters, a point of asking → the honest answer (D-104), which each caller maps | **The most frequent**: the conditions of read rules for every answer, more with layer 2. Each call light, from kept values. *Since D-109* the about 60,000 conditions of reactions a day ([reactions paper test](../../appendix/reactions-paper-test.md) §4) are updates of timelines inside, not calls |
| 5 | **When may this change** | The evaluator itself, for kept values and timelines; people and agents through C12 ("valid until …"); no longer C5 (D-109) | A formula, an entity, *R* → the earliest *T* at which its result may change (D-104) | Light; mostly inside the evaluator |
| | ***Modules*** | | | |
| 6 | **Run examples** | C10 (the freeze gate; an organisation's acceptance tests); the Studio and agents through C12 | Compute examples → their results; accept and reject examples → the outcome C4 gave; each equal or not to the expected result by the standard's rules of equality (D-105, D-108) | At every freeze; small each, but many |
| 7 | **The impact of a change** | C10 | The installed set and the next → the numbers of the impact (D-105), complete or openly partial | At every installation; **the heaviest single job** — the insurer's 3 million policies, at two sets |
| 8 | **Prepare the next set** | C10 | The next set → its kept values built (D-106); at the cut the old ones discarded | At every installation; heavy |
| | ***Upkeep*** | | | |
| ~~9~~ | ~~**News of a change**~~ | *Withdrawn by D-109:* the evaluator follows the kernel's stream itself, redactions included; the number is not reused | | |
| 10 | **Manage kept values** | The organisation, pinning (through the doors in; a request to manage, which answers no question); operator procedures | Pin, discard, rebuild; **a bulk mode** (point 5) → a status | Very rare |
| | ***Changes*** *(added by D-109)* | | | |
| 11 | **Still valid?** | C4 only | A read set returned by door 3, a range of positions → still valid, or check again; reads the actions in the range from the kernel, never waits for kept values ([knowing what changed](#knowing-what-changed), point 4) | Only when other actions entered between the check and storing; light. **The writer waits** |
| 12 | **Changes of conditions** | C5 only | How far C5 has run (a position and a tick), its present tick → the changes of the timelines of conditions, in order, one entry per action and per tick, each with its cause ([knowing what changed](#knowing-what-changed), point 6). *Added by D-189:* which entities are yes at the start of a period, for once per key and period ([C5](c5-reactions-and-clock.md#deciding-what-fires)) | At every tick; light, from the timelines |
| 13 | **Decisions to send** *(added by D-208)* | C11 only | How far the doors out have run (a position) → the decisions to send recorded since, and those before still with no result — each with its mapping or workflow, the entity it is about, and its position; never their content, which C12 asks for (D-110) ([C11](c11-doors-out.md#concept-and-boundaries), point 2) | As often as decisions to send are recorded; light, a ready list of decisions minus results. Must keep the doors out within 5 seconds behind (D-115) |
| 14 | **Acts of identity** *(added by D-344)* | C7 only | How far identity has run (a position) → the actions of identity's own kinds recorded since, in order, each with its position ([C7](c7-identity.md#concept-and-boundaries), discipline 1) | Rare; light. After a crash, identity catches up from its position |

Not a door of the evaluator: an agent's attempts in a scenario go through C4 (D-105).

5. **What the load shows** (assumptions from the reference loads, [§6](../6-implementation.md#testing); measured in the joint session on storage and speed, D-91):

| Point | Rule |
|---|---|
| **The speed felt** | Decided by two doors: 3 (the writer waits) and 1 (a person waits). The others may be slower, provided they never fall behind |
| **Following the stream guards door 3** (door 9 until D-109) | It must keep up with the pace of writing, peaks and migration included; otherwise the write gate computes from the facts (D-106) and the writer waits longer; reactions wait too |
| **Doors 7 and 8 in one pass** | The impact needs the next set's values anyway. **During the preparation, following the stream updates both sets** (door 9 until D-109), the installed and the next; otherwise the next set's values are behind at the cut, and writing slows after every installation (found in case 3) |
| **The impact report is filtered** | It holds real numbers, so the report shown to the person installing passes C12 by that person's read rules |
| **A bulk mode for migration** | Values read by constraints are still updated per action; the others are built at the end (the duty "a bulk mode" in [§2, Components](../2-architecture.md#components); found in case 5) |
| **Questions a day** | Set by D-114 in the [reference loads](../6-implementation.md#reference-loads): for the insurer about 3 million reads a day at the base, about 10 million at the stress, agents included; the cost of layer 2 has its failure criterion (D-115, [§6](../6-implementation.md#targets-and-failure-criteria), criterion 6) |

6. **Handed to others:** the list of conditions of reactions that cannot be computed (D-104) is kept by C5 — *changed by D-109:* kept by the evaluator, as a reading of the timelines of conditions; the evaluator reports **a fault of the system** — a kept value that differs from computing again (D-103, D-106), a frozen rule it cannot finish (D-102) — and who receives it belongs to §4, observability.

**Tested on eight cases** (5 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental (conformance 21) | Alex and Sam rent out the last tent at the same moment | ✓ Both checked through door 3; Alex stored first; Sam's read set touched, checked again, rejected — as the conformance result. *Found:* Alex's rental is a new member, not an entity Sam read, so the read set names **the collections gone through with their condition** |
| 2 | School (conformance 08) | A teacher who may read only their own class asks the average grade per class | ✓ Layer 1 passes; layer 2 makes the other classes "not answered". *Found:* what was read stops at a computed property of a module, such as a rank opened to the student |
| 3 | Depreciation (conformance 15, U3) | A new version changes where the remainder goes | ✓ Door 6: the old example fails and is marked replaced; doors 7 and 8 in one pass; the impact filtered for the person installing. *Found:* door 9 (since D-109, following the stream) updates both sets during the preparation |
| 4 | Inventory (conformance 14) | A receipt corrected back to 9 October while a sale of 10 October is checked | ✓ As decided; backdated corrections are heavy on door 3 and on following the stream (door 9 until D-109), already in the load map ([C4](c4-write-gate.md#order-and-actions-at-the-same-time)) |
| 5 | Migration | Three years of Nusantara's data at 40 actions a second | ✓ *Found:* a bulk mode in door 10 |
| 6 | Logistics, an agent | Forty questions in one task, among them "the average delivery time of every shipment ever" | ✓ "Not answered, too costly", with a hint to narrow it; repeated questions served from the short-lived store (D-106); limits on the number of questions are the doors' (C6) |
| 7 | Clinic | A critical lab result sent to the doctor on duty | ✓ The condition and the content through door 4; the content filtered by the doctor's read rules. *Found:* the content is computed at the position of the decision to send, not at the latest state |
| 8 | Payroll (conformance 04) | A manager asks the total of a department's salaries as a free question; each salary is closed to that person, the module's open "total of the department" is not | ⚠️ Refused at layer 1, though the answer is readable. *Found:* a free question identical to a computed property is judged by its read rule |

### Closing

*(D-108)* Four parts: a blind paper test, the proof of "when may this change", a consistency check, and a comparison with the plan.

**1. A blind paper test** (5 Nov 2026). A fresh agent, without this discussion, traced 16 examples of the standard's conformance cases and four stories, one per capability level the evaluator carries (D-13, criterion 7), reading only the system's specification and the standard's normative text — not the conformance files, the reference calculator, the guides, or the decisions. The examples were given **without** their kind, title, explanation, result, or name. The expected results came from the conformance files, each confirmed by running the reference calculator (16 of 16 passed).

| # | Example (conformance) | Standard | Traced by the specification as written | Same? |
|---|---|---|---|---|
| 1 | `september_revenue` (01) | Not computable: not single | The same | ✓ |
| 2 | `cap_not_recorded` (00) | Not computable: empty value | The same | ✓ |
| 3 | `total_without_item_is_not_zero` (21) | Not computable: empty value | 150,000 IDR — **the agent misread the facts**, giving the rental the tent it does not have; read as written, `form/06` §2.5 and §2.9 give the standard's result | ✓ (a slip, not a gap) |
| 4 | `cyclic_structure` (09) | Not computable: cycle | The same | ✓ |
| 5 | `rate_has_two_codes` (21) | Not computable: unit mismatch | The same | ✓ |
| 6 | `promised_return_old_rental` (15) | Empty | The same | ✓ |
| 7 | `balance_per_records_7_oct` (01) | 5,750,000 IDR | The same | ✓ |
| 8 | `balance_per_records_8_oct` (01) | 4,550,000 IDR | The same | ✓ |
| 9 | `june_change_learned_late` (19) | 120 IDR | The same | ✓ |
| 10 | `june_change_before_it_was_known` (19) | 100 IDR | The same | ✓ |
| 11 | `march_accumulated_remainder_first` (15) | 1,000,011 IDR | The same; unsure which version the example belonged to, since the test gave both — a fault of the test's input | ✓ |
| 12 | `rank_nina` (08) | 2 | The same | ✓ |
| 13 | `balance_on_expiry_day` (11) | 0 | The same | ✓ |
| 14 | `tents_out_two_modules` (18) | 3 | The same | ✓ |
| 15 | `stock_short_one_day` (02) | Rejected by `enough_stock`, r2, 15 Oct 2026 | The same, and also at s0 — allowed (PROOF-32) | ✓ |
| 16 | `violating_backdated_correction` (14) | Rejected by `stock_not_negative`, t4, 5 Oct 2026 | The same | ✓ |

| Story | Capability level | Content only? |
|---|---|---|
| A | Answer & Explain — "why is this bill 1,350,000", "why can't this total be computed", the same asked by an agent with the cost price closed to it | ✓ |
| B | Notice — "overdue" and a reminder after 15 days with no daily sweep; a payment on day 14; a reorder point never filled | ✓, with the bound proved in point 2 |
| C | Anticipate — revenue next month; prices +10% in a scenario; an outside AI's forecast | ✓ |
| D | Act & Learn — an agent's limit per task; a preview of a draft rule; the impact before installing | ✓ |

**16 of 16 as written**, and no story needs code beyond the mechanisms. The agent found 21 gaps. Fixed by this decision, in the texts named:

| # | Gap found | Fix |
|---|---|---|
| 1 | "*R* is never later than the latest knowledge" could refuse a lawful question: an *R* after the last action, as in most conformance examples | An *R* as a clock time is resolved to a position; only an *R* after the present is refused (D-101, point 3) |
| 2 | Who runs an accept or reject example: the outcome is C4's, and the evaluator cannot call C4 | C10 submits the action through C4; the evaluator compares (D-105, point 4; door 6) |
| 3 | An answer from a scenario was not marked | The head names the kernel; the mark "what-if" (D-102, point 1) |
| 4 | No mark for an answer that rests on estimated facts | The mark "rests on estimates" (D-102, point 1) |
| 5 | What a preview of a draft with holes returns | Previewed where the compiler accepts it; a value with a hole is "not answered" (D-105, point 2) |
| 6 | No mapping for a limit whose total cannot be computed (a purchase in USD against a limit in IDR) | The limit counts as reached — fails safe (D-104, point 1) |
| 7 | The *T* of the impact report; the *R* of a comparison with a scenario | *T* the valid time planned for the installation (D-105, point 3); the same position of the main kernel (D-101, point 2) |
| 8 | "Every number cites its node" cannot be enforced on an outside agent | A requirement of the agent's test (D-103, point 6) |
| 9 | **The order of starting facts in an example kernel**: they state different recorded times, and an action has one. *Outside this plan*: a gap of the write gate's closing (D-99), fixed here because v1 must pass the conformance cases | One action per recorded time, in their order, at the birth of the example kernel ([C4](c4-write-gate.md#special-actions); [C1 content](c1-kernel/03-content.md)) |

**Handed to others** ([§2 Notes](../2-architecture.md#notes)): C9 is not designed yet (*withdrawn by D-109*: its duty joined the evaluator); the mechanical explanation in words — C6; **the list of conditions that cannot be computed against the Studio's warning to guard optional values with `exists`** — a guard turns a missing value into a silent "no" — C5 and the Studio; whether reactions run in a scenario — C5; how an outside AI writes into a scenario, assumptions in bulk included — C6 and the graph's part D; the decision to install after the preparation — C10; C12 and the MCP tools are not designed yet. **To the standard:** `each` is not listed among the operations that keep order, though `allocate` in `uniti/calc` folds over `each(split(…))` without `order_by` (CF-37); PROOF-3 asks a compute example to name a computed property, though a conformance example asks a recorded one (CF-38). **Not gaps:** which module an example belongs to (the test's input); that the meaning lives only in `form/06` (disciplines 5 and 7, as intended).

**2. "When may this change" — the proof** (D-104, point 3). **The path argument:** computing a formula at *T* follows one path — the facts read, the branches chosen, the members gone through, the steps repeated. **While nothing read on that path changes, the path and its result stay the same.** So the bound is the earliest point at which something read on the path may change. Only three things read on a path change as *T* moves:

| Read on the path | The earliest change | Computable? |
|---|---|---|
| A fact of a property | The next start or end of validity among the facts known at *R* — finitely many | ✓ Always |
| The members of `all(K, …)` | The next start or end of a type fact of *K* — finitely many | ✓ Always |
| *T* itself | Compared with a value (`T > due date`, `T in r`): that value. Measured in a unit (`difference`, `span`, `split`, `+ n months`): the next step of the unit. With an instant in a fine unit: **the next smallest step of time** | ✓ **if time has a smallest step** |

Branches not taken, `let` names not used, and members not reached cannot change the result before something on the path changes. Levels 2 and 3 and the extensions of D-73 (bounded iteration, roots and functions with a written precision, text operations, descending order, filters) only work on values read on the path, so they add no source of change; recursion and iteration are finite. **The bound is computed together with the value, along the same path, as a trace is** — no second computation.

*Hole found* — a question no one has answered: the standard does not fix the smallest step of an instant (its format allows any fraction of a second), so for a formula that measures *T* in seconds there may be no "next" step. **Closed by the system:** C5's clock gives *T* only on its tick, so the bound is at worst the next tick; this changes no result, only when the system asks. The size of the tick is C5's — *D-188:* one minute, on the whole minute ([C5](c5-reactions-and-clock.md#the-clock-and-now)). A reaction condition whose bound is only "the next tick" is in effect checked at every tick, so it is **shown before installing**, with the other effects (D-80). Proposed to the standard by widening CF-34.

**3. Consistency check** (5 Nov 2026). Two texts left behind were fixed: main path 2 in §2 (the trace is built on request, D-103); and this file's notes, decided by parts B – H, removed. The decisions of D-107 and this one were carried into §2, the graph's doors and rules, the write gate, the kernel's content, and §6, as named in each. Every open question has its place: Q-05 in §2 until the joint session on storage and speed; the hand-offs above in the notes of their components.

**4. Compared with the plan.** All eight parts were discussed as planned, and the closing did what the plan asked. Decided outside the plan, each named openly when proposed:

| Part | Outside the plan | Changed or widened |
|---|---|---|
| A | The fixed formulas of mechanisms in the evaluator | D-95 (the gate only decides) |
| E | "Plus this action being checked" | D-101, point 1 |
| F | An agent's attempts in a scenario counted against the rate limits of its doors | D-95, point 3; C6 |
| H | Reading rights in two layers; the read set naming collections | D-100, D-101; D-97 |
| Closing | The order of starting facts in an example kernel; the tick of C5's clock | D-99; C5 |

**The evaluator is closed** (D-108).

### Knowing what changed

*(D-109)* Opened again after the closing (D-108), as a part added to the plan, when the discussion of the change tracker (C9) started. Root question: **when does an answer change, and who must know?**

**Why the change tracker is withdrawn** (discussed on 6 Nov 2026). Knowing what a change affects is the other side of knowing what a formula reads, and only the component that runs formulas knows what a formula really read — as the engine of a spreadsheet knows which cells to compute again. C9 owned nothing of its own: the dependencies of the model are the graph's (D-73, D-78); what a computation really read (D-97, D-107), the bound of "when may this change" (D-104), and updating kept values (D-106) were already the evaluator's. A tracker apart would either run formulas, against discipline 1, or read dependencies roughly from the structure — a second judge of what was read, the lesson of the prototypes (D-52). Its six users were a count of callers, not a duty of its own. So **C9 is withdrawn**, its ID not reused, and its duty joins the evaluator (changes D-20, which rejected the lean map for that reason). By the same reasoning, **detecting when the condition of a reaction changes** moves here from C5: a condition is a formula, and its value was already kept (D-106). C5 keeps the clock and decides what fires.

1. **Two axes of change.** An answer depends on *T* and *R*, so it changes in two ways:

| Axis | Example | How the evaluator knows |
|---|---|---|
| Time passes — *T* moves | An invoice becomes overdue | "When may this change" (D-104) and timelines (D-106) |
| Knowledge grows — *R* moves | A payment; a correction of stock | It follows the order of actions (point 2) |

**The definition widens** (D-100): the evaluator is the one component that runs formulas, **and knows when their results change, along both axes**.

2. **Following the order of actions.** The evaluator alone follows the kernel's stream of changes (kernel door 6) for meaning; export reads it directly, since it needs no meaning. A redaction is an action through the write gate (D-55), so it comes in the same stream. The evaluator names the position it has reached, and resumes from it after a crash; what it keeps can always be discarded and rebuilt (D-106). Kept values and timelines of conditions are updated **in order, one action at a time**, as in point 2 of [what is kept ready](#what-is-kept-ready).

3. **Dependencies in two layers:**

| Layer | Content | Owner |
|---|---|---|
| The model | Which rule reads which property, in both shapes of path | The graph: built by the compiler per set (D-73, D-78), read through the graph's doors 17 – 19 |
| The data | Which kept value really read which facts | The evaluator, with the kept value |

The layer of the data finds every kept value that used a redacted value, so that it is discarded (`form/06` §2.15).

4. **For the write gate:**

- **Door 3 decides what is read.** The gate gives the action and position *N*; the evaluator decides which constraints, entities, and times to read, by `form/06` §2.12 steps 1 – 2, and skips only what the dependencies prove the same (decision 0047). The gate no longer receives them from C9 (changes D-104, point 2).
- **A new door, "still valid?"** (door 11), used when an action checked at *N* is to be stored after other actions entered (D-97, point 3): the read set returned by door 3, and the range of positions → "still valid" or "check again". **It reads the actions in the range from the kernel directly, and never waits for kept values to catch up.** "Check again" when an action in the range wrote an entity and time that was read; added a member to a collection gone through, or changed a member's condition; or changed a condition kept with its outcome so that the outcome differs ("stock ≥ 0: yes", computed again). A cut of an installation in the range always answers "check again" (D-97, point 3).

5. **Conditions of reactions as timelines.** For every installed reaction, its condition is kept **per entity, as a timeline of its honest value** — yes, no, empty, or not computable (D-104) — for the latest *R*; always kept, since it acts (D-106). For example, "INV-7 is overdue":

| From | Until | Value |
|---|---|---|
| 1 Oct | 31 Oct | No |
| 1 Nov | — | Yes |

A payment changes the timeline. The passing of time changes nothing in it: the clock only reaches its points.

6. **One door for C5: changes of conditions** (door 12). C5 gives how far it has run — a position and a tick of its clock (D-108) — and its present tick. The evaluator returns **the changes of the timelines of conditions, in order, one entry per action and per tick, never as a net difference** (*D-193:* one entry per point of a timeline a tick reaches, in order):

| Source of a change | What it returns |
|---|---|
| An action at position *N* | Changes at a *T* up to the action's recorded time. A *T* before the tick C5 had reached is knowledge that arrived late (D-104, point 4). *Changed by D-187:* knowledge arrived late when the change begins at a *T* before the action's recorded time, so that the answer never depends on when C5 looked ([C5](c5-reactions-and-clock.md#concept-and-boundaries)) |
| A tick of the clock | Points of timelines reached since the last tick, as known from the actions recorded up to that tick |

- Each entry names the reaction, the entity, the range of *T*, the value before and after, and **its cause**: an action, time reached, a new module set (the cut), or a redaction.
- **In order, not net:** a condition that is yes after action 101 and no again after action 102 would otherwise fire or not depending on how often C5 asks — against "always the same" (discipline 4).
- A change at a future *T* is not returned until a tick reaches it, so **C5 keeps no schedule**.
- **The evaluator only reports, honestly; what fires is C5's** — "from no to yes" (*D-189:* from anything not yes), once per, late, gather, the baseline at a cut (D-80, D-23). It still never knows "now": the tick is given by C5. A change of a timeline is not a fact (discipline 3).

7. **The list of conditions that cannot be computed** (D-104) is a reading of these timelines, **kept by the evaluator** (changes D-107, point 6, which gave it to C5). Its conflict with the Studio's warning on `exists` stays with C5 and the Studio (D-108) — *resolved by D-189.* *D-239:* **served on the module's responsible person's "my list"**, grouped per reaction with a count ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)). *D-192:* **the list of firings set off by knowledge later corrected** is a reading of the same kind: the firings whose condition, as known now, was not yes at their *since* ([C5](c5-reactions-and-clock.md#reactions-across-time)).

8. **Three parts inside, one component:**

| Part | Work |
|---|---|
| Computing | A formula at one point of asking, with its trace and its bound of "when may this change" (parts B – F) |
| Keeping and following | Following the order of actions; updating kept values, timelines of conditions, and the dependencies of the data (part G and this part) |
| Answering | The doors (part H and this part) |

A division of the work inside one component, not new components. How it is built belongs to §5 and the joint session on storage and speed.

9. **The doors changed** (changes D-107, point 4):

| Door | Change |
|---|---|
| 3. Check constraints, plus this action | In: the action and position *N*; the evaluator decides the entities and times (point 4) |
| 4. Compute a frozen rule | C5 no longer computes conditions of reactions through it; it still asks the totals before waking an agent and "does it still hold" (D-85) — *changed by D-110:* "does it still hold" is asked by C12 |
| 5. When may this change | For the evaluator itself, and "valid until …" through C12; no longer a schedule of C5 |
| 9. News of a change | **Withdrawn:** the evaluator follows the stream itself, redactions included. The number is not reused |
| **11. Still valid?** | New (point 4) |
| **12. Changes of conditions** | New (point 6) |

**The load moves; it does not grow.** The about 60,000 evaluations of conditions a day ([reactions paper test](../../appendix/reactions-paper-test.md) §4) become updates of timelines while following the stream, with no calls. Door 12 is asked by C5 at every tick; it is light, from the timelines. **Following the stream guards door 3** (before, door 9): if it falls behind writing, the gate computes from the facts (D-106) and the writer waits longer; reactions wait too.

10. **Tested on seven cases** (6 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Rental (conformance 21) | Alex and Sam rent out the last tent at the same moment | ✓ Door 3 decides what is read; Alex is stored first; "still valid?" for Sam: Alex's rental is a new member of "every rental whose item is this tent" → check again → rejected, as the conformance result. *Found:* fix 1 |
| 2 | Inventory (conformance 14) | A receipt corrected back to 9 October while a sale of 10 October is checked | ✓ Stock read from 9 October on (step 2); the sale checked again; the timeline of stock updated from 9 October |
| 3 | Finance | Staged dunning; paid on day 14 | ✓ Timelines "yes from day 1" and "yes from day 15"; the first reminder fires when a tick reaches day 1; the payment removes "yes from day 15"; C5 keeps no schedule. *Found:* fix 2 |
| 4 | Billing | A payment imported after the reminder was sent | ✓ The past "yes" becomes "no", caused by an action, at a *T* before the tick reached; the firing goes on C5's list of firings set off by knowledge later corrected (D-80). *Found:* fix 3 |
| 5 | Inventory | A reorder point never filled; then filled while stock is already below it | ✓ Not computable: no firing, on the list; then the change "not computable → yes" is reported as it is. *Found:* fix 4 |
| 6 | Installing | A new version | ✓ The timelines of the next set prepared with its kept values (D-106); the changes at the cut marked "a new module set"; C5 takes a baseline (D-23) |
| 7 | Personal data | A redaction | ✓ It comes in the stream; the dependencies of the data find the kept values that used the value; they are discarded and rebuilt. Answers which kept values used a redacted value. *Found:* fix 3 |

**Four fixes:**

| # | Gap found | Fix |
|---|---|---|
| 1 | The gate asks "still valid?" right after another action is stored, when kept values may not have caught up | The door reads the actions in the range from the kernel directly (point 4) |
| 2 | A net difference would make firing depend on how often C5 asks | Changes in order, one entry per action and per tick (point 6) |
| 3 | Changes have different causes, which deserve different treatment | Every change names its cause; the treatment is C5's (point 6) |
| 4 | Does "not computable → yes" fire? | Reported as it is; decided by C5 |

**Handed to C5** ([§2 Notes](c5-reactions-and-clock.md#from-the-architecture-discussion)), as material, not decided: the treatment per cause — proposed that **a redaction does not fire**, since it changes neither the world nor what is known of it, only what can be read; and that **"not computable → yes" fires as "no → yes" does**, since the need is real (a reorder). *Decided by D-189:* both so; armed again only when no ([C5](c5-reactions-and-clock.md#deciding-what-fires)).

**Outside the plan, named openly:** this part, opened after the closing; the withdrawal of C9 (changes D-20); and the narrowing of C5's duty in [§2 Components](../2-architecture.md#components) — both reach beyond the evaluator, and are decided at the level of principle and shape ([CLAUDE.md](../../CLAUDE.md) §8.12). The boundaries of all components are reviewed after this part (agreed by Fareza).

## Open

### Discussion plan

Agreed by Fareza on 4 Nov 2026, after studying the first design and both prototypes. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). **Boundary:** the evaluator does not store facts (C1), does not decide what a change affects (C9 — *changed by D-109:* it does, since C9 was withdrawn; [knowing what changed](#knowing-what-changed)), does not decide who may read (C12), and does not record actions (C4). **Not here:** the split of work between the kernel and the evaluator (in memory, or translated for the database), technology, and target numbers — in the joint session on storage and speed (D-91); how the MCP tools present all this to agents — C6 and the graph's part D. Q-05 (speed as facts grow) is under [C1 Open](c1-kernel/README.md#open) since 8 Nov 2026, moved there from §2 when that session was planned.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-100)**; see Specification |
| **B. The questions that can be asked** | **Decided (D-101)**; see Specification |
| **C. Honest answers** | **Decided (D-102)**; see Specification |
| **D. Traces and explanations** | **Decided (D-103)**; see Specification |
| **E. Yes/no questions** | **Decided (D-104)**; see Specification |
| **F. Anticipating and testing** | **Decided (D-105)**; see Specification |
| **G. What is kept ready: projections and step-by-step updates** | **Decided (D-106)**; see Specification |
| **H. The evaluator's doors** | **Decided (D-107)**; see Specification |
| **Closing** | **Decided (D-108)**; see Specification |
| **I. Knowing what changed** | **Decided (D-109)**, opened after the closing; see Specification |

## Notes

### For the joint session on storage and speed

*Its plan:* [C1, plan of the joint session](c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111). *Closed 24 Nov 2026* ([C1 closing](c1-kernel/06-closing.md#closing), D-155): what is below is left for implementation.

- **From the gate for Rust (D-129), two points for part S5**, measured in [the check](../../test/Q-15-rust-gate/README.md#result):
  - **A long iteration reduces its fraction once at the end, not at every step.** Compound interest over 360 steps: 18.5 – 41.1 ms reduced at every step, 0.15 – 0.33 ms reduced at the end, the same number to the last digit. CALC-19 allows any way of calculating that gives the identical result. The usual open-source library for large numbers in Rust is slow at reducing; faster ones exist but are — from memory, not checked — under the LGPL, which the licence filter (D-120) does not accept.
  - **Kept values grow in small pieces**, or in a structure that never moves what it holds. A hash map of about 30,000 values takes about 1 ms to grow, and the time rises with its size. Finding a value by key cost about 3 times the memory and 1.6 times the time of finding it by position.
- **From part S2 (D-117), for the evaluator and C5:** when derived storage is rebuilt, **the timelines of conditions of reactions are rebuilt at the position the reaction scheduler still needs**, then followed forward in order, so that no change of a condition between that position and the latest is skipped. The hypotheses of S2 that touch the evaluator — kept values in memory outside the disk transaction, computing reports in batches of entities, rules not translated into SQL, what counts as cheap — are in [C1, result of S2](c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure).

### From the draft of the module format (D-152)

- **Holes the draft hands to the evaluator**, kept there, not copied: with the write gate, the message of a constraint that holds values ([mappings, hole 24](../../test/Q-15-module-format/format.md#holes-of-the-mappings)); `text` of an instant ([mappings, hole 25](../../test/Q-15-module-format/format.md#holes-of-the-mappings)); a computed property that gives a personal value ([read rule, hole 16](../../test/Q-15-module-format/format.md#holes-of-the-read-rule)). Taken up at the paper test across the main paths: the message by D-160 (a message may hold values), `text` of an instant by D-160 (written in the organisation's time zone), the computed property by D-160 (it states the mark).
