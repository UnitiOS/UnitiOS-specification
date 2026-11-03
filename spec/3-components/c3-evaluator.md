# C3 — Evaluator

*Component file, started 4 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20). Its paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1, 2, 3, and 5 (D-30). Its place in the order of work: D-91.*

## Specification

### Concept and boundaries

*(D-100)* Root question: **given what the organisation knows as of *R*, and how it works by its module set, what is true at *T*?** Reading, judging an action, reacting, and anticipating are all forms of this one question.

**Why an evaluator.** The kernel keeps only testimony; a computed value is never recorded as a fact (I-A3). So everything an organisation needs to know — stock, balances, statuses, what is overdue — must be **derived**, by the meaning written in the graph, not by code, and reproducibly. The first design (Aug 2026) stated it as "the ontology is the source, the schema is derived" and "AI never owns numbers"; both prototypes derived numbers by translating the graph into SQL, so the database computed, and the graph was shaped to fit the compiler. The standard gives calculation a language of its own (`form/06`), with a meaning set by its text, not by a database.

**The picture** (stated by Fareza): **the standard is the language; the graph holds the rules, the logic, and how the organisation works; the kernel is the book of record; the evaluator is the one that reads the book through the rules** — the place of thinking and computing, in the brain metaphor of D-50.

**Definition.** The evaluator is **the one component that runs formulas** — for reading, judging, reacting, and anticipating. What counts as a formula:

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
| 5 | **One reading of the language.** Reads only the compiler's intermediate representation, never interprets rules on its own; may compute in any way if the result is exactly the same, measured against the conformance cases and the reference calculator | D-64; CALC-19 |
| 6 | **Names its sources and its formula.** Every answer names what, for which entity, *T*, *R*, the module set, and how fresh it is; a free question also names its formula | CALC-44, CALC-47 |
| 7 | **Honest.** Empty or not computable, with a reason, never a guess; an estimate is not a computed value but a fact with an actor and an approver | CALC-28..30; D-15 |
| 8 | **What judges or acts comes only from frozen rules.** Constraints, conditions of reactions, and read rules are frozen and proved by examples; a free question only answers | The read gate judges a free question **before** it is computed, and it reads only details the asker may read (below) |

**The direction of speed.** The evaluator is fast because it **keeps results ready and updates them step by step**, per action — not because of where the arithmetic runs. Computing outside the database does not make it faster by itself: data must still be brought to it. The numbers are measured in the joint session on storage and speed (D-49, D-91), including a scale that does not fit in memory (the large insurer).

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
| **Capability levels** (D-05) | Remember: reading at two times. Understand: facts turned into meaning — stock, balances, statuses. **Answer & Explain: almost wholly** — answers with their trace, reasons for what cannot be computed (D-14). Notice: computes conditions of reactions, statuses such as "overdue", and "still holds?" of proposals. **Anticipate: almost wholly** — a future *T*, what-if in scenario kernels, the impact of a change to the graph; estimates are not its own. Act & Learn: constraints that judge agents' actions, summaries computed from actions recorded, evidence for learning (traces, rejections), quality of the graph |
| **People at the end** (through applications built by others, D-07, D-11) | Every number shown; every rejection message; "why is this number so" (the trace); honesty ("not computable, because…", "computed as of 09:15, 3 new facts since"); the content of messages they receive; what-if and the preview before installing; speed as felt |
| **Agents** (D-08) | An agent reasons on the graph and asks the evaluator to compute from the facts; it never owns a number. The evaluator is its calculator and its source of evidence, how it knows what it does not know (results not computable), where it tests its proposals (examples, scenarios; an agent never proves itself, D-77), and a fence it feels (constraints, traces filtered by its narrowest rights, D-25) |

**Boundaries**

| Component | It… | The evaluator… |
|---|---|---|
| C1 Kernel | Returns the facts that hold, and filters values as written | Gives them meaning |
| C2 Model store (the compiler) | Judges whether every formula is valid, a free question included | Only runs formulas |
| C9 Change tracker | Says what an action or the passing of time affects | Updates what it keeps ready |
| C4 Write gate | Decides the outcome: recorded or rejected | Computes constraints and the fixed formulas of limits |
| C12 Read gate | Filters the output; judges a free question before it is computed | Computes everything for frozen rules |
| C5 Reactions and clock | Holds the clock and gives *T* | Never knows "now" |
| C10 Module lifecycle | Decides freezing and installing | Computes the preview, the examples, and the behaviour change |
| Agents and people | Reach it only through the doors (C6), under the read gate | Is never called directly |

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

## Open

### Discussion plan

Agreed by Fareza on 4 Nov 2026, after studying the first design and both prototypes. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). **Boundary:** the evaluator does not store facts (C1), does not decide what a change affects (C9), does not decide who may read (C12), and does not record actions (C4). **Not here:** the split of work between the kernel and the evaluator (in memory, or translated for the database), technology, and target numbers — in the joint session on storage and speed (D-91); how the MCP tools present all this to agents — C6 and the graph's part D. Q-05 (speed as facts grow) stays in [§2](../2-architecture.md#open) until that session.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-100)**; see Specification |
| **B. The questions that can be asked** | Kinds of question: one value, lists and reports, history over a range, a future *T*, inside a scenario, "with today's rules"; **free questions** (kind 2 of D-100) and their conditions; honest answers for what is outside the model; the module set for questions about the past; the two sources (the kernel and the meta view) |
| **C. Honest answers** | The parts of an answer; empty or not computable, with its reason; how fresh an answer is; limits on cost; the extensions of the language of rules (D-73); the gaps of the standard left in the reference calculator |
| **D. Traces and explanations** | What a trace holds and how detailed; from a trace to an explanation for people and agents; the formula used always visible; filtering |
| **E. Yes/no questions** | Constraints, conditions of reactions, conditions of read rules, "when does this change again", "does it still hold" — all from frozen rules only |
| **F. Anticipating and testing** | A future *T* and what-if; **a preview of draft rules on real data**; the impact of a change to the graph; running examples; an agent testing its proposals |
| **G. What is kept ready: projections and step-by-step updates** | What is kept ready; how it is updated per action; proof that it equals a recalculation from the facts. The shape only; numbers in the joint session |
| **H. The evaluator's doors** | Concrete doors, callers, and load |
| **Closing** | A blind paper test with the standard's conformance cases, plus one content-only example per capability level the evaluator carries (D-13, criterion 7); a consistency check; a comparison with this plan |

## Notes

### Inputs for part B — free questions

Proposed by Claude on 4 Nov 2026 and discussed; not decided.

- **Five conditions that keep a free question deterministic:** (1) written as a formula tree in the standard's closed language — no SQL, no code, no text run as a formula (D-52, fence 3 of the graph's disciplines); (2) reads only content of the installed set, with exact versions (CALC-17); (3) *T* and *R* stated, "now" fixed at the moment of asking; (4) checked by the same compiler — value types, units, direction; (5) the answer names its formula, the module set, *T*, and *R*, so that the same question can be asked again exactly.
- **The one point that is not deterministic lies outside the evaluator:** the agent turning a person's sentence into a formula. Hence the answer always shows the formula used, so that people correct the definition, not the number (the first design, `../../../archived/01-ARSITEKTUR.md` §5.6).
- **Three risks:** (1) **leaks** — a free question has no read rule of its own, so "a summary open while its details are closed" (D-25) does not apply to it ("the average salary of a department of one" reveals a salary); (2) **competing definitions** — an ad hoc "active customer" beside the module's; answers marked "an ad hoc formula, not the organisation's definition", and formulas in the graph preferred; (3) **cost** — one question may scan everything; a limit per question (`form/06` §8, question 6).
- **An opportunity:** a free question asked again and again can be proposed as a formula in a module — capability L3 in the [catalogue of §1](../1-scope.md#notes), "learning from repeated questions", and a door into the graph's learning loop (Q-26).
- **Precedents:** the first design let a language model write SQL against a slice of the schema, and returned the definition used (`../../../archived/01-ARSITEKTUR.md` §5.6; never built). Prototype 1 let an agent run the compiled tables at two times with simple filters, see the SQL, and trace provenance (MCP, tag `p1-final`).

### From the first design and the prototypes

Studied on 4 Nov 2026. Lessons, not decisions.

- **Two ways of computing again** (first design, `../../../archived/01-ARSITEKTUR.md` §5.5): with today's definitions for normal reports, with the definitions of the time for audit; "with only the first, old reports cannot be accounted for; with only the second, definitions can never really be fixed". → part B, with D-63, decision 6.
- **Two loops** (`../../../archived/07-LAPISAN-DAN-BI.md` §2): a short loop that serves work and a long loop that changes meaning; the evaluator is in both. → parts F and G.
- **Scale** (same, §8): what survives at every scale is **reproducing** an old number; what does not is the speed of **updating** after definitions change. → part G and the joint session.
- **Prototype 1:** the graph's annotations translated into SQL that built tables in a separate database; speed depended on hints to the database's planner (50 s to 0.05 s) — fast but fragile; the graph was shaped to fit the compiler.
- **Prototype 2** (`PoC/README.md` §1.4, `PoC/DESIGN_NOTES.md` §8.3): two shapes of table — a grouped summary, and a list of entities with their values at two clocks; a column the compiler could not compute yet marked "awaiting" and left empty, never zero; a cell opened onto its statements; **a preview — real numbers from an unfrozen rule on real data while a person types — "a graph is not verified by reading it, but by running it"**; examples run in a scratch log through the same gate and compiler. → parts B, D, F.
- **Prototype 2's open limits** (`PoC/P2.md` §6.1): no total over values that meet a condition, no grouping two references away, no total over a computed table, no values held several times; **after a module swap an old stock table kept showing a wrong number, silently**. → part C.
- **The main tension:** the prototypes thought in **tables**, which applications and people need (lists, reports); the standard thinks in **one value per entity** at (*T*, *R*). The system bridges both: meaning per value, speed for thousands of values at once. → parts B and G, and the joint session.

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created.*

- **Which module set computes a question about a past time:** C2 compiles any set (D-63). Proposed default: the set installed as known at *R*; "with today's rules" as an explicit, marked choice (D-63, decision 6). The kernel only stores installations as facts (CF-05, CF-08).
- **Load (paper test A, F12):** a `fold` per policy read by every claim (an insurer's cap) is heavy at scale — a projection.
- **Rejections carry the place they failed**, from the trace, and messages may hold values (D-78).
- **Reads the same intermediate representation as the compiler** and never interprets rules on its own; its meaning must not change silently either (D-64). Now discipline 5 of D-100.
- Computes with exact decimals (D-44, VALUE-4).
- Works at a given (*T*, *R*); every computed value names its parts and its trace can be shown on request (CALC-44, `form/06` §2.14).
- Shares Q-05 with C1. The dependency index and incremental evaluation are described in the [paper test](../../appendix/reactions-paper-test.md) §4.
- Standard: `form/06-calculation-rules.md` (CALC-1..58); `form/03-values.md`.
