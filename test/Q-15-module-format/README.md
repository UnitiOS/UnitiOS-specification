# Q-15 — The module format

| | |
|---|---|
| **Question** | Q-15, language and stack ([§5](../../spec/5-technology.md#open)): does the module text in JSON hold every form of content without changing its meaning? Confirms the analysis behind the choice of JSON ([the graph's shape](../../spec/3-components/c2-model-store/02-shape.md#module-text), D-127) |
| **Serves** | The joint session on storage and speed, step 2 of its [six steps](../../spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) (D-125, D-127) |
| **Time limit** | 1.5 working days; the brake falls at 2.25 days. With all the system's forms drafted in this step (below), Claude's rough estimate is 2 days |
| **Date** | Started 14 Nov 2026. The standard's forms run 14 Nov 2026, and again the same day with named facts. Of the system's forms, the mark for settings and the kind of action are drafted and run, and five holes of the kind of action were worked through and run the same day; five forms are not yet drafted |
| **Failure criterion** | Any of the seven proofs below shows a difference; or the translator meets something in the standard's cases that the document cannot hold; or Fareza rejects the cards |

## What is built

Tools in Python, on the standard's reference calculator. Not product code; discarded when the session closes (D-112).

| Part | Content |
|---|---|
| [`format.md`](format.md) | **The draft format**: the standard's forms, the mark for settings, the kind of action, the rule from a call to facts, and the example of a call. Not specification |
| [`tool/from_notation.py`](tool/from_notation.py) | **The translator**: the standard's notation → documents. Built on the calculator's reader; an importer, never a second compiler. Whatever the document cannot hold stops it |
| [`tool/to_notation.py`](tool/to_notation.py) | **The way back**: a document → the standard's notation. Reads only the document. The first generated view |
| [`tool/document.py`](tool/document.py) | Reading a document; **the canonical form and the fingerprint**; the check that a document is **well formed** |
| [`tool/prove.py`](tool/prove.py) | **The proofs**, over every module of the standard's conformance cases and content |
| [`tool/faults.py`](tool/faults.py) | **The judge is tested**: faults planted in the translator, which the proofs must catch |
| [`tool/system_forms.py`](tool/system_forms.py) | **The proofs for the system's forms.** Holds a stand-in for the part of the system that turns a call into facts, and hands those facts to the standard's reference calculator |
| [`samples/`](samples/paper.s1@v1.json) | One document as kept in a file, and [the same module written back](samples/paper.s1@v1.uniti) |
| [`samples/system/`](samples/system/demo.team@v1.json) | Seven documents with kinds of action and settings, written by hand: sales, a restaurant, shipments, payments, configuration, teams, a registry of parties and purchases |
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
| 5 | Fareza sees the draft as cards and examples | The standard's forms: shown 14 Nov 2026 before the tools were written, the result shown again after. The system's forms, one at a time: the kind of action and the mark for settings shown and discussed 14 Nov 2026; the answers to five of its holes shown as cards and agreed the same day, before they were written |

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

The last three are **whole**: they declare their concepts, properties, and what applies to what, so the standard's reference calculator can judge their facts.

| # | Proof | Compared | Different |
|---|---|---|---|
| S1 | Every document is well formed | 7 documents: 22 kinds of action, 3 settings, 36 examples | 0 |
| S2 | One writing: other order of keys, other spacing | 7 documents | 0 |
| S3 | The examples: the facts worked out from the declaration, the call, and the starting facts are exactly those the example states | 32 examples | 0 |
| S4 | A fault planted in a declaration makes an example fail | 407 faults | 0 not caught |
| S5 | A call that does not fit its declaration, or the state it meets, is refused | 294 calls | 0 |
| S6 | A document of the new forms that is not well formed is refused; a half-done draft is not | 29 and 1 | 0 |
| S7 | The way back to the standard's notation refuses these documents, instead of dropping what it cannot write | 7 documents | 0 |
| S8 | **The standard agrees.** Every call of a whole document, written as the action it becomes — each fact with its kind and its target —, is accepted by the reference calculator, the questions asked after it get the answers stated, and a call the example expects to be rejected is rejected by the rule it names | 3 documents, 26 examples, of which 2 rejections and 1 action as written | 0 |
| S9 | S8 can fail: with "in force" read as nothing on purpose, and with another rule named in a rejection, the reference calculator objects | 14 and 2 | 0 passed |

**What S8 shows, and what it does not.** The rule [from a call to facts](format.md#from-a-call-to-facts) keeps every result the standard defines: a set becomes a statement or a replacement of the right fact, an end an ending, a correction keeps the date of what it corrects, and reading at two times gives what the example says — also for a value set in the past between two known values, and for a wrong correction undone. It does not show that the real system will follow the rule: the program that carries it out here is a stand-in, written beside the format by the same hand.

**Not run here.** One example expects a rejection by a constraint; it needs the evaluator, so it waits for step 3. The four documents that are not whole are proved by S1 – S7 only.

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

## What is left

Where the work stands on 14 Nov 2026, for the session that takes it up.

| # | Left | Note |
|---|---|---|
| 1 | **Five of the system's forms**, one at a time, in this order: the extensions of the rule language ([rules and examples](../../spec/3-components/c2-model-store/05-rules-and-examples.md)), reactions ([reactions](../../spec/3-components/c2-model-store/07-reactions.md)), mappings ([mappings](../../spec/3-components/c2-model-store/08-mappings.md)), read rules ([read rules](../../spec/3-components/c2-model-store/09-read-rules.md)), agent workflows ([agent workflows](../../spec/3-components/c2-model-store/10-agent-workflows.md)) | For each: read its decisions; show the draft to Fareza as cards and examples **before** anything is written; write only what is decided; list what no decision gives as a hole |
| 2 | Hole 3 of [the kind of action](format.md#holes-of-the-systems-forms) — facts stated only when an entity is created, and the message that arrives late | With the form of mappings |
| 3 | The example that expects a rejection by a constraint; the label unique along "facts as in"; the kind of a fact's value checked against its property | Step 3, the compiler |
| 4 | The verdict of the check, and what of the draft enters the specification | Fareza's, when all seven forms are drafted |

**How the work is done here** — agreed with Fareza during this check: the yardstick is what the system needs, with the standard kept where it defines a result; a claim about the standard is run on the reference calculator where it can be; the specification is not touched, and what is new against a decision is listed in the result, not recorded.

## How to run it again

From this folder, with Python 3 and the standard beside `system-design/`:

```
python -I -X utf8 tool/prove.py
python -I -X utf8 tool/faults.py
python -I -X utf8 tool/system_forms.py
```

The documents and the notation written back go to `out/`, which is not kept in git.
