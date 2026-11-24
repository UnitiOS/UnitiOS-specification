# C2 — Model store (the graph): The module text format

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

*(D-152)* **The format of the module text, version 1 of its base** — decided in step 6 of the joint session on storage and speed, 24 Nov 2026. It writes down the JSON of [the module text](02-shape.md#module-text) (D-61, D-127), under its five guards. Taken unchanged from the draft of [the check of the module format](../../../test/Q-15-module-format/README.md), where it was proved with no difference over every module of the standard's cases (D-131), read by the small compiler as the standard's reader reads it (D-138), and run in the core (D-140); only its links are changed.

| Part | Where |
|---|---|
| **The base** — principles, the document, values, cards, formulas, examples, one writing and the fingerprint: everything the standard's forms need | **Here** |
| **The seven forms of the system** — the mark for settings, the kind of action, the extensions of the rule language, the reaction, the mappings, the read rule, the agent workflow | **Still a draft**, proved, kept in [the draft](../../../test/Q-15-module-format/format.md#the-systems-forms) as the reference for the component that owns each. Each enters the specification **with the design of that component**; the three whose components are designed — the mark for settings, the kind of action, the extensions of the rule language — **at the paper test across the main paths**. Where the base below names a part of the system's forms, it points to the draft |
| **Its conformance suite** | The standard's forms: the standard's conformance cases. The system's forms: the example documents of the check, entering with their forms (D-135) |

Where this file and the draft differ, this file wins.

### Principles

| # | Principle | The trap it closes |
|---|---|---|
| 1 | **One document, one module version.** Its head names the modules it uses and the version of every form it uses | An old module stays readable when a form changes |
| 2 | **No JSON number, anywhere.** Numbers, dates, instants, powers, and versions are text, each with one way of writing. `null` is not used | Readers of JSON take numbers as inexact; one value written two ways |
| 3 | **A formula is a tree; the name of an operation is a plain word** (`multiply`, not `×`) | Characters that look alike: `×` and `x`, `−` and `-` |
| 4 | **Structure, not small languages inside text.** A unit is a map of codes and powers, not `"IDR/day"` | A second grammar to read, with its own traps (`a/b·c` is read from the left) |
| 5 | **What has no order is kept without order** — cards, "applies to", labels by language. What has an order is a list — arguments, choices, facts of an example | The fingerprint changing when two cards swap places |
| 6 | **The document keeps what the author wrote, and looks nothing up.** A short name stays a short name; "facts as in" stays a reference. *(Chosen by Fareza, 14 Nov 2026.)* One exception: the value of a fact in an example names its kind | A translator that judges meaning before the fingerprint is taken: a second compiler |
| 7 | **Well formed is not complete.** A half-done draft is a well-formed document; completeness is checked by the compiler | Writing tools that cannot save a draft |
| 8 | **Keys are plain ASCII; text is in the Unicode normal form NFC.** A key written twice is refused | Two texts that look the same with two fingerprints |
| 9 | **"No" and the usual case are left out, never written.** `required`, `many`, `setting`, `repeats`, `narrower`, `as_written`, `late` in an example, `when_new`, `about`, `closes`, `visible`, `closed`, `direct`, `used_by_people`, `propose`, `proposal` appear only as `true`; the mode of a part, the way a reaction is late, the change "direct", and a scale of 1 appear only when not the usual one. *(Added with the system's forms.)* Not for a part where "no" is a statement of its own: `personal`, `open` | One meaning written two ways: `"required": false` beside nothing at all |

### The document

| Part | Content | Example |
|---|---|---|
| `module` | The module's address | `"paper/s1"` |
| `version` | Its version | `"v1"` |
| `forms` | Every form the document uses, with its version. Required | `{"module": "1", "computed": "1", "formula": "1"}` |
| `uses` | The modules it uses, each with its exact version | `{"uniti/item": "v1"}` |
| `content` | The cards, by name. Every card names its `form` | `{"Rental": {"form": "concept"}}` |
| `applies_to` | By concept, then by property; `required` where it is | `{"Rental": {"item": {"required": true}}}` |

Forms of version 1 — the standard's: `module`, `concept`, `property`, `choice_list`, `choice`, `applies_to`, `computed`, `helper`, `constraint`, `contribution`, `example`, `formula`. The system's: `setting`, `action_kind`, `reaction`, `outgoing_mapping`, `incoming_mapping`, `read_rule`, `agent_workflow`; the extensions of the rule language, each a form of its own: `iterate`, `text_operations`, `functions`, `order_and_filter`, `action_parts`, `ordered_choices`.

**A form used is a form stated.** A document that holds a card of a form, "applies to", the mark for settings, an example that names a kind of action, an example of the kind `react`, an example of a message, an example of the kind `sees`, a message with closed parts, or an example of the kind `agent`, without stating that form, is refused. So is a form or a version the reader does not know: it is never guessed.

### Values

A value is an object with exactly one kind.

| Kind | Written | Example |
|---|---|---|
| Number | Digits and a point; `-` for negative; no thousands mark, no zero to spare. A unit is a map from code to power | `{"number": "50000", "unit": {"IDR": "1", "day": "-1"}}` |
| Percent | The number before the sign; it means that number divided by 100 | `{"percent": "5"}` |
| Text | With its language, if it names one | `{"text": "Tent", "lang": "en"}` |
| Yes or no | | `{"yes_no": true}` |
| Date | ISO 8601 | `{"date": "2026-10-06"}` |
| Instant | ISO 8601, to the second, always with its offset | `{"instant": "2026-10-06T09:00:00+07:00"}` |
| In an example only: choice, entity, concept | The name as written | `{"choice": "paid"}`, `{"entity": "tent"}`, `{"concept": "Item"}` |

A unit code is spelled as the standard's notation spells it, in the singular: `day`, not `d` and not `days`.

### Cards

Parts every card may have: `label` and `definition` (by language), `includes`, `excludes`, `note` (by language, each a list), `bridges` (a list of `relation` and `target`).

| `form` | Its own parts |
|---|---|
| `concept` | `parent` |
| `property` | `type` (a value type), `personal`; the system's: `setting`, `default` ([below](../../../test/Q-15-module-format/format.md#the-mark-for-settings)) |
| `choice_list` | `kind` (`open`, `closed`, `code`), `choices` (a list, in order); the system's: `ordered` ([below](../../../test/Q-15-module-format/format.md#ordered-choices)) |
| `choice` | `list` — the open list of another owner it is added to |
| `computed` | `concept`, `parameters`, `result` (a value type), `open`, `personal`, `formula` |
| `helper` | `concept` (if it has one), `parameters`, `result`, `formula` |
| `constraint` | `concept`, `message` (by language), `formula` |
| `contribution` | `to` (`concept` and `property`), `formula` |
| `example` | See [below](#examples) |
| `action_kind` | The system's. See [below](../../../test/Q-15-module-format/format.md#the-kind-of-action) |
| `reaction` | The system's. See [below](../../../test/Q-15-module-format/format.md#the-reaction) |
| `outgoing_mapping`, `incoming_mapping` | The system's. See [below](../../../test/Q-15-module-format/format.md#the-mappings) |
| `read_rule` | The system's. See [below](../../../test/Q-15-module-format/format.md#the-read-rule) |
| `agent_workflow` | The system's. See [below](../../../test/Q-15-module-format/format.md#the-agent-workflow) |

**The letters of a name** are the standard's, by the kind of the card (`form/02` §2.4, ADDRESS-2): a concept and a choice list start with a capital, then letters and digits; a property, a choice, a calculation rule, and an example are written in small letters, digits, and underscores, starting with a letter; a choice of a code list is its code, letters and digits. A name that breaks them is refused. *(Added 18 Nov 2026, D-137: missing from the draft, found by the small compiler.)* The names of the system's cards are not the standard's to rule; the draft sets none.

A **value type**: `type` — `text`, `number`, `yes_no`, `date`, `instant`, `choice`, `reference`; for a helper also `collection`, `record`, `range` —, `to` (the concept or the list), `quantity` (a map from quantity to power), `direction`, `many`.

### Formulas

Every node is an object with its `op`. A number written in a formula is never negative: `−5` is `negate` of `5`, as the notation reads it.

| `op` | Parts | In the notation |
|---|---|---|
| `value` | `value` | `50,000 IDR/day`, `5%`, `"text"`, `yes`, `6 Oct 2026` |
| `name` | `name` | A local name, a choice, or a unit — decided by the compiler |
| `this`, `T`, `this_action`, `contributions` | — | The same words |
| `reader`, `question_time` | — | The system's, in the condition of [a read rule](../../../test/Q-15-module-format/format.md#the-read-rule) only; `question_time` also in what [a workflow](../../../test/Q-15-module-format/format.md#the-agent-workflow) may see. No notation |
| `subject`, `subject_key` | — | The system's, in what [a workflow](../../../test/Q-15-module-format/format.md#the-agent-workflow) may see only. No notation |
| `get` | `from`, `name`, `args` (if called with arguments) | `x.s`, `x.s(…)` |
| `call` | `name`, `args`, `named` | A core operation: `sum(k, x: x.amount)`, `split(r, step: 1 month)` |
| `helper` | `name`, `args` | `scale(list, 2)` |
| `negate`, `not` | `x` | `−x`, `not x` |
| `add`, `subtract`, `multiply`, `divide` | `a`, `b` | `+`, `−`, `×`, `÷` |
| `equal`, `not_equal`, `less`, `at_most`, `greater`, `at_least`, `in` | `a`, `b` | `=`, `≠`, `<`, `≤`, `>`, `≥`, `in` |
| `and`, `or` | `a`, `b` | The same words |
| `if` | `condition`, `then`, `else` | `if … then … else …` |
| `with` | `record`, `name`, `value` | `r with a = 1` |
| `let` | `name`, `value`, `body` | `let x = …`, then the rest |
| `record` | `parts`, a list of `name` and `value` | `{a: 1, b: 2}` |
| `list` | `members` | `[a, b]` |

An argument of a core operation is a node, a **binding** — `{"bind": ["x"], "body": …}` for `x: …` —, or a **unit** — `{"unit": {"day": "1"}}`. Named arguments: `by`, `of`, `in`, `to`, `order_by`, `initial`, `step`; the system's extensions add `descending`, `until`, `limit`, `from`, `count`, `with`.

```json
{"op": "multiply",
 "a": {"op": "get", "name": "daily_rate",
       "from": {"op": "get", "name": "item", "from": {"op": "this"}}},
 "b": {"op": "call", "name": "span",
       "args": [{"op": "get", "name": "term", "from": {"op": "this"}}, {"unit": {"day": "1"}}]}}
```

is `this.item.daily_rate × span(this.term, day)`.

**The standard's rules on what is written** hold for the document as for the notation *(added 18 Nov 2026, D-137: the draft accepted about 85 documents of the corpus that the standard's reader refuses; found by the small compiler)*. Each is checked where its kind belongs (principle 7):

| Rule | Source | Well formed: what is written | Complete: the compiler |
|---|---|---|---|
| A name in a formula, after a dot, of a record part, and in "applies to" is written as the notation writes a name; a local name — a parameter, a binding, `let` — in small letters, digits, and underscores, starting with a letter; neither is a word of the notation or the name of an operation | appendix A §2.5, §2.7 | ✓ | |
| The parts of a record have different names | the reference reader; appendix A §2.6 does not say it — a hole of the standard's text | ✓ | |
| A call writes no argument its form does not take, and none of the wrong kind; the first argument of `history` is a `get` | NOTATION-15 | ✓ | |
| A call writes every argument its form requires, the precision `to` of a function included | NOTATION-15 | | ✓ |
| A value type: `to` with a reference or a choice and only then; `quantity` and `direction` only with a number; a number of a property or a computed rule has a direction (a helper's need not); a quantity is `money`, `duration`, `mass`, or `length` | appendix A §2.8, CONCEPT-5 | ✓ | |
| The address of the module and of the modules used: two parts of small letters, digits, and hyphens; a version without spaces | NOTATION-16 | ✓ | |
| The target of a bridge is the address of a card (`module/Name`) or an IRI | RELATION-8 | ✓ | |
| A unit has a code above the line: `{}` and a unit of powers below the line only are not written | appendix A §2.4 | ✓ | |
| A name is used once in a module: cards and the choices of its lists alike | ADDRESS-3 | ✓ | |
| A rule has its formula; a computed rule and a helper name their result; a computed rule and a constraint name their concept; a computed rule says open or closed; a contribution names what it adds to; a choice names its list; a property has its type | appendix A §2.8, CALC-4 | | ✓ |

The measure is the standard's reader itself: every document of the corpus that the compiler takes — well formed, then complete — the reader reads, and every one it refuses the reader refuses ([`test/Q-15-compiler/`](../../../test/Q-15-compiler/README.md), `tool/agreement.py`).

### Examples

| Part | Content |
|---|---|
| `kind` | `compute`, `accept`, `reject`, as the standard names them; the system's: `call`, `react`, `message_in`, `message_out`, `answer`, `sees`, `agent` |
| `title`, `explanation`, `domain` | As the standard names them |
| `zone` | The default zone, as an offset: `"+07:00"` |
| `status`, `reason`, `replaced_by` | For an example that is replaced |
| `facts` | `as_in` (another example), or `recorded` (for all rows); `rows`, a list of facts |
| `action` | `recorded`, `actor`, `approver`, `facts`, and its `result`; the system's: `action_kind`, the kind of action it names, and with it a `reason`; `task` and `on_behalf_of`, two entities by name ([reading the action](../../../test/Q-15-module-format/format.md#reading-the-action)) |
| `call` | The system's: a call of a kind of action, with its result ([below](../../../test/Q-15-module-format/format.md#the-example-of-a-kind-of-action-a-call)) |
| `steps` | The system's: the steps of an example of a reaction, each with the firings it sets off ([below](../../../test/Q-15-module-format/format.md#the-example-of-a-reaction-steps)) |
| `message`, `send`, `result` | The system's: a message received, a decision to send, and what the message becomes ([below](../../../test/Q-15-module-format/format.md#the-examples-of-a-mapping)) |
| `reader`, `read_at` | The system's: who reads, and when, in an example of the kind `sees` ([below](../../../test/Q-15-module-format/format.md#the-example-of-a-read-rule-sees)) |
| `tasks`, `attempts` | The system's: the tasks of agents, and what they try, in order, in an example of the kind `agent` ([below](../../../test/Q-15-module-format/format.md#the-example-of-a-workflow-agent)) |
| `questions` | A list; each has `entity`, `property`, `args`, `T`, `R`, and its `result`. In an example of the kind `sees`: no `args`, `property` may be left out, and the result is visible or closed |

A **fact**: `label`, `entity`, `property`, `value`, `valid`, and where written `recorded`, `kind` (`replacement`, `ending`, `correction`, `retraction`, `redaction`) with its `target`. A time is a date or an instant; a date where an instant is expected means the start of that day in the example's zone, as the standard says (appendix A §2.9; VALUE-10).

**Every fact has a label** *(agreed with Fareza, 14 Nov 2026)*, so that a writing tool reaches a fact by name, not by its place in the list. The facts stay a list: their order is the order they are loaded in. A label is written twice in no example. The standard's notation makes a label optional; the translator names a fact written without one after its example — `three_nights_1`, `three_nights_2`.

A **result** is one of: `{"value": …}` (a formula node), `{"empty": true}`, `{"not_computable": "not single"}`, `{"accepted": true}`, `{"rejected_by": "no_overlap", "entity": "r2", "at": "2026-10-12"}`.


### One writing, and the fingerprint

- **The canonical form** follows RFC 8785 (JSON Canonicalization Scheme; informational, June 2020; checked 14 Nov 2026 at [rfc-editor.org](https://www.rfc-editor.org/rfc/rfc8785)): no space between tokens, the keys of every object sorted, text as it is, UTF-8. Its two hard parts never arise here: the writing of numbers (principle 2) and the order of keys beyond ASCII (principle 8). RFC 8785 keeps text as it is and does not normalise it; the normal form NFC is this draft's own rule.
- **The fingerprint** is SHA-256 over the canonical form. *An assumption of the draft, kept:* no other hash has been chosen.
- **In a file** a document is kept sorted and indented, for people and for git. The fingerprint is always computed over the canonical form, never over the file.

### What the document does not keep

Only ways of writing, never meaning: comments; line breaks and spacing; the thousands comma; `Oct` or `October`; `day` or `days`; `WIB` or `UTC+7`; the order of cards; a rule written in the short form or in the full form with no parts; that a fact of an example was written without a label. One more comes from the reference calculator, not from this format: a quantity written `money/money` is read as a quantity with nothing left, so the document cannot tell it from `duration/duration` — nor can the calculator.
