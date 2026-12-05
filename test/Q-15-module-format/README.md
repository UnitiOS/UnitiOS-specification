# Q-15 — The module format

| | |
|---|---|
| **Question** | Q-15, language and stack ([§5](../../spec/5-technology.md#open)): does the module text in JSON hold every form of content without changing its meaning? Confirms the analysis behind the choice of JSON ([the graph's shape](../../spec/3-components/c2-model-store/02-shape.md#module-text), D-127) |
| **Serves** | The joint session on storage and speed, step 2 of its [six steps](../../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) (D-125, D-127) |
| **Time limit** | 1.5 working days; the brake falls at 2.25 days. With all the system's forms drafted in this step (below), Claude's rough estimate is 2 days |
| **Date** | Started 14 Nov 2026. The standard's forms run 14 Nov 2026, and again the same day with named facts. Of the system's forms, the mark for settings and the kind of action are drafted and run, and five holes of the kind of action were worked through and run the same day; the extensions of the rule language drafted and run the same day; the reaction drafted the same day, its conditions run; the mappings drafted the same day, applied by a stand-in; the read rule drafted 16 Nov 2026, applied by a stand-in; the agent workflow drafted the same day, applied by a stand-in. **All seven of the system's forms are drafted.** **Passed 18 Nov 2026** ([verdict](#verdict), D-131). *Run again 4 Dec 2026* with the parts of the doors out, all seven proofs passing (D-214); and again at their closing — the address from the recipient's entity or a setting, the number of a message in a header (D-215); and after it, the path of a call with a property (D-216) |
| **Failure criterion** | Any of the seven proofs below shows a difference; or the translator meets something in the standard's cases that the document cannot hold; or Fareza rejects the cards |

## What is built

Tools in Python, on the standard's reference calculator. Not product code. *Since D-135:* kept after the session — the tools as the reference judge of the system's forms, the documents with their examples as the system's conformance suite.

| Part | Content |
|---|---|
| [`format.md`](format.md) | **The draft format**: the standard's forms, the mark for settings, the kind of action, the rule from a call to facts, the example of a call, the extensions of the rule language, the reaction with its example, the two mappings with their three kinds of example, the read rule with its example, and the agent workflow with its example. Not specification |
| [`tool/from_notation.py`](tool/from_notation.py) | **The translator**: the standard's notation → documents. Built on the calculator's reader; an importer, never a second compiler. Whatever the document cannot hold stops it |
| [`tool/to_notation.py`](tool/to_notation.py) | **The way back**: a document → the standard's notation. Reads only the document. The first generated view |
| [`tool/document.py`](tool/document.py) | Reading a document; **the canonical form and the fingerprint**; the check that a document is **well formed** |
| [`tool/prove.py`](tool/prove.py) | **The proofs**, over every module of the standard's conformance cases and content |
| [`tool/faults.py`](tool/faults.py) | **The judge is tested**: faults planted in the translator, which the proofs must catch |
| [`tool/system_forms.py`](tool/system_forms.py) | **The proofs for the system's forms.** Holds a stand-in for the part of the system that turns a call into facts, and hands those facts to the standard's reference calculator |
| [`tool/extensions.py`](tool/extensions.py) | **A stand-in for the evaluator**, for the extensions of the rule language: it adds the new operations to the reference calculator in the running process, and changes no file of the standard |
| [`tool/rule_extensions.py`](tool/rule_extensions.py) | **The proofs for the extensions of the rule language** |
| [`tool/reactions.py`](tool/reactions.py) | **The proofs for the form of reactions.** No engine: it asks the reference calculator for the condition of a reaction at the times an example names |
| [`tool/mappings.py`](tool/mappings.py) | **The proofs for the forms of mappings.** Holds a stand-in that applies a mapping to a message, and hands the call that results, and the content of a message sent, to the reference calculator |
| [`tool/read_rules.py`](tool/read_rules.py) | **The proofs for the form of read rules.** Holds a stand-in for the read gate: every condition is asked of the reference calculator, and the stand-in combines the answers |
| [`tool/workflows.py`](tool/workflows.py) | **The proofs for the form of agent workflows.** Holds a stand-in for the read gate for an agent and for stage 3 of the write gate: every condition and value is asked of the reference calculator, which also judges every action recorded directly; the stand-in combines and counts |
| [`samples/`](samples/paper.s1@v1.json) | One document as kept in a file, and [the same module written back](samples/paper.s1@v1.uniti) |
| [`samples/rules/`](samples/rules/demo.loan@v1.json) | Six documents that use the extensions of the rule language, each beside [its view in the notation](samples/rules/demo.loan@v1.uniti): a loan, document numbers, distances and plots, deposits, stock, approvals |
| [`samples/system/`](samples/system/demo.team@v1.json) | Seven documents with kinds of action and settings, written by hand: sales, a restaurant, shipments, payments, configuration, teams, a registry of parties and purchases |
| [`samples/reactions/`](samples/reactions/demo.dunning@v1.json) | Four documents with reactions and examples of the kind `react`: reminders for invoices, reordering, prices, a clinic |
| [`samples/mappings/`](samples/mappings/demo.stripe@v1.json) | Five documents with mappings and examples of messages: payments, a web shop, a reminder by e-mail, a courier, two organisations |
| [`samples/read/`](samples/read/demo.hr@v1.json) | Six documents with read rules and examples of the kind `sees`, in four sets of modules: HR with payroll and the organisation's own module, a school, a clinic, prices |
| [`samples/workflows/`](samples/workflows/demo.purchasing@v1.json) | Five documents with agent workflows and examples of the kind `agent`: purchasing, dunning, a sales assistant in a chat, a stock tuner that changes settings, and the card of the Studio |
| [`results.txt`](results.txt) | The raw output of the runs |

## Decided for the draft

With Fareza, 14 Nov 2026. These shape the draft; none is a decision of the specification yet.

| Point | Chosen |
|---|---|
| Names | **Kept as written**: a short name stays a short name, and the compiler looks it up, as the standard's rules and the reference calculator do. Not every name stored as a full address — the translator would have to judge types before the fingerprint is taken, and a name after a dot may be a part of a record, which has no address |
| The system's own forms | **All seven are drafted in this step**, not four of them in step 3: forms of another shape test the shared frame before a compiler is written. The compiler still takes them one at a time (step 3) |
| The fence | Only the parts already decided for each form are written down. A detail the format needs and no decision gives is listed as a hole for Fareza, not decided here |
| The yardstick | **What the system needs, and what supports what it can do** — not what the standard happens to hold. The standard is kept where it defines a result (Fareza, 14 Nov 2026; the working rule "keep, extend, propose") |
| Facts of an example | **Every fact has a label**, so that a writing tool reaches it by name. The first draft followed the notation, where a label is optional |
| The kind of action | The entities of the action under names, which may repeat and nest; an entity is new, existing, or found or created; every part and fixed fact has a mode — set, add, end, correct, retract; one rule says which facts a call records; the example is a call, whose result is the facts recorded or a rejection. Checked first against the decisions of the graph, the write gate, and the two paper tests: nothing contradicts them. What is new against them is listed [below](#result--the-systems-forms-kinds-of-action-and-settings) |

| The extensions of the rule language | Shown as five cards with ten holes, and agreed, 14 Nov 2026: each extension a form of its own; the limit of steps and the precision written in the formula as fixed values; exact fractions in an iteration rounded by the author, with a warning; **`text` of a number or a date added**, a widening of the four text operations decided; **descending the exact reverse of ascending, the tie-breaker included**; the length of a text counted as Unicode numbers its characters; a function's result cut down to its precision, as the core rounds; an angle a number in radians, with `pi`; a filter that keeps the order; an action's kind, task, and "on behalf of" empty where it carries none. Ordered choices drafted with them; a constraint's message with values left for the form of mappings |
| The reaction | Shown as cards with seven holes, and agreed, 14 Nov 2026: "once per" with no key, a period written and not given a meaning; only a reaction that wakes a workflow gathers; a formula of the consequence reads nothing of the firing; no valid time and no reason on the card; no entity that repeats in a consequence; **the starting facts of an example are the baseline**. The example a list of steps — an action, or the clock run to a time — each with exactly the firings it sets off. **No engine is built**: only the conditions are run |
| The mappings | Shown as two cards with nine holes, and agreed, 14 Nov 2026: one property for each field of a message out; an outgoing mapping names the concept it is about, and its recipient is an entity; a group of fields that repeats; an outside system named by a setting; **an answer is recorded on the entity the message sent was about**; a match of fields equal to fixed texts, exactly one mapping fitting; a number read from its digits, four formats of time, the message of an example kept as a text; **a part given only when its entity is created**; no gathering — a summary is a reaction on the one who receives it. Three kinds of example. **A stand-in applies the table**: other than for reactions, its meaning is decided |
| The agent workflow | Shown as two cards with fourteen holes, and agreed, 16 Nov 2026: the subject a collection, and the key of the group, the two values of "may see" only; no `reader` and no closing in "may see"; **a kind a proposal unless it says `direct`**; **the value of a limit a setting of the organisation that the card names**; the value of a limit of value an entity and property of the action; windows of a day, a week, a month, counting actions; "only for" a setting with many references; who answers a setting, the summary an outgoing mapping; who may use it in a chat not written; draft operations as names; a chat task with no subject; **an example with state**, its attempts in order. Fareza: the form is what is needed here; a form that proves mature goes to the graph's discussion of agents later. **A stand-in applies the fence**: what it means is decided (D-83, D-95) |
| The read rule | Shown as cards with nine holes, and agreed, 16 Nov 2026: the two values named `reader` and `question_time`, a condition read at the time of reading; one rule may name several properties of a concept; **a rule for a concept opens only the properties its module knows**; **a value is read only where its entity is there for the reader**; "open to everyone" a condition that is yes; **a closing that cannot tell closes**, and a closing for a concept closes the whole entity; a rule holds for the concepts below; no variant of the example for a trace, and the closed parts of a message stated on the example of a message out; which modules are the organisation's own is not in a document. The example of the kind `sees`. **A stand-in combines the rules**: how they combine is decided (D-82) |

**Who touches the document** — Claude's trace, discussed with Fareza; the first three rows are the three readers of the graph's shape (D-61).

| Who | Touches the JSON itself? | Needs from the format |
|---|---|---|
| The compiler | Yes, all the time | An exact structure, one meaning, the version of every form |
| People; agents that read | No — generated views | The content is there; a formula can be shown in the notation |
| Agents that write modules, the Studio | Through writing tools (closed steps) | Every part can be reached by name; a half-done draft is a valid document; a formula can be taken in as notation |
| The store, packages | The head and the fingerprint only | One canonical form; a head that stands alone |
| A developer | Now and then | A file that reads well and compares well in git |
| The write gate, the evaluator, the other components | No — the compiled model | — |

From the trace, three points went into the draft: well formed is not complete; every operation the system adds must have a way of being written in the notation, or its formula has no view; a document is kept indented in a file, and fingerprinted in its canonical form.

## The five guards

The guards are those of [the graph's shape](../../spec/3-components/c2-model-store/02-shape.md#module-text).

| # | Guard | How it is met here |
|---|---|---|
| 1 | Every module states the versions of the forms it uses | The part `forms` of every document, required |
| 2 | A draft first, the specification later | [`format.md`](format.md) is the draft; the specification is not touched |
| 3 | Tested on cases from many domains | Every module of the standard's cases is translated; the calculator gives the same results on what is written back (proof 4) |
| 4 | There and back | Proofs 2, 3, and 5 |
| 5 | Fareza sees the draft as cards and examples | The standard's forms: shown 14 Nov 2026 before the tools were written, the result shown again after. The system's forms, one at a time: the kind of action and the mark for settings shown and discussed 14 Nov 2026; the answers to five of its holes shown as cards and agreed the same day, before they were written; the extensions of the rule language shown as cards and agreed the same day, before they were written; the reaction and its example shown as cards and agreed the same day, before they were written; the two mappings and their examples shown as cards and agreed the same day, before they were written; the read rule and its example shown as cards and agreed 16 Nov 2026, before they were written; the agent workflow and its example shown as cards and agreed the same day, before they were written |

## Result — the standard's forms

Run 14 Nov 2026, Python 3.12.10, the standard at its commit `d939b71`; run again the same day after every fact of an example was given a label. **All seven proofs show no difference.**

| What was translated | Count |
|---|---|
| Files read; of which hold modules | 30; 28 |
| Modules | 83 |
| Concepts, properties | 130, 205 |
| Choice lists; choices added to another owner's list | 11; 2 |
| "Applies to" statements | 101 |
| Rules: computed, helper, constraint, contribution | 132: 81, 36, 12, 3 |
| Examples; passed, replaced | 195; 194, 1 |
| Facts in examples; of which named by the translator | 999; 930 |
| Formula nodes, those of examples included | 2,290 |

| # | Proof | Compared | Different |
|---|---|---|---|
| 1 | Every document is well formed | 83 documents | 0 |
| 2 | There and back, the tree: the formula of every rule, read again from the notation written back | 132 rules | 0 |
| 3 | There and back, the fingerprint: the notation written back, translated again | 83 documents | 0 |
| 4 | The results: the calculator's status of every example, on the original and on the notation written back — the library modules written back too | 195 examples | 0 |
| 5 | One writing: the same document with its keys in another order and other spacing | 83 documents | 0 |
| 6 | A changed result, put into the document, makes its example fail | 194 results | 0 not caught |
| 7 | A document that is not well formed is refused; a half-done draft is not | 15 and 1 | 0 |

**The judge was tested.** Six faults were planted in the translator, one at a time; the proofs failed for each.

| Fault planted | Proofs that caught it |
|---|---|
| A minus stored as a plus | 2, 4, 6 |
| "Required" dropped from "applies to" | 4, 6 |
| The power of a unit loses its sign | 2, 4, 6 |
| The zone of an instant lost | 4, 6 |
| A correction stored as a replacement | 4, 6 |
| A percent not divided by 100 | 2, 3, 4 |

**The limit of there and back, shown on purpose.** A seventh fault swaps the two sides of a minus the same way in both directions: every proof passes. There and back cannot see a fault made twice the same way. It is seen only when another program reads the documents — the compiler of step 3, whose results must be the reference calculator's. So guard 3 is closed here for the path through the notation, and closed in full only in step 3.

**Size.** The notation of the 83 modules is 185 kB; their documents are 350 kB in the canonical form (1.9 times) and 782 kB as kept in files (4.2 times). Before the labels: 321 kB and 739 kB.

**What the standard's cases showed.**

- Nothing in them was beyond the document: the translator never stopped.
- The reader of the reference calculator forgets two things the notation says: the percent sign, and how a quantity that cancels (`money/money`) was written. The translator keeps the first by wrapping the reader, not changing it; the second cannot be kept, and changes no result.
- **"Facts as in" reaches across modules** (conformance 09: an example of one module takes the facts of an example of another), and shares the labels. So a label must be unique along that chain, not only in its example. Found when labels numbered per module made three examples fail. The translator now names a fact after its example, and still looks nothing up.
- The value of a fact in an example cannot be typed without looking up its property (appendix A §2.9). This is the one place where the translator looks a name up; it uses the calculator's own lookup. The kind it writes is checked by no proof here, since the notation written back does not show it — the compiler of step 3 must check it against the property.

## Result — the system's forms: kinds of action and settings

Run 14 Nov 2026; run again the same day after five holes of the kind of action were worked through. These forms have no notation in the standard, so there is no "there and back". Seven documents were written by hand, in domains chosen before the run, each for a need found in the decisions or in the holes.

| Document | Domain | What it tries |
|---|---|---|
| `demo.sales` | Sales | An order with its lines — new entities, one repeating, tied by a fixed fact; a status change; a call that a constraint rejects |
| `demo.restaurant` | Restaurant | Two levels: an order, its dishes, the extras of a dish |
| `demo.work` | Logistics, organisation | End the value of a property with one value; several existing entities in one action |
| `demo.payments` | Finance, integration | An entity found, or created in the same action |
| `demo.config` | Configuration, inventory | The mark for settings; two generic kinds on an entity of any concept — "change a setting" and "restore the previous value" |
| `demo.team` | Organisation | Every mode on a property with one value and on one with many: set, add, end, correct, retract; a list of values; "replace all"; a value set in the past |
| `demo.registry` | Customer data, purchasing | A new entity of a narrower concept; a fixed value copied from the call; two values on one date; a merge of two records, its facts given as written |

All seven are **whole**: they declare their concepts, properties, and what applies to what, so the standard's reference calculator can judge their facts. *`demo.payments`, `demo.restaurant`, and `demo.work` were made whole on 19 Nov 2026, in step 4 (Fareza's choice): the core cannot store a fact of a property no document declares. Added: their concepts, properties, and `applies_to`, and the starting facts of the entities a call finds. No expected result was changed.*

| # | Proof | Compared | Different |
|---|---|---|---|
| S1 | Every document is well formed | 7 documents: 22 kinds of action, 3 settings, 36 examples | 0 |
| S2 | One writing: other order of keys, other spacing | 7 documents | 0 |
| S3 | The examples: the facts worked out from the declaration, the call, and the starting facts are exactly those the example states | 35 examples | 0 |
| S4 | A fault planted in a declaration makes an example fail | 407 faults | 0 not caught |
| S5 | A call that does not fit its declaration, or the state it meets, is refused | 294 calls | 0 |
| S6 | A document of the new forms that is not well formed is refused; a half-done draft is not | 29 and 1 | 0 |
| S7 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 7 documents | 0 |
| S8 | **The standard agrees.** Every call of a whole document, written as the action it becomes — each fact with its kind and its target —, is accepted by the reference calculator, the questions asked after it get the answers stated, and a call the example expects to be rejected is rejected by the rule it names | 7 documents, 36 examples, of which 3 rejections and 1 action as written | 0 |
| S9 | S8 can fail: with "in force" read as nothing on purpose, and with another rule named in a rejection, the reference calculator objects | 14 and 2 | 0 passed |

**What S8 shows, and what it does not.** The rule [from a call to facts](format.md#from-a-call-to-facts) keeps every result the standard defines: a set becomes a statement or a replacement of the right fact, an end an ending, a correction keeps the date of what it corrects, and reading at two times gives what the example says — also for a value set in the past between two known values, and for a wrong correction undone. It does not show that the real system will follow the rule: the program that carries it out here is a stand-in, written beside the format by the same hand.

**Run again 19 Nov 2026**, after the three documents were made whole: S1 – S9 hold, with the numbers above. The example that expects a rejection by a constraint is judged by the reference calculator here, and by the core of step 4 (`../Q-15-core/`).

**What the runs showed.**

- **An example could not tell "add" from "set".** The first draft wrote an added value as a plain fact; a planted fault passed unseen. A fact recorded now carries a mark: `added`, `ended`, `corrected`, `retracted`.
- The word "role" was dropped for the entities of an action: the standard uses it for what an entity is for a time.
- **Two values of one property on one date, both by date, are rejected by the standard** (FACT-10) — an order recorded and approved the same day. With the second valid time to the second, accepted. Both are examples of `demo.registry`.
- **The same value added twice to a property with many values is read as two members** by the standard. An example of `demo.team`.
- **The standard asks every example for starting facts** (PROOF-2). A call that only creates has none; the stand-in hands the calculator an empty set. A call example of the system needs none.
- A choice list is written with a capital letter in the standard's notation (appendix A §2.4); the document does not check it — the compiler's.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks, and then the text of [kinds of action](../../spec/3-components/c2-model-store/04-vocabulary.md#kinds-of-action) changes with it.

| Point | The decisions | The draft |
|---|---|---|
| Repeating | "A repeating group with parts of its own" | An entity that repeats, tied to the one it is within by a fixed fact; may nest |
| Mode | Fixed facts and parts are "stated" | Set, add, end, correct, retract |
| From a call to facts | — | One valid time per call; one rule, by mode and by the number of values; a value given is always recorded, also when it is the one in force |
| Several values | — | A part may take a list; set on a property with many values replaces all |
| The concept of an entity | One concept | Any concept, for a generic kind; or a narrower concept named by the caller, for a new entity |
| A fixed value | A plain value | Also the actor of the call, or the one responsible — copied, never computed |
| Facts as written | "Merge entities" is a generic kind; the gate does not build the action | A kind may be marked "as written": it declares no parts, and its facts are the caller's |
| The example | "A call → the facts recorded" | Also a call → a rejection |
| A fact recorded | — | Written as meaning: entity, property, value, and a mark. Which fact is replaced is the rule's to say |

The holes — what the format needs and no decision gives — are listed in [`format.md`](format.md#holes-of-the-systems-forms).

## Result — the system's forms: the extensions of the rule language

Run 14 Nov 2026. The new operations are written as the core operations are, so they have a notation, and there is a "there and back". Six documents, in domains chosen before the run. They were written in the notation, with the new operations as calls, and translated; the parts with no notation — the mark `ordered`, the kind of action, and the system's parts of an action — were added to the documents by hand. **The expected results were worked out first and apart**: by plain loops, and by Python's own `math` and `decimal`.

| Document | Domain | What it tries |
|---|---|---|
| `demo.loan` | Finance | `iterate`: a rate found by halving, in 20 steps; the limit of steps reached; no step taken where the condition holds at the start |
| `demo.documents` | Administration | `text`, `cut`, `join`: a document number; `contains`; `length`, also of a picture made of two characters; a cut beyond the text; a constraint on a length, accepted and rejected |
| `demo.geo` | Logistics, land | `sin`, `cos`, `atan`, `root`, `pi`: the distance between two depots; a root that takes its unit; a root cut at its precision; a root that leaves no unit; the root of a negative number |
| `demo.growth` | Finance, statistics | `exp`, `ln`: continuous interest; the years to double; the logarithm of zero |
| `demo.stock` | Inventory | `descending`: first in and last in, with two receipts on one day; `filter` over groups, and over records worked out in the rule |
| `demo.approval` | Organisation | `this_action.kind`, `task`, `on_behalf_of`; ordered choices: an order approved only through its kind of action; an agent approving only on behalf of a manager or above |

| # | Proof | Compared | Different |
|---|---|---|---|
| R1 | Every document is well formed | 6 documents: 27 rules, 27 calls of 14 new operations | 0 |
| R2 | One writing: other order of keys, other spacing | 6 documents | 0 |
| R3 | There and back: the document, written in the notation and read again, is the same document | 6 documents | 0 |
| R4 | The examples: every example gives the result it states, run by the reference calculator with the stand-in | 27 examples | 0 |
| R5 | The judge: a fault planted in a document makes an example fail; so does every result changed | 28 faults; 27 results | 0 not caught |
| R6 | A document that breaks a rule of form of the extensions is refused; a half-done draft is not | 16 and 1 | 0 |
| R7 | Not the standard's: the reference calculator alone, without the stand-in, runs none of the documents to the end | 6 documents | 0 |
| R8 | The standard untouched: with the stand-in in place, every example of the standard's cases and content has the status it had | 398 runs | 0 |

**What the proofs show, and what they do not.** The document holds every extension decided, in the frame of the standard's formulas, with no new shape of node; each has a way of being written in the notation; and a document that uses one says so. They do not show that the real evaluator will compute these results: the stand-in was written beside the format by the same hand. Its functions were checked against Python's `math` on 29 values, to nine decimals, with no difference — a check of the stand-in, not of the format.

**What the runs showed.**

- **The first run failed four examples, by a mistake of the examples.** A status was changed by a plain fact; the standard asks for a replacement (FACT-14, `form/01-facts.md` §3), and the reference calculator rejected it. The facts were corrected; no expected result was changed.
- **A coarse result hides a fault.** With the distance in whole kilometres, two faults passed unseen: an arc tangent stored as a sine (667.6 for 667.3), and `pi` to two decimals (667.003). With the result cut at 0.1 km both are caught. A guideline for examples: the result as fine as the rule means it.
- **A fault that changes nothing seen.** With `exists(this_action.kind)` read as `exists(this_action.actor)`, every example still passed: an empty kind is rejected by the comparison that follows, since a constraint that is not computable counts as not met. A rejection does not say which of the two it was (hole 8 of the extensions).
- **Exact fractions swell in an iteration**: 401,369 digits after 20 unrounded steps of Newton's method, 12 digits when every step rounds ([the draft](format.md#repeat-until)). The search by halving of `demo.loan` does not swell.
- **The tie decides the result of last in first out**: 2,100 with the tie reversed, as agreed; 1,950 were it left as when ascending.
- Two names of the draft are words of the notation, `count` and `with`; the reference reader took both as named arguments with no change.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks.

| Point | The decisions | The draft |
|---|---|---|
| Forms | "Each new operation has a form version" | Six forms, one per group, each stated by the document that uses it |
| Bounded iteration | "Repeat a step until a condition holds, with a written limit of steps" | `iterate`, with `initial`, `step`, `until`, `limit`; the condition asked first; the limit a fixed whole number |
| Text operations | Length, cut, join, contains | Their call forms; **`text` of a number or a date**; the length in characters as Unicode numbers them; a cut from the character `from`, the first being 1 |
| Functions | "Roots, exponent, logarithm, trigonometry, with a written precision" | Seven: `root`, `exp`, `ln`, `sin`, `cos`, `atan`, `pi`; the result the largest multiple of the precision not above the true value; angles in radians; the root takes the unit with it |
| Order | "Descending order" | `descending: yes` on `fold`: the exact reverse, the tie-breaker included |
| Filter | "A filter over an intermediate collection" | `filter`, which keeps the order |
| Reading the action | The kind of action, the task, on behalf of | `this_action.kind`, `.task`, `.on_behalf_of`; empty where the action carries none; in an example's action, `task` and `on_behalf_of` |
| Ordered choices | A card part "ordered" on closed lists | `"ordered": true`; refused on any other list |

The holes are listed in [`format.md`](format.md#holes-of-the-extensions).

## Result — the system's forms: the reaction

Run 14 Nov 2026. A reaction has no notation, so there is no "there and back"; and **no part of the system runs a reaction yet** — the reactions and clock are not designed, and in the prototype this form was then to be compiled only (D-127; since D-133, run as far as its meaning is decided). So no engine was built here: it would have decided the meaning of a period, of late knowledge, and of a window by itself. What can be run is the condition, an ordinary yes/no rule: the reference calculator answers it at the times an example names. Four documents, in domains chosen before the run. Their plain parts were written in the notation and translated; the reaction cards and the examples were added by hand. The times and values expected were worked out by hand, before the run.

| Document | Domain | What it tries |
|---|---|---|
| `demo.dunning` | Finance | Time alone: a reminder on the first day overdue; two reactions on one condition on the fifteenth; a payment that keeps the second from firing; a payment learned after the reminder; an invoice overdue already at the start |
| `demo.reorder` | Inventory | An agent woken, gathered for 15 minutes by supplier; no second firing while the stock stays below; a receipt corrected five days later, fired marked |
| `demo.pricing` | Sales | A kind of action as the consequence, its part filled by a formula; at most once a day |
| `demo.ward` | Clinic | A critical result as it is recorded; a result corrected to a critical value; a reminder an hour before an appointment; an appointment learned late, skipped |

| # | Proof | Compared | Different |
|---|---|---|---|
| F1 | Every document is well formed | 4 documents: 7 reactions, 16 examples of 41 steps | 0 |
| F2 | One writing: other order of keys, other spacing | 4 documents | 0 |
| F3 | The examples agree with the conditions they speak of ([the six checks](format.md#the-example-of-a-reaction-steps)): 16 firings stated, 16 changes that must be stated, 5 keys, 4 parts of a consequence; every step that is an action accepted by the reference calculator | 16 examples; 218 conditions asked; 23 actions | 0 |
| F4 | The judge: a fault planted in a card, in a rule its condition reads, or in an example makes an example fail | 24 faults | 0 not caught |
| F5 | What is not run is known: every firing dropped, and a firing added to every step that states none, is caught — but for two, named before the run | 16 dropped, 74 added | 0 not as expected |
| F6 | A document that breaks a rule of form of reactions is refused; a half-done draft is not | 30 and 1 | 0 |
| F7 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 4 documents | 0 |

**What the proofs show, and what they do not.** The document holds the card as decided, with every formula in the frame of the standard's formulas, and the four variants of the example the decision asks for can be written. The examples agree with their conditions wherever "from not yes to yes" alone decides. **They do not show that a reaction fires as its example says**: nothing here fires. Two cases of F5 show where the line runs — a firing dropped two days after an earlier one, for the reaction with a period; a firing added for an appointment learned late, for the reaction that says skip. Both pass unseen, since the meaning of a period and of skip is not decided. The consequence itself — a message, a task of an agent, the facts of a kind of action — is not run either.

**What the runs showed.**

- **The first run showed two rules that did not terminate, a mistake of the rules.** The days overdue were written as the difference between the due date and *T* in days; the margin as a division. A computed value that does not terminate is not computable (CALC-21). One example of prices failed at its last firing (a margin of 6/103). Of the reminders no example failed — and three planted faults and six dropped firings passed unseen, since "not computable" just before a firing reads as "not yes". The rules were rounded; no expected result was changed.
- **A condition that is sometimes not computable flips.** The clock gives an instant, and the difference in days between a date and an instant terminates only where the second of the day divides by 27. With the unrounded rule, the condition "overdue by a day or more" was yes at 3,200 seconds of 1 November and not computable at the others: **3,200 changes from not yes to yes in one day**. With "once for each entity, armed again when the condition becomes no", whether that is one reminder or 3,200 depends on whether "not computable" arms a reaction again — not decided ([hole 8](format.md#holes-of-the-reaction)). The fault is kept among those planted.
- **An example of time needs a step that ends where the condition can be asked.** The unrounded rule passed unseen until the last step of one example was moved to midnight.
- **A reaction that records facts needs its own action in the example.** "Not twice on one day" could be written only by stating the action of the first firing as a step: an example records nothing by itself (hole 9).
- **Late knowledge is one question at two *R***, as decided for the evaluator (D-104): yes at the time as known now, not yes at that time as known then. The check of a late firing is those two answers.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks.

| Point | The decisions | The draft |
|---|---|---|
| The card | Card, condition, one consequence, once per, late, gather | `concept`, `condition`, `consequence`, `once_per`, `late`, `gather`; the usual case left out |
| The consequence | One of three, "its parts filled by formulas" | `action_kind` with `entities` and `given`, each a formula on `this`; `mapping`; `workflow` |
| Once per | "When it may fire again"; keys that "make sense" | No key; `period`, an amount of time written on the card |
| Late | Current only, fire marked, skip | `fire_marked`, `skip`; current only never written |
| Gather | A time window and a grouping key | `window`, written on the card; `key`, a formula; only for a workflow |
| The example | Starting facts, then an action or the clock run to a time; four variants | `steps`, each with `fires`, exactly the firings; a firing with `at`, `late`, and for a kind of action its `entities` and `given`; a firing that gathers with `key` and `members`; **the starting facts are the baseline**; **an example records nothing by itself** |

The holes are listed in [`format.md`](format.md#holes-of-the-reaction).

## Result — the system's forms: the mappings

Run 14 Nov 2026. A mapping has no notation, so there is no "there and back". Other than a reaction, it can be applied: a mapping is a table, and what a table means is decided (D-81). The tool holds a stand-in for the parts of the system that will apply it — the outside doors, the write gate — none designed yet; nothing is sent and nothing is received. Five documents, in domains chosen before the run: the five cases the decision was tested on. Their plain parts were written in the notation and translated; the kinds of action, the mappings, and the examples were added by hand. Every expected result was written before the run.

| Document | Domain | What it tries |
|---|---|---|
| `demo.stripe` | Payments | A payment in: cents to rupiah, the invoice found by Stripe's number, the valid time from the message; a number with cents; an unknown invoice; a refund, which no mapping is for; a payment of more than its invoice, rejected by a constraint. An invoice out, with fixed values and a group; its answer, recorded on the invoice sent |
| `demo.shop` | Sales | An order of twelve lines; items found by SKU; a customer found, or created with its number, name, and origin; an unknown SKU; a SKU held twice; a missing quantity; a quantity of zero; an order that arrives late, valid before its customer was created |
| `demo.reminder` | Finance | A reminder by e-mail: the recipient and the address computed, the subject in the customer's language, the body put together from a text, a number, and a date; a summary that lists the overdue invoices of a customer |
| `demo.courier` | Logistics | Outside codes to our choices, with the row "otherwise"; a waybill that is a number in one message and a text in another; a time in milliseconds; a message that is not JSON; a time that is no time |
| `demo.trade` | Between organisations | A pair in one module: the buyer sends a purchase order with its lines; the supplier reads the same message as a sales order |

| # | Proof | Compared | Different |
|---|---|---|---|
| M1 | Every document is well formed | 5 documents: 9 mappings, 27 examples | 0 |
| M2 | One writing: other order of keys, other spacing | 5 documents | 0 |
| M3 | A message in becomes the call its example states, or is rejected for the reason it states | 21 messages; 9 state a rejection by the mapping | 0 |
| M4 | Every call so made is written as the action it becomes, and the reference calculator accepts it, or rejects it by the rule the example names | 12 calls; 3 state a rejection — two by a constraint, one by VALUE-16 | 0 |
| M5 | A message out: the recipient, the address, and every field are what the reference calculator gives at the time of the decision | 7 messages; 44 values | 0 |
| M6 | The pair: the message the buyer's example sends is the message the supplier's example reads | 1 pair | 0 |
| M7 | The judge: a fault planted in a mapping, in a rule it names, in an example, or in the stand-in makes an example fail | 51 faults; 2 readings of the stand-in turned the other way | 0 not caught |
| M8 | A message spoiled in one way is rejected, for the reason worked out from the card | 222 messages | 0 |
| M9 | A document that breaks a rule of form of mappings is refused; a half-done draft is not | 50 and 1 | 0 |
| M10 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 5 documents | 0 |

**What the proofs show, and what they do not.** The two cards hold the mappings as decided, the three kinds of example can be written, and a mapping applied by its table gives calls that the rule "from a call to facts" turns into facts the standard accepts. **They do not show that the system receives or sends anything**: the stand-in is not the outside doors. Not run: the number of a message as the key against recording twice; the advance approval of the installer; the order of two messages that arrive together; the release of the content with the recipient as reader; how a channel writes the fields.

**What the runs showed.**

- **The first full run showed two differences, neither in the format.** A rule of a sample put invoices in the order of their numbers, a text: the standard orders numbers (CALC-24) and times, and the reference calculator refuses two texts. The rule now orders by a sequence, a number; no expected result was changed ([hole 21](format.md#holes-of-the-mappings)). The other was a helper of the tool that took a field named `number` for a value.
- **A message that arrives late is rejected, and creates no second customer** — seen on paper with the kind of action, now run. A customer created on 5 November; an order that arrives on 6 November, placed on 4 November. Looked up as known now, she is found; the reference of the order is not valid on 4 November, and the reference calculator rejects the action by VALUE-16. Looked up at the valid time, the stand-in created her a second time: one of the two readings turned on purpose in M7.
- **A machine fraction gets cents wrong**: 1,500,005 × 0.01 gives 15000.050000000001. The other reading turned on purpose in M7.
- **An outside identifier is a number in one message and a text in the next.** "Direct" had to read by the type of the property, and "find" by the digits as written ([hole 11](format.md#holes-of-the-mappings)).
- **A mapping that reads an answer fits every message of its sender**, since it has no match. With the `answer` of the outgoing mapping taken away, every example of a message in of that document failed, most of them rejected for "several mappings". Hence the rule that such a mapping is never chosen for a message that arrives by itself.
- **The guard of the forms worked on the samples themselves**: two documents used `join` and `text` in the content of a message, and were refused until they stated the form of the text operations.
- **A name is taken once in a module**: an example named `delivered` met a choice of that name, and the reference reader refused it. The standard's rule, not this format's.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks.

| Point | The decisions | The draft |
|---|---|---|
| The content of a message | One calculation rule, its parts paired with the outside names | One property for each field; a fixed value; a group; a group that repeats |
| What a message is about | The mapping a reaction names | `concept`; the reaction hands over the entity it watches |
| The destination | Where and to whom; settings; a secret by name | `recipient` (an entity) or `system` (a setting); `address`, a property; `secret` |
| The sender | An outside system, an entity of its own | A setting whose value is that entity |
| Match | A simple condition on the message | Fields equal to fixed texts; exactly one mapping fits; an answer's mapping reads answers only |
| The valid time; the number of a message | The number as request key (the test of the decision) | `valid`, a field through a time format, else the time received; `number` |
| The changes | Six, from a fixed list | The same six. "Direct" by the type of the property; a code table as rows; four formats of time; `find` as known when the message arrives |
| Find or create | A new entity with that identifier, created in the same action | The identifier is a part of the kind of action, marked `when_new`: **a mapping states no fact its kind of action does not declare** |
| An answer | Names an incoming mapping | The entity `about`: the one the message sent was about |
| Rejections | Rejected with a reason sent back | Ten reasons by the mapping, in a fixed list; a rejection by a rule beside the call |
| The examples | Three kinds | `message_in`, `message_out`, `answer`; the message kept as a text; the call as in the example of a call |

The holes are listed in [`format.md`](format.md#holes-of-the-mappings).

## Result — the system's forms: the read rule

Run 16 Nov 2026. A read rule has no notation, so there is no "there and back". How rules combine is decided — readable = some rule opens it, and the organisation does not close it (D-82) — so, as for mappings, the form can be applied. The tool holds a stand-in for the read gate, which is not designed yet: every condition is asked of the standard's reference calculator, with the reader and the time of the question given as two names, and the stand-in only combines the answers. Six documents in four sets of modules, in domains chosen before the run: four of the five cases the decision was tested on. The fifth, an agent acting for a person, waits for the form of agent workflows. The plain parts were written in the notation and translated; a read rule was written there as a computed property with two parameters, and turned into a card; the mappings and the examples were added by hand. Every expected result was written before the run.

| Set | Documents | What it tries |
|---|---|---|
| HR and payroll | `demo.hr`, `demo.payroll`, `nusantara.app` | The three layers: the owner opens; another vendor's module opens the owner's concept to finance staff, and names the salary; the organisation closes directors' salaries to them, closes a restricted record as a whole, and adds an opening. A property of a module the owner does not know; an intern, below an employee; rights judged when reading; a question asked as known before the record was made; a closing that cannot tell; a rule that opens a property and not its concept |
| School | `demo.school` | A guardian sees their own child, and no other pupil is there; the teacher of now sees the whole history; a former teacher sees the grades of their time, through the time of the question; a class open to everyone |
| Clinic | `demo.clinic` | A critical result by e-mail to the doctor on duty: released where every part is open to him; **not sent** where the name of the patient is closed; a summary of a ward, where one closed part in a list stops the message |
| Prices | `nusantara.pricing` | A computed price open to sales staff, while the cost and the markup it reads are closed by the organisation; a customer who sees their own quote, and not the item behind it; a quote by e-mail, released with the customer as the reader |

| # | Proof | Compared | Different |
|---|---|---|---|
| V1 | Every document is well formed | 6 documents: 37 read rules — 3 close, 15 name properties —, 28 examples of the kind `sees`, 5 of a message out | 0 |
| V2 | One writing: other order of keys, other spacing | 6 documents | 0 |
| V3 | Every question of an example of the kind `sees`: visible or closed is what the example states | 126 questions: 72 visible, 54 closed — no rule opens the entity 20, no rule opens the property 14, the entity is not there 13, the organisation closes the property 4, the entity 3 | 0 |
| V4 | A message out: the content is what the reference calculator gives, and the parts closed to the one who receives are those the example states | 5 messages: 3 released, 2 not sent; 23 fields judged. For V3 and V4 together, 372 conditions asked of the reference calculator | 0 |
| V5 | At installing, per set: the openings on another owner's content, the openings of personal data, the concepts no rule opens | 4 sets: 4, 12, and 1 | 0 |
| V6 | Every rule is proved: the set with a rule dropped, its condition turned round, opens and closes exchanged, its properties dropped — an example fails. A rule that no example can prove is a dead rule | 37 rules, 100 changes; 1 dead rule, the one expected | 0 |
| V7 | The judge: a fault planted in a rule, a card, or an example; every answer stated the other way; a reading of the stand-in turned the other way | 35 faults; 126 answers; 7 readings turned | 0 not caught |
| V8 | A document that breaks a rule of form of read rules is refused; a half-done draft is not | 41 and 1 | 0 |
| V9 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 6 documents | 0 |

**What the proofs show, and what they do not.** The card holds the read rule as decided, the example can be written, and the rules of several modules, combined as decided, give the answers the examples state — with every condition computed by the standard's reference calculator. **They do not show that anything is filtered**: the stand-in is not the read gate. Not run: a trace and which of its parts are closed; a free question, judged in two layers; lists and counts; a schema for each reader; files; an agent acting for a person; rules on the model itself; the speed of filtering. The reason of every answer was printed and read by hand: an example states visible or closed, not why ([hole 19](format.md#holes-of-the-read-rule)).

**What the runs showed.**

- **The first full run showed one difference, not in the format.** Proof V6 found an opening of the organisation that no example pinned down: with its properties dropped, nothing failed. One question was added — the mark "restricted", which no rule opens; no expected result was changed. Beside it: a helper of the tool that did not look inside a list, and, again, a name taken once in a module — three examples were first named as the rules they prove.
- **A vendor's module cannot keep an ordinary property narrower than its concept.** A rule for a concept opens every property that is not personal, and only the organisation closes. The cost price of an item is no personal data, yet not for everyone who may see the item. In the sample the module is the organisation's own, so it closes; a vendor could not ship that default ([hole 13](format.md#holes-of-the-read-rule)).
- **A closing that cannot tell closes for everyone.** The organisation closes "the salary of a director" to finance staff. An employee with no position recorded: the comparison is not computable, so her salary is closed — to personnel staff too, who were never meant ([hole 14](format.md#holes-of-the-read-rule)).
- **A dead rule is found by the examples, not by its form.** The organisation opens salaries to an engaged auditor, and no rule opens the employees to him: the rule opens nothing. Dropping it makes no example fail — which is how V6 names it ([hole 15](format.md#holes-of-the-read-rule)).
- **A computed property carries personal data out under another name.** The label of a patient on a lab result is computed from the patient's name. The standard marks properties only (CONCEPT-20), so the rule for the concept opened it, until the card of the computed property was marked by hand ([hole 16](format.md#holes-of-the-read-rule)).
- **Two vendors' defaults leave a gap where they meet**: personnel staff do not see the pay grade the payroll module adds, and an employee does not see her own. Each module opens what it knows; the organisation's own module is where the gap is closed.
- **The same grade is there or not, by the time asked.** The former teacher asks for the grade of March as of March: visible. The same grade as of today: not there. The pupil it belongs to is not there for him either — that rule reads the teacher of now ([hole 21](format.md#holes-of-the-read-rule)).
- **Each reading the draft fixes is seen by an example.** Turned the other way on purpose in V7: a rule for a concept opening properties its module does not know; a value read though its entity is not there; a closing that cannot tell not closing; a rule not holding for the concepts below; the concept of the entity read at the time of reading; rights judged at the time of the question.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks.

| Point | The decisions | The draft |
|---|---|---|
| What a rule applies to | A concept, or one property or computed value | A concept, or a list of properties of one concept |
| A rule for a concept | Covers all its properties; personal ones must be named | The same, **and only the properties its module knows** — its own, and those of the modules it uses |
| Whether an entity is there | Follows the read rule of the concept | The same; **and a value is read only where its entity is there** |
| A closing | Wins over every opening; only in the organisation's own modules | For a concept it closes the whole entity. **One that cannot tell closes** |
| The two values | The reader, and the time of the question | `reader`, `question_time`. `T` is the time of reading; `at(question_time, …)` reads at the time of the question; refused outside a read rule by form |
| Which rules apply | Not said | The concept of the entity is read at the two times of the question; a rule holds for the concepts below |
| Open to everyone | Not said | A condition that is yes; never an empty one |
| Personal data | A mark of a property (the standard's) | Also read from the card of a computed property |
| The example | Visible or closed; for a trace, which parts are closed; a variant for recipients | The kind `sees`, with visible or closed. No variant for a trace. `closed`, on the example of a message out |
| The organisation's own modules | Named in the decision | Not in a document: a check of a set, at installing |

The holes are listed in [`format.md`](format.md#holes-of-the-read-rule).

## Result — the system's forms: the agent workflow

Run 16 Nov 2026. A workflow has no notation, so there is no "there and back". What a fence means is decided — "may see" in the form of read rules, narrowed by the party; "may do" and the limits at stage 3 of the write gate (D-83, D-95) — so the form can be applied. The tool holds a stand-in for the read gate for an agent and for stage 3 of the gate, neither designed yet. Four documents in the domains the decision was tested on, and the card of a fifth: the plain parts written in the notation and translated, a condition of "may see" written there as a computed property with two parameters and turned into an entry; the workflows, kinds of action, and examples added by hand. Every expected result was written before the run.

| Document | Domain | What it tries |
|---|---|---|
| `demo.purchasing` | Inventory | Woken by the reorder reaction, two stock points of one supplier gathered: it reads only what its task is about; a small purchase direct, a large one proposed, a kind not in "may do", a supplier not on the list; the total of a task to its limit exactly; the task ending midway; three actions a task and five a day across tasks, set by the organisation; a purchase in dollars against limits in rupiah |
| `demo.dunning-agent` | Finance | One task for each invoice: the customer of its invoice and that customer's other invoices; four invoices overdue on one morning, three reminders a day; words of its own only as a proposal; half past six in Jakarta, the evening before in UTC |
| `demo.assistant` | Sales | Sari's chat: what Sari may see ∩ what the workflow covers; quotes up to 5 million, for an hour; a discount waits for Sari |
| `demo.tuning` | Settings | A generic kind "change a setting": the reorder point, never its own limits or who answers for it, nor a setting it does not name; a stock point outside its task; three changes a week, a week from Monday |
| `demo.studio` | Building modules | The card only: draft operations, used by people. The operations are the module lifecycle's |

| # | Proof | Compared | Different |
|---|---|---|---|
| W1 | Every document is well formed | 5 documents: 5 workflows — 14 entries of "may see", 8 kinds of "may do", 14 limits —, 14 examples of the kind `agent` with 24 tasks | 0 |
| W2 | One writing: other order of keys, other spacing | 5 documents | 0 |
| W3 | Every attempt: a question visible or closed; a call direct, a proposal, or refused for the reasons stated | 100 attempts: 44 questions — 20 visible, 24 closed —; 56 calls — 26 direct, 6 proposals, 24 refused for 26 reasons | 0 |
| W4 | Every call recorded directly is written as the action it becomes, and the reference calculator accepts it | 26 actions | 0 |
| W5 | Every task of a workflow a reaction wakes: its subject is of the concept watched, the condition yes when it starts, the key the key of every member | 13 members | 0 |
| W6 | Every part is proved: an entry of "may see" or a kind of "may do" dropped, a kind made direct or not, a setting it may change dropped, a limit dropped, a window changed — an example fails. A part no example can prove is dead | 36 parts, 51 changes; 1 dead entry, the one expected | 0 |
| W7 | The judge: a fault planted in a card or an example; every result stated the other way; a reading of the stand-in turned the other way — among them answer A below | 16 faults; 156 results; 9 readings turned | 0 not caught |
| W8 | A document that breaks a rule of form of workflows is refused; a half-done draft is not | 45 and 1 | 0 |
| W9 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 5 documents | 0 |

**What the proofs show, and what they do not.** The card holds the fence as decided, the example can be written, and a fence applied as decided gives what the examples state — every condition and value computed, and every action recorded judged, by the standard's reference calculator. **They do not show that an agent is woken, nor that anything is filtered or refused**: the stand-in is not the read gate or the write gate. Not run: waking the agent and the one-time permission; the list of MCP tools; the summary sent; a proposal approved and recorded; the report of widening between two versions; the draft operations; the brief, which nothing reads.

**The difference the first run showed, and Fareza's answer.** The sales assistant of D-83 case 5: "Sari may see margins, the workflow does not cover them, so the agent cannot." Written with the agreed reading — "may see" follows the rules of the read rule — an entry that names the customer, amount, and discount of a quote, and not the quote, opens nothing (rule 4: a value is read only where its entity is there). Covering the quote as a whole opens its cost and margin with it. Two examples written from the decision fail; no expected result was changed. Run with the other answer — **in a fence, an entry that names properties also makes the entity there, and opens only those** — both pass. A fence only narrows what the party may already see, so that answer opens nothing new. The same root as hole 13 of the read rule, from the other side ([hole 15](format.md#holes-of-the-agent-workflow)). **Fareza chose this answer for the draft, 16 Nov 2026**; the table above is the run after it. Answer A is kept as a reading turned the other way in W7, and the two examples catch it.

**What the runs showed.**

- **The first run showed 24 differences; besides the one above, none in the format.** Three tasks woken by a reaction that gathers stated no key — a mistake of the example (W5). Eight parts proved by no example, and fifteen faults not caught: two planted faults chose changes no example could see; eleven results "stated the other way" turned a direct call into a proposal, which a kind marked direct allows — the flip, not a fault; the day in UTC was seen by no example; the person's rights were turned off together with the other answer, which hid it. Examples were added — a read after a task ends, a day that is another day in UTC, a line of an order read, a third change in a task — and the planted faults chosen again; no expected result was changed.
- **What an agent may do is not tied to its subject.** The stock tuner, woken for one stock point, changed the reorder point of another it cannot see, and the change was recorded. The fixed list of limits has nothing for it ([hole 16](format.md#holes-of-the-agent-workflow)).
- **A value that cannot be set against its limit counts as reached** — a purchase in dollars against limits in rupiah, refused by both limits of value, as D-108 says of a total.
- **The organisation's own limits narrow at once.** With three actions a task and five a day set in the facts, the fourth action in a task, the sixth of the day, and one over both are refused, each with every reason.
- **A dead entry** — the key of the group read in a workflow woken without gathering — is found by the proof "every part", not by its form, as for read rules.
- **Fence 3 is caught twice**: the document is refused where a workflow names one of its own settings among those it may change; and the generic kind, which could reach any setting, is refused at the call as `own_setting`.
- **Found later, by the core of step 4 (19 Nov 2026, [`../Q-15-core/`](../Q-15-core/README.md)).** A fault of the stand-in: a value or a total that could not be computed made it stop, where it should count as reached — it raised a reason the reference calculator does not know. Seen on a spoiled document of W6 (the property of `value_of` changed to a reference), where the stand-in had only "caught" the fault by stopping. Fixed; W1 – W9 hold. And the example of the kind `sees` in `demo.assistant` was judged by no proof here; judged in step 4 by the stand-in of the read gate, it is as it states.
- **Found later, by the model of step 5 (20 Nov 2026, [`../Q-15-measure/`](../Q-15-measure/README.md)).** A fault of the stand-in of kinds of action: writing a document with the system's forms as the standard writes it, it dropped the modules the document uses, so a rule calling a helper of `uniti/calc` was unknown to the reference. No sample had both before. Fixed; every proof of this check holds, and the reference answers of step 4 are the same, byte for byte. Also seen: the stand-in reads the starting facts of a call from the example's own rows, not from "facts as in"; the model writes them out.

**New against the decisions** — in the draft only; each enters the specification only if Fareza asks.

| Point | The decisions | The draft |
|---|---|---|
| May see | In the form of read rules, with the subject of the task | Entries that only open; an entry that names properties makes the entity there; `subject`, a collection, and `subject_key`; no `reader` |
| May do | Direct or as a proposal | A proposal unless `direct`; a direct kind may still be proposed; `settings` by name |
| Limits | A fixed list; values as settings | Each kind names the setting that carries it; `value_of` by kind of action; windows of the calendar; "only for" a setting with many references |
| What counts | Actions recorded, a proposal as one | Limits of value and "only for" on direct actions only; a task alive up to its end, not at it |
| Who answers; the summary | A setting; a summary computed from actions | `responsible`, a setting; `summary`, an outgoing mapping |
| The example | Starting facts, a workflow, a task, an attempt → four outcomes | Several tasks; attempts in order, with state; a refusal names every reason, from a closed list of ten |

The holes are listed in [`format.md`](format.md#holes-of-the-agent-workflow).

## What is left

Where the work stands on 16 Nov 2026, for the session that takes it up.

| # | Left | Note |
|---|---|---|
| 1 | **What an agent may do is not tied to the subject of its task** ([hole 16 of the agent workflow](format.md#holes-of-the-agent-workflow)) | With the write gate, not in the format: the fixed list of limits has nothing for it |
| 2 | Handed to the mappings, and still open after them ([holes of the mappings](format.md#holes-of-the-mappings)): a message of a constraint that holds values (hole 24); `text` of an instant (hole 25). The release of a message with the recipient as reader was tried with the read rule; what stays open there is a computed property that gives a personal value ([holes of the read rule](format.md#holes-of-the-read-rule), hole 16) | The evaluator and the write gate; rules; the compiler |
| 3 | The example that expects a rejection by a constraint; the label unique along "facts as in"; the kind of a fact's value checked against its property | Step 3, the compiler |
| 4 | Left open by the read rule, and for Fareza to weigh ([holes of the read rule](format.md#holes-of-the-read-rule)): a vendor's module cannot keep an ordinary property narrower than its concept (hole 13); a closing that cannot tell closes for everyone (hole 14) | Read rules |
| 5 | What of the draft enters the specification; where the conformance suite is kept; the holes moved to the components that own them | Step 6 (D-131, D-135). The check itself passed: [verdict](#verdict) |

**How the work is done here** — agreed with Fareza during this check: the yardstick is what the system needs, with the standard kept where it defines a result; a claim about the standard is run on the reference calculator where it can be; the specification is not touched, and what is new against a decision is listed in the result, not recorded.

## Verdict

*(D-131)* Judged by Fareza on 18 Nov 2026: **passed**.

| Failure criterion | Result |
|---|---|
| Any proof shows a difference | None: seven proofs over the standard's forms, and the proofs of each of the system's seven forms |
| The translator meets something in the standard's cases that the document cannot hold | Nothing, over 83 modules |
| Fareza rejects the cards | Every card agreed |

- **Time:** about 2 working days (14 and 16 Nov 2026), under the brake of 2.25.
- **The draft is the input of step 3**, the small compiler; a change the compiler shows to be needed is put to Fareza first. What enters the specification is decided in step 6.
- **Kept, not discarded** (D-135): the documents with their examples, as the system's conformance suite (D-132), and the tools, as its reference judge.
- **The same bar** (D-132, D-133): in the prototype, mappings, read rules, and agent workflows are run in full, reactions as far as their meaning is decided; the speed of read rules waits for the read gate (D-134).

## How to run it again

From this folder, with Python 3 and the standard beside `system-design/`:

```
python -I -X utf8 tool/prove.py
python -I -X utf8 tool/faults.py
python -I -X utf8 tool/system_forms.py
python -I -X utf8 tool/rule_extensions.py
python -I -X utf8 tool/reactions.py
python -I -X utf8 tool/mappings.py
python -I -X utf8 tool/read_rules.py
python -I -X utf8 tool/workflows.py
```

The documents and the notation written back go to `out/`, which is not kept in git.
