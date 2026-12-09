# The module document — draft format

*D-152 (24 Nov 2026): **the base of this draft — from Principles to Examples, and One writing and the fingerprint — entered the specification** as [the module text format](../../spec/3-components/c2-model-store/12-module-text-format.md), which wins where the two differ; the sections of the system's forms stay a draft, each entering with the design of the component that owns it.* *A draft of the check [Q-15-module-format](README.md), not specification: the format enters the specification only after it has proved itself and Fareza asks ([the graph's shape](../../spec/3-components/c2-model-store/02-shape.md#module-text), guard 2). This file covers the standard's forms and, of the system's own forms, [the mark for settings](#the-mark-for-settings), [the kind of action](#the-kind-of-action), [the extensions of the rule language](#the-extensions-of-the-rule-language), [the reaction](#the-reaction), [the mappings](#the-mappings), [the read rule](#the-read-rule), and [the agent workflow](#the-agent-workflow): all seven of the system's forms.*

One document is one version of one module, in JSON. The program in [`tool/document.py`](tool/document.py) checks every rule of this file that is about form.

## Principles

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

## The document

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

## Values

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

## Cards

Parts every card may have: `label` and `definition` (by language), `includes`, `excludes`, `note` (by language, each a list), `bridges` (a list of `relation` and `target`).

| `form` | Its own parts |
|---|---|
| `concept` | `parent` |
| `property` | `type` (a value type), `personal`; the system's: `setting`, `default` ([below](#the-mark-for-settings)) |
| `choice_list` | `kind` (`open`, `closed`, `code`), `choices` (a list, in order); the system's: `ordered` ([below](#ordered-choices)) |
| `choice` | `list` — the open list of another owner it is added to |
| `computed` | `concept`, `parameters`, `result` (a value type), `open`, `personal`, `formula` |
| `helper` | `concept` (if it has one), `parameters`, `result`, `formula` |
| `constraint` | `concept`, `message` (by language), `formula` |
| `contribution` | `to` (`concept` and `property`), `formula` |
| `example` | See [below](#examples) |
| `action_kind` | The system's. See [below](#the-kind-of-action) |
| `reaction` | The system's. See [below](#the-reaction) |
| `outgoing_mapping`, `incoming_mapping` | The system's. See [below](#the-mappings) |
| `read_rule` | The system's. See [below](#the-read-rule) |
| `agent_workflow` | The system's. See [below](#the-agent-workflow) |

**The letters of a name** are the standard's, by the kind of the card (`form/02` §2.4, ADDRESS-2): a concept and a choice list start with a capital, then letters and digits; a property, a choice, a calculation rule, and an example are written in small letters, digits, and underscores, starting with a letter; a choice of a code list is its code, letters and digits. A name that breaks them is refused. *(Added 18 Nov 2026, D-137: missing from the draft, found by the small compiler.)* The names of the system's cards are not the standard's to rule; the draft sets none.

A **value type**: `type` — `text`, `number`, `yes_no`, `date`, `instant`, `choice`, `reference`; for a helper also `collection`, `record`, `range` —, `to` (the concept or the list), `quantity` (a map from quantity to power), `direction`, `many`.

## Formulas

Every node is an object with its `op`. A number written in a formula is never negative: `−5` is `negate` of `5`, as the notation reads it.

| `op` | Parts | In the notation |
|---|---|---|
| `value` | `value` | `50,000 IDR/day`, `5%`, `"text"`, `yes`, `6 Oct 2026` |
| `name` | `name` | A local name, a choice, or a unit — decided by the compiler |
| `this`, `T`, `this_action`, `contributions` | — | The same words |
| `reader`, `question_time` | — | The system's, in the condition of [a read rule](#the-read-rule) only; `question_time` also in what [a workflow](#the-agent-workflow) may see. No notation |
| `subject`, `subject_key` | — | The system's, in what [a workflow](#the-agent-workflow) may see only. No notation |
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

The measure is the standard's reader itself: every document of the corpus that the compiler takes — well formed, then complete — the reader reads, and every one it refuses the reader refuses (`test/Q-15-compiler`, `tool/agreement.py`).

## Examples

| Part | Content |
|---|---|
| `kind` | `compute`, `accept`, `reject`, as the standard names them; the system's: `call`, `react`, `message_in`, `message_out`, `answer`, `sees`, `agent` |
| `title`, `explanation`, `domain` | As the standard names them |
| `zone` | The default zone, as an offset: `"+07:00"` |
| `status`, `reason`, `replaced_by` | For an example that is replaced |
| `facts` | `as_in` (another example), or `recorded` (for all rows); `rows`, a list of facts |
| `action` | `recorded`, `actor`, `approver`, `facts`, and its `result`; the system's: `action_kind`, the kind of action it names; a `reason`, on any action (*since D-159*); `task` and `on_behalf_of`, two entities by name ([reading the action](#reading-the-action)) |
| `call` | The system's: a call of a kind of action, with its result ([below](#the-example-of-a-kind-of-action-a-call)) |
| `steps` | The system's: the steps of an example of a reaction, each with the firings it sets off ([below](#the-example-of-a-reaction-steps)) |
| `message`, `send`, `result` | The system's: a message received, a decision to send, and what the message becomes ([below](#the-examples-of-a-mapping)) |
| `reader`, `read_at` | The system's: who reads, and when, in an example of the kind `sees` ([below](#the-example-of-a-read-rule-sees)) |
| `tasks`, `attempts` | The system's: the tasks of agents, and what they try, in order, in an example of the kind `agent` ([below](#the-example-of-a-workflow-agent)) |
| `questions` | A list; each has `entity`, `property`, `args`, `T`, `R`, and its `result`. In an example of the kind `sees`: no `args`, `property` may be left out, and the result is visible or closed |

A **fact**: `label`, `entity`, `property`, `value`, `valid`, and where written `recorded`, `kind` (`replacement`, `ending`, `correction`, `retraction`, `redaction`) with its `target`. A time is a date or an instant; a date where an instant is expected means the start of that day in the example's zone, as the standard says (appendix A §2.9; VALUE-10).

**Every fact has a label** *(agreed with Fareza, 14 Nov 2026)*, so that a writing tool reaches a fact by name, not by its place in the list. The facts stay a list: their order is the order they are loaded in. A label is written twice in no example. The standard's notation makes a label optional; the translator names a fact written without one after its example — `three_nights_1`, `three_nights_2`.

A **result** is one of: `{"value": …}` (a formula node), `{"empty": true}`, `{"not_computable": "not single"}`, `{"accepted": true}`, `{"rejected_by": "no_overlap", "entity": "r2", "at": "2026-10-12"}`.

## The system's forms

Drafted from the decisions of [the graph](../../spec/3-components/c2-model-store/README.md), and from the discussions with Fareza on 14 Nov 2026. The yardstick is what the system needs; the standard is kept where it defines a result. What is new against the decisions is marked **new**; it enters the specification only if Fareza asks.

### The mark for settings

*Entered the specification at the paper test across the main paths (D-161): [the format](../../spec/3-components/c2-model-store/12-module-text-format.md#three-of-the-systems-forms). Where the two differ, the specification wins; the holes below are decided there (D-159, D-160), or pointed to their owners (D-161).*

Two parts of the property card ([settings](../../spec/3-components/c2-model-store/06-settings.md), D-79). A document that uses either states the form `setting`.

| Part | Content | Example |
|---|---|---|
| `setting` | The mark. Written only as `true` | `"setting": true` |
| `default` | The default value: a fixed value, or a choice by name. May be left out — a setting per entity has none | `{"number": "10000000", "unit": {"IDR": "1"}}`, `{"choice": "policy_a"}` |

That the default fits its property, and that a computed property is no setting, is the compiler's to check.

### The kind of action

A card of the form `action_kind` ([kinds of action](../../spec/3-components/c2-model-store/04-vocabulary.md#kinds-of-action), D-71, D-81, D-85). It states **what is recorded together**, and judges nothing.

| Part | Content |
|---|---|
| `label`, `definition`, and the other parts of every card | As on every card |
| `entities` | **The entities of the action, each under a name.** The decision's part "entities created or touched" |
| `given` | **The parts the caller gives**, each under the name the caller uses |
| `fixed` | **The facts always stated**, by entity, then by property |
| `reason_required` | The call must give a reason — decided for "change a setting" (D-79). A call that corrects or retracts needs one in any case ([the rule](#from-a-call-to-facts)) |
| `as_written` | **New.** The facts are given by the caller as written; the card declares no entities, parts, or fixed facts. See [below](#a-kind-whose-facts-are-given-as-written) |

**An entity of the action**

| Part | Content |
|---|---|
| `concept` | Its concept. An existing entity may always be of a concept below it (CONCEPT-12) |
| `which_concept` | **New.** Instead of `concept`: `any` — an existing entity of any concept. For a generic kind, only in the configuration layer (D-85), beside `which_property` |
| `narrower` | **New.** For an entity that may be created: the caller may name a concept below `concept`, and the new entity is of that one |
| `is` | `new` — created by the action; `existing` — named by the caller; `existing_or_new` — found, or created in the same action (the mapping change "find or create", D-89) |
| `repeats` | It may be given any number of times: the lines of an order. Decided as "a repeating group" (D-81) |
| `within` | For an entity that repeats: the entity each one belongs to. **New:** this lets repeating entities nest — the dishes of an order, the extras of a dish |

- **A line is an entity**, with its own facts, since the system needs it so: a single line can be corrected, has its own history, and is referred to by a delivery or an invoice line.
- The word "role" is not used for this: in the standard a role is what an entity is for a time, such as a customer (CONCEPT-13).
- **Why `narrower`.** "Register a party" serves a person and an organization alike; without it, one kind of action per narrower concept — and one tool each for agents. A part may be a property of a narrower concept only (a date of birth); given to an entity of another, the standard's own rule rejects the action (CONCEPT-6). The kind of action still judges nothing.

**A part given by the caller**

| Part | Content |
|---|---|
| `entity` | The entity of the action it is about |
| `property` | The property it gives a value to |
| `which_property` | Instead of `property`: the caller names the property — `setting`, only one with the mark, or `any`. A generic kind, only in the configuration layer (D-85) |
| `required` | The caller must give it, for every one of its entity |
| `many` | **New.** The caller gives a list of values, not one. A value is in the list once |
| `mode` | **New.** How the value enters; see below |

**A fixed fact** has a `value` and a `mode`. A fixed fact that speaks of an entity that repeats is stated once for each of them. This is how a line is tied to its order, by the declaration and not by the caller.

| `value` | Content |
|---|---|
| A fixed value, or `{"choice": …}` | The same in every call |
| `{"entity": …}` | Another entity of the action |
| `{"call": "actor"}` | **New.** The actor of the call |
| `{"call": "responsible"}` | **New.** The one responsible: the approver if the call names one, otherwise the actor. Where an agent acts, "approved by" holds the person |

- **Copied, never computed.** A kind of action works nothing out; a computed value is not a fact.
- **Not a second copy of the provenance.** The actor of an action says who testified, and changes when another corrects the fact. "Approved by" is a fact about the world, readable by any rule; the actor of an action is readable only inside a constraint (CALC-40).
- **No time is offered.** The recorded time is given by the write gate when the action takes its place, and is on the action already; since when a value has been in force is read with `history` (`form/06-calculation-rules.md` §2.5).

**The mode** — **new**; the decision knew only "stated".

| `mode` | Meaning | Example |
|---|---|---|
| left out | **Set**: this is the value from now on. For a property with many values, the list given is its values from now on | Status = approved; the roster of a team |
| `add` | **Add**: one more value of a property with many values; the others stay | A member joins a team |
| `end` | **End**: the value stops being true | A member leaves; a shipment's driver is released |
| `correct` | **Correct**: the value in force was never true; this one was, all along | A lead recorded by mistake; "restore the previous value" (D-76) |
| `retract` | **Retract**: the value in force was never true, and nothing takes its place | A member entered on the wrong team |

With `correct` and `retract`, an agent — which acts only through kinds of action (D-71) — has a way to repair a typing mistake.

```json
"record_order": {
  "form": "action_kind",
  "label": {"en": "Record an order"},
  "entities": {
    "order": {"concept": "SalesOrder", "is": "new"},
    "line":  {"concept": "OrderLine", "is": "new", "repeats": true, "within": "order"}
  },
  "given": {
    "customer": {"entity": "order", "property": "customer", "required": true},
    "item":     {"entity": "line", "property": "item", "required": true},
    "quantity": {"entity": "line", "property": "quantity", "required": true}
  },
  "fixed": {
    "order": {"status": {"value": {"choice": "draft"}}},
    "line":  {"order": {"value": {"entity": "order"}}}
  }
}
```

```json
"register_party": {
  "form": "action_kind",
  "entities": {"party": {"concept": "Party", "is": "new", "narrower": true}},
  "given": {
    "name":       {"entity": "party", "property": "name", "required": true},
    "birth_date": {"entity": "party", "property": "birth_date"},
    "tax_number": {"entity": "party", "property": "tax_number"}
  }
},
"approve_purchase": {
  "form": "action_kind",
  "entities": {"purchase": {"concept": "Purchase", "is": "existing"}},
  "fixed": {"purchase": {
    "status":      {"value": {"choice": "approved"}},
    "approved_by": {"value": {"call": "responsible"}}
  }}
},
"set_members": {
  "form": "action_kind",
  "entities": {"team": {"concept": "Team", "is": "existing"}},
  "given": {"members": {"entity": "team", "property": "members", "required": true, "many": true}}
}
```

### From a call to facts

**New** *(agreed with Fareza, 14 Nov 2026)*. Which facts a call records is fixed by the declaration, the call, and what is in force when the action takes its place. Which part of the system carries the rule out is [not decided](#holes-of-the-systems-forms); the facts are the same either way.

**One valid time for the whole call**, a date or an instant, given by the caller. Tried on paper on thirteen cases — sales, a restaurant, inventory, payroll, logistics, finance, a clinic, rental, insurance, subscriptions, projects, hiring, payments; twelve need no more. The thirteenth — a courier reporting several deliveries, each with its own hour — is served by several actions in one request, as decided for the write gate (D-93).

| Mode | A property with one value | A property with many values |
|---|---|---|
| set | No value in force: a statement. Otherwise a replacement of the value in force | The list given: an ending for every value in force that is not in it, a statement for every value in it that is not in force. A value in both is not touched |
| `add` | Not allowed | A statement |
| `end` | An ending of the value in force | An ending of every fact in force with that value; with no value given — a fixed fact — of every value in force |
| `correct` | A correction of the value in force | Not allowed: the wrong value is retracted, and the right one added |
| `retract` | A retraction of the value in force | A retraction of every fact in force with that value |

1. **A part not given records nothing.**
2. **A part given, and every fixed fact, records a fact — also when its value is the one in force.** Otherwise "approve an order" called twice would pass in silence, and what follows an approval would run twice. Recorded, a constraint judges it. The standard accepts a replacement with the same value (run).
3. **Nothing in force to end, correct, or retract: the call is refused.**
4. **"In force" is read at the valid time of the call**, as known at the action's place in the order — the words of FACT-14. A value learned later, between two known values, replaces the one in force then, and leaves the later one in place (`form/01-facts.md` §2.5, third example; run).
5. **A correction or a retraction takes the valid time of the fact it targets**; the valid time of the call only says which fact is meant.
6. **A call that corrects or retracts names a reason** (FACT-21), whether or not the card says `reason_required`.
7. **A new entity's type** is a statement with the valid time of the call.
8. On a property with one value, `end` and `retract` are fixed facts: there is no value for the caller to give.

The compiler checks what needs the property: `add` only for many values; `correct` only for one; set on many values only with `many`.

**Two results of the standard to know** — both run on the reference calculator:

- **Two values of one property on one date, both by date, are rejected** (FACT-10): an order recorded and approved on the same day, each with the date as its valid time. With the second valid time to the second, accepted. So a caller that names no time should be given "now" to the second — a principle for the outside doors, not decided here.
- **The same value added twice to a property with many values is read as two members.** The kind of action judges nothing, so the guard is a constraint of the module.

### A kind whose facts are given as written

**New.** For an action whose facts cannot be declared ahead: "merge entities" corrects every reference to the record that goes, however many there are (D-96). The card has `as_written`, and no `entities`, `given`, or `fixed`. Its example is an ordinary `action` that names the kind, and may carry a `reason`.

- Only in the configuration layer, as the generic kinds; with a reason and a person present, as decided for the merge (D-96).
- **Its fence is weaker than that of any other kind**: nothing in the form says which facts belong to it. See the [holes](#holes-of-the-systems-forms).

### The example of a kind of action: a call

An example of the kind `call` — decided as "a call → the facts recorded" ([examples](../../spec/3-components/c2-model-store/05-rules-and-examples.md), D-77). It may have starting `facts` and `questions`, as the other kinds; the questions are asked after the call.

| Part of `call` | Content |
|---|---|
| `action_kind` | The kind called |
| `recorded`, `actor`, `approver`, `reason` | As for an action |
| `valid` | The valid time of the call |
| `entities` | By the name of the entity, a list of those given. Each has its `id` — the local name the example uses, also for one that is created —, `given` (the parts, by name; a list for a part with `many`), `within` (the `id` it belongs to, where the entity above it repeats), `new` where an entity that may be found or created is created, and `concept` where the caller names a narrower one |
| `result` | `{"recorded": [ … ]}` — **exactly** the facts recorded, no more and no fewer, their order not compared; or `{"rejected_by": …}` with `entity` and `at`, as for an action. **New:** the rejection — the way to prove a status flow, which is a kind of action plus one constraint ([paper test A](../../appendix/graph-paper-test-a.md), F7) |

**A fact recorded** is written at the level of meaning: `entity`, `property`, `value`, and one mark where the fact is not a plain value — `added`, `ended`, `corrected`, `retracted`. It does not say which earlier fact is replaced: the caller need not know, and the example need not either. [The rule](#from-a-call-to-facts) says it. **A fact that ends or retracts the value of a property with one value carries no `value`**: the value in force is the one that ends. Of a property with many values, it carries the value that ends, since that says which. *(Added 18 Nov 2026, D-137: the draft was silent, found by the blind check.)*

```json
"a_new_roster": {
  "form": "example", "kind": "call",
  "facts": {"recorded": "2026-10-01", "rows": [
    {"label": "t",  "entity": "support", "property": "type", "value": {"concept": "Team"}, "valid": "2026-10-01"},
    {"label": "m1", "entity": "support", "property": "members", "value": {"entity": "ana"}, "valid": "2026-10-01"},
    {"label": "m2", "entity": "support", "property": "members", "value": {"entity": "budi"}, "valid": "2026-10-01"}]},
  "call": {
    "action_kind": "set_members",
    "recorded": "2026-10-12T09:00:00+07:00", "actor": "eva", "valid": "2026-10-12",
    "entities": {"team": [{"id": "support", "given": {"members": [{"entity": "budi"}, {"entity": "citra"}]}}]},
    "result": {"recorded": [
      {"entity": "support", "property": "members", "value": {"entity": "ana"}, "ended": true},
      {"entity": "support", "property": "members", "value": {"entity": "citra"}, "added": true}]}
  }
}
```

Budi is on both lists, so no fact is recorded about Budi: a member since 2020 stays a member since 2020.

Whole documents: [`samples/system/`](../../spec/conformance/module-text/system/demo.team@v1.json).

### Holes of the system's forms

Details the format needs and no decision gives. Not decided here. *Worked through with Fareza on 14 Nov 2026 and closed in this draft:* the valid time of a call and the rule from a call to facts; several values in one call; generic kinds and kinds that correct or retract; a new entity of a narrower concept; a fixed value copied from the call.

| # | Hole | Belongs to |
|---|---|---|
| 1 | **Which part of the system turns a call into facts**, and makes the identifier of a new entity. Two ways, each with a decision behind it: at the outside door, before the gate, which accepts or rejects and never repairs (D-92) — two calls at once then give a rejection to send again; or inside the gate at the action's place in the order, as "find or create" is (D-96). The facts are the same either way | The outside doors; the write gate |
| 2 | **The valid time when the caller names none.** "Now" to the second avoids the rejection of two values on one date. *Answered by D-196:* given by the write gate, equal to the recorded time ([C6](../../spec/3-components/c6-doors-in.md#writing-in)) | The outside doors |
| 3 | **Facts stated only when an entity is created** — its outside number, a starting status — and a part required only then. *For a mapping, closed in the draft by `when_new` ([the mappings](#the-incoming-mapping)); for a person's call, the caller says `new`.* A message that arrives late and is valid before the entity an earlier message created: its reference is not valid at that time, and the action is rejected (VALUE-16; run with the mappings) | Kinds of action |
| 4 | **The fence of a kind as written.** Nothing checks that the facts given belong to the kind and are no more than it — a merge with a change of salary slipped in. The person present is the only guard | The write gate; the base modules |
| 5 | **Which generic kinds the base modules hold** beside the two decided — "correct a value" for any property would give agents one tool for typing mistakes | The base modules |
| 6 | **Not written by any kind of action:** moving the valid time of a fact; several fixed values of one property with many values. The general door, or a kind as written, serves | Kinds of action |
| 7 | **The same value twice in a property with many values** is two members by the standard. Whether the system should refuse it by itself | Kinds of action; a candidate finding on the standard |
| 8 | **Hints for the doors** — names, grouping, descriptions for agents — are parked ([§2](../../spec/2-architecture.md), parked from the joint session), so the card holds none. *Answered by D-195:* no form of their own at first ([C6](../../spec/3-components/c6-doors-in.md#the-shape-of-the-doors)) | The outside doors |
| 9 | **A label must be unique along "facts as in"**, also across modules; the check here sees one example at a time | The compiler |

### The extensions of the rule language

*Entered the specification at the paper test across the main paths (D-161): [the format](../../spec/3-components/c2-model-store/12-module-text-format.md#three-of-the-systems-forms). Where the two differ, the specification wins; the holes below are decided there (D-159, D-160), or pointed to their owners (D-161).*

From [calculation rules and constraints](../../spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints) (D-73, D-89), [values](../../spec/3-components/c2-model-store/04-vocabulary.md#values) (D-78, ordered choices), and [honest answers](../../spec/3-components/c3-evaluator.md#honest-answers) (D-102, the two reason kinds). Shown to Fareza as cards on 14 Nov 2026, with ten holes and an answer proposed for each; agreed the same day. The names, the call forms, and those ten answers are **new**, and stay in this draft.

**The frame.** Nothing new in the shape of a formula.

- An operation the system adds is a `call`, written as a core operation is. It has a way of being written in the notation, so its formula has a view.
- **Each extension is a form of its own, with its version**, stated in `forms` by the document that uses it. A document that states none of them uses the standard's operations only.
- A new operation is refused where its form is not stated. A reader that does not know a form refuses the document; it never guesses.

| Form | What it adds |
|---|---|
| `iterate` | The operation `iterate` |
| `text_operations` | `length`, `cut`, `join`, `contains`, `text` |
| `functions` | `root`, `exp`, `ln`, `sin`, `cos`, `atan`, `pi` |
| `order_and_filter` | `filter`; the named argument `descending` of `fold` |
| `action_parts` | `kind`, `task`, `on_behalf_of` read on `this_action`; `task` and `on_behalf_of` in the action of an example |
| `ordered_choices` | The mark `ordered` of a choice list |

#### Repeat until

`iterate(initial: a, step: s: …, until: s: …, limit: 30)` — level 4, bounded iteration.

| Part | Content |
|---|---|
| `initial` | The starting state: any value, also a record |
| `step` | A binding of one name: the next state from the state |
| `until` | A binding of one name: yes or no, asked of the state |
| `limit` | The most steps taken. **A whole number more than zero, written in the formula as a fixed value** — never computed, never a setting |

1. The condition is asked of the starting state first: where it holds, no step is taken.
2. The result is the first state for which the condition holds.
3. Where the condition does not hold after `limit` steps, the result is **not computable: limit of steps reached** — never the last state.

```json
{"op": "call", "name": "iterate", "args": [], "named": {
   "initial": {"op": "value", "value": {"number": "1"}},
   "step":  {"bind": ["n"], "body": {"op": "add", "a": {"op": "name", "name": "n"},
                                     "b": {"op": "value", "value": {"number": "1"}}}},
   "until": {"bind": ["n"], "body": {"op": "at_least",
               "a": {"op": "multiply", "a": {"op": "get", "name": "payment", "from": {"op": "this"}},
                                       "b": {"op": "name", "name": "n"}},
               "b": {"op": "get", "name": "principal", "from": {"op": "this"}}}},
   "limit": {"op": "value", "value": {"number": "600"}}}}
```

is `iterate(initial: 1, step: n: n + 1, until: n: this.payment × n ≥ this.principal, limit: 600)`.

**Exact fractions swell in an iteration** *(measured 14 Nov 2026, Python's exact fractions)*. Newton's step for the root of 2, `(x + 2 ÷ x) ÷ 2`, with nothing rounded: the denominator has about 391 digits after 10 steps, 401,369 after 20, and 1.6 million after 22, which took 12.7 seconds. With the state rounded to 12 decimals in every step: 12 digits after 20 steps. The draft adds no part for this: the author rounds inside the step, and the Studio warns of a step that does not — to be shown again in step 3. A search by halving does not swell: its denominators only double.

#### Text: `length`, `cut`, `join`, `contains`, `text`

| Operation | Result |
|---|---|
| `length(t)` | The number of characters of `t`, **as Unicode numbers them** (code points). A document keeps text in the normal form NFC, so `é` is one; a thumb with a skin tone is two |
| `cut(t, from: 5, count: 4)` | `count` characters of `t`, starting at the character `from`; the first is 1. Beyond the text, a start below 1, or a count below 0: **not computable: outside the domain of the function** — never a shorter text |
| `join(k, with: "-")` | The texts of the collection `k`, in its order, with the text `with` between them. A collection with no order and members that differ: not computable, undefined order |
| `contains(t, part)` | Yes if `part` is found in `t`, character by character. Upper and lower case differ |
| `text(x)` | A number or a date as text, **in the one writing of this document**: `-1500.5`, `2026-10-06`. A number with a unit: not computable, unit mismatch — the author divides by the unit first. A number that does not terminate: not computable, needs rounding |

`text` is **new against the decisions**, which name only the first four *(agreed by Fareza, 14 Nov 2026, as a widening)*: without it a document number or the content of a message cannot be put together. The format of a country — a thousands mark, the name of a month — is content, written in a library from these.

#### Functions with a written precision

`root(x, n, to: p)`, `exp(x, to: p)`, `ln(x, to: p)`, `sin(x, to: p)`, `cos(x, to: p)`, `atan(x, to: p)`, `pi(to: p)`.

1. **The precision `to` is a number more than zero, written in the formula as a fixed value.**
2. **The result is the largest multiple of `to` that is not more than the true value** — as `floor_multiple`, the one rounding of the core. So the result is exact, and the same on every machine.
3. `root(x, n, …)`: `n` is a whole number, 2 or more. The root takes the unit with it: the root of `m²` is in `m`, and `to` is written in that unit. A unit whose powers do not divide by `n`: not computable, unit mismatch.
4. The others take and give a number without a unit. **An angle is a number without a unit, in radians**; degrees are converted with `pi`.
5. Outside the domain — the logarithm of zero or less, an even root of a negative number — the result is **not computable: outside the domain of the function**.

`power(a, n)` of the core stays the way to a whole power. A power that is not whole is `exp(n × ln(a, …), …)`.

#### Descending order, and a filter

| Written | Meaning |
|---|---|
| `fold(k, order_by: x: …, descending: yes, initial: …, step: …)` | The members are gone through in **the exact reverse of the ascending order, the tie-breaker included**. Without `order_by`, on a collection that has an order: from its last member to its first. Written only as `yes`; left out otherwise |
| `filter(k, x: condition)` | The members of `k` for which the condition is yes, **in the order of `k`**; a collection with no order stays without one. For any collection, also groups and records worked out in the rule |

The tie matters: with two receipts on one day, last in first out gives 2,100 when the tie is reversed too, and 1,950 when it is left as it is (an example of `demo.stock`).

#### Reading the action

In a constraint that reads the action, beside `this_action.actor` and `this_action.approver`:

| Written | Gives |
|---|---|
| `this_action.kind` | The kind of action the action names. Compared with a kind by its name, as a choice is: `this_action.kind = approve_order`. The compiler looks the name up |
| `this_action.task` | The task of an agent's action, an entity |
| `this_action.on_behalf_of` | The party the action is on behalf of, an entity; its properties are read as any entity's: `this_action.on_behalf_of.position` |

Each is **empty** where the action carries none: an action through the general door has no kind, a person's own action no task. A comparison with an empty value is not computable, and a constraint that is not computable counts as not met (`form/06` §2.12); so `this_action.kind = approve_order` rejects every action through the general door, an import among them. Guarded with `exists`, as the standard guards the approver.

In an example, the action states them as it states its actor: `"action_kind": "approve_order", "task": "t1", "on_behalf_of": "sam"`.

#### Ordered choices

`"ordered": true` on the card of a **closed** list: its choices are in order as listed, and `<`, `≤`, `>`, `≥` hold between two choices of that list. Written only as `true`. On an open list or a code list it is refused.

#### Holes of the extensions

What the format needs and no decision gives; not decided here.

| # | Hole | Belongs to |
|---|---|---|
| 1 | **The most a limit of steps, and the finest a precision, may be.** Both are written, so both are known at freezing; a frozen rule is never cut by the evaluator, so `limit: 1000000000` or `to: 0.000…1` with a thousand zeros would stop the write gate. Which number, and whether the compiler or a mandatory quality rule refuses | The evaluator; the base modules |
| 2 | **A step that does not round** (above): only a warning in the draft | The Studio; step 3 |
| 3 | **`text` of an instant, a choice, yes or no.** An instant has no one writing without a zone. Refused in the draft. A field of a message takes an instant as it is; the body of an e-mail still needs it ([hole 25 of the mappings](#holes-of-the-mappings)) | Rules |
| 4 | **A text worked out is not normalised again.** Two texts in the normal form, joined, may not be in it; then two texts that look the same differ, and `length` counts one more | Rules |
| 5 | **Upper and lower case**; the language of a joined text when its members differ (none, in the draft) | Rules |
| 6 | **An odd root of a negative number**: computed in the draft (the third root of −8 is −2); a logarithm to another base, a tangent, the other inverse functions: written from the seven | Rules |
| 7 | **`each_merged` and order**: the standard does not say whether the joined collection keeps the order of its parts. `filter` does not rest on it | A candidate finding on the standard |
| 8 | **A rejection does not say whether its constraint was "no" or not computable.** Seen when a fault that read `exists(this_action.actor)` for `exists(this_action.kind)` passed unseen at first: an empty kind is rejected either way | The write gate; the evaluator |
| 9 | **A kind of action of another module, named in a formula**: by its short name, as a choice, in the draft | The compiler |
| 10 | **A message of a constraint that holds values** ([rules](../../spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints), point 7). Not answered by the mappings: the content of a message is computed from facts, and these values come from the trace ([hole 24 of the mappings](#holes-of-the-mappings)) | The evaluator; the write gate |
| 11 | **Two names taken from the notation's own words**: `count` is also an operation, `with` a keyword. The reference reader takes both as named arguments with no change; another name would be plainer | This draft |

### The reaction

*D-193 (1 Dec 2026): **the reaction entered the specification**, changed by D-189 – D-193 — [the module text format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-reaction), which wins.*

A card of the form `reaction` ([reactions](../../spec/3-components/c2-model-store/07-reactions.md#reactions), D-80). It states **what must be done** when its condition becomes yes, and judges nothing. Shown to Fareza as cards on 14 Nov 2026, with seven holes and an answer proposed for each; agreed the same day. The names of the parts and those seven answers are **new**, and stay in this draft.

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card | |
| `concept` | The concept watched | |
| `condition` | A yes/no formula in the ordinary rule language; `this` is the entity watched | |
| `consequence` | **One** thing to do: see below | |
| `once_per` | When it may fire again: `{"period": …}`, an amount of time | Once for each entity, armed again when the condition becomes no |
| `late` | When it is learned that the condition was yes in the past: `fire_marked` or `skip` | Current only |
| `gather` | `window`, an amount of time, and `key`, a formula on `this` | Nothing is gathered |

**The consequence** names exactly one of three:

| Written | Does |
|---|---|
| `{"action_kind": …, "entities": {…}, "given": {…}}` | Calls a kind of action. `entities` gives each entity of the action, and `given` each part, by a formula on `this` |
| `{"mapping": …}` | Sends through an outgoing mapping |
| `{"workflow": …}` | Wakes an agent through a workflow |

1. **When the condition is evaluated is not written**: the compiler derives it (D-80).
2. **An amount of time is written on the card as a fixed value** — a number more than zero with its unit, `{"number": "15", "unit": {"minute": "1"}}` — never computed and never a setting, as the limit of steps is.
3. **`once_per` has no key**: a reaction fires once for each entity it watches. What needs another key watches the concept that carries it. *(Agreed for the draft; the decision names a key and gives it no meaning.)*
4. **Only a reaction that wakes a workflow gathers**: what a group is, is decided for the task of an agent only (D-89).
5. **A formula of the consequence reads `this` and nothing of the firing** — not since when the condition has been yes, nor when that was learned.
6. **A reaction gives each entity of its kind of action once**: no entity that repeats.
7. The name of a mapping or a workflow stays a name, as every name does (principle 6). A mapping so named is [an outgoing mapping](#the-outgoing-mapping), and is about the concept the reaction watches; the form of workflows is [drafted below](#the-agent-workflow).

```json
"raise_price_on_low_margin": {
  "form": "reaction",
  "label": {"en": "Raise the price when the margin is low"},
  "concept": "Item",
  "condition": {"op": "less", "a": {"op": "get", "name": "margin", "from": {"op": "this"}},
                              "b": {"op": "value", "value": {"percent": "8"}}},
  "consequence": {"action_kind": "set_price",
                  "entities": {"item": {"op": "this"}},
                  "given": {"price": {"op": "call", "name": "floor_multiple",
                      "args": [{"op": "multiply", "a": {"op": "get", "name": "list_price", "from": {"op": "this"}},
                                                  "b": {"op": "value", "value": {"number": "1.03"}}}],
                      "named": {"of": {"op": "value", "value": {"number": "100", "unit": {"IDR": "1"}}}}}}},
  "once_per": {"period": {"number": "1", "unit": {"day": "1"}}}
},
"reorder": {
  "form": "reaction",
  "concept": "StockPoint",
  "condition": {"op": "less", "a": {"op": "get", "name": "projected", "from": {"op": "this"}},
                              "b": {"op": "get", "name": "reorder_point", "from": {"op": "this"}}},
  "consequence": {"workflow": "purchasing_agent"},
  "late": "fire_marked",
  "gather": {"window": {"number": "15", "unit": {"minute": "1"}},
             "key": {"op": "get", "name": "preferred_supplier",
                     "from": {"op": "get", "name": "item", "from": {"op": "this"}}}}
}
```

### The example of a reaction: steps

An example of the kind `react` — decided as "starting facts, then an action or the clock run to a time → the reaction fires, with its consequence, or does not" (D-80, D-77). It has its starting `facts` and its `steps`, and no `action`, `call`, or `questions`.

| Part of a step | Content |
|---|---|
| `clock` | The clock is run to this time. Or: |
| `action` | An action is recorded: `recorded`, `actor`, `approver`, `facts`, and the system's parts of an action, as in the other kinds of example |
| `fires` | **Exactly** the firings the step sets off, no more and no fewer. An empty list: nothing fires |

| Part of a firing | Content |
|---|---|
| `reaction` | The reaction that fires |
| `entity` | The entity it fires for |
| `at` | **The time of the condition**: when it became yes. Written in a step of the clock. In a step that is an action it is the recorded time of the action, and is left out |
| `late` | Written only as `true`, with `at`: the condition has been yes since `at`, and that is learned now. Only in a step that is an action |
| `entities`, `given` | For a consequence that is a kind of action: the entities, by name, and the values of the parts, as its formulas give them at the time of the condition |
| `key`, `members` | Instead of `entity`, for a reaction that gathers: the key of the group, and its members, each with `entity`, `at`, and `late` where it is |

1. **The clock starts where the starting facts end**: at the latest recorded time among them. **What is yes then is the baseline, and does not fire** — as on the day a version is installed (D-23). *(Agreed for the draft.)*
2. The steps are in the order of time. A firing set off by time alone is stated in a step of the clock.
3. **An example records nothing by itself.** Where a later step needs the facts of a consequence that is a kind of action, the example states that action as a step of its own.
4. Nothing is ever sent, and no agent is woken: an example runs in an example kernel with a simulated clock (D-80).

```json
"reminder_on_the_first_day": {
  "form": "example", "kind": "react", "zone": "+07:00",
  "facts": {"recorded": "2026-10-20T09:00:00+07:00", "rows": [ … an invoice due on 31 October … ]},
  "steps": [
    {"clock": "2026-10-31T18:00:00+07:00", "fires": []},
    {"clock": "2026-11-03T08:00:00+07:00",
     "fires": [{"reaction": "first_reminder", "entity": "inv1", "at": "2026-11-01"}]},
    {"clock": "2026-11-10T00:00:00+07:00", "fires": []}
  ]
}
```

A firing that gathers, with one member learned late:

```json
{"reaction": "reorder", "key": {"entity": "nusa_tents"}, "members": [
   {"entity": "tents_jakarta", "at": "2026-11-05T14:00:00+07:00", "late": true}]}
```

The four variants the decision asks for, each in [`samples/reactions/`](../../spec/conformance/module-text/reactions/demo.dunning@v1.json):

| Variant | Written as | Example |
|---|---|---|
| Fires, and does not fire | A step with a firing; a step with an empty list | `critical_result_recorded`, `normal_result_recorded` |
| Does not fire twice | A later step with an empty list, the condition still yes | `reminder_on_the_first_day`, `no_second_proposal_while_below` |
| Late knowledge | A step that is an action with an earlier valid time; the firing marked `late`, or none | `receipt_corrected`, `appointment_learned_late` |
| Does not fire when a version is installed | Starting facts for which the condition is yes already; the clock run; an empty list | `already_overdue_at_the_start` |

**What can be run today.** No part of the system runs a reaction yet, and in the prototype this form was then to be compiled only (D-127; since D-133, run as far as its meaning is decided). A condition is an ordinary rule, so the standard's reference calculator answers it at the times an example names. [`tool/reactions.py`](tool/reactions.py) checks, from "a reaction fires when its condition goes from not yes to yes" alone:

| # | Check |
|---|---|
| a | A firing not marked late: the condition is yes at (*T* = `at`, *R* = `at`), and not yes one second earlier in both |
| b | A firing marked late: the reaction says `fire_marked`; the condition is yes at `at` as known now, not yes one second before `at` as known now, and not yes at `at` as known then |
| c | A consequence that is a kind of action: the entities and the values stated are those its formulas give |
| d | A firing that gathers: the key of every member is the key stated, and the members lie within one window |
| e | A change from not yes to yes between the two ends of a step is stated as a firing. Not asked where the meaning is not decided: after an earlier change, for a reaction with a period; in a step that is an action, for `skip` |
| f | Every step that is an action is accepted by the reference calculator |

Not run, and waiting for the reactions and clock: when within a step a reaction fires; the meaning of a period and of `skip`; when a window opens and closes; the consequence itself.

#### Holes of the reaction

What the format needs and no decision gives; not decided here. Holes 1 – 7 were shown to Fareza as cards, each with the answer the draft takes; the others were seen while the documents were written and run.

| # | Hole | In the draft | Belongs to |
|---|---|---|---|
| 1 | **A key of "once per" other than the entity.** The decision names a key and not its meaning | No key | Reactions and clock |
| 2 | **The meaning of a period**: a day of the calendar, or 24 hours since the last firing; and whether a condition still yes fires again when the period ends | Written, not given a meaning | Reactions and clock |
| 3 | **Gathering for a mapping or a kind of action** — a daily e-mail with a list | Refused. For a mapping, a summary is a reaction on the one who receives it, with the list in its content ([hole 9 of the mappings](#holes-of-the-mappings)) | Reactions and clock |
| 4 | **What a formula of the consequence may read of the firing**: since when, learned when | Nothing | Reactions and clock |
| 5 | **The valid time of the action of a reaction**, and its reason where the kind of action requires one | Not on the card | Reactions and clock; the write gate |
| 6 | **An entity that repeats in a consequence** — an order with its lines | Not written | Kinds of action |
| 7 | **The starting facts as the baseline** of an example | So | Reactions and clock |
| 8 | **A condition that is sometimes not computable flips.** The clock gives an instant. A rule that takes the difference between a due date and *T* in days, with nothing rounded, terminates only where the second of the day divides by 27: run on the reference calculator, the condition "overdue by a day or more" went from not yes to yes **3,200 times in one day**. Whether "not computable" arms a reaction again; a warning for a condition that reads *T* and does not round | Not decided; the sample rounds | Reactions and clock; the Studio |
| 9 | **The action of a consequence in an example**: recorded by the example kernel, or stated by hand | Stated by hand | Reactions and clock |
| 10 | **The time a formula of the consequence is read at** when the firing is late: since when, or now | Not said; the samples have no such case | Reactions and clock |
| 11 | **`fire_marked` where the condition is no longer yes now** | Not said | Reactions and clock |
| 12 | **When a window opens and closes**, and whether a member whose condition becomes no before it closes stays in the group | Not said; an example lists the group in a step after the window | Reactions and clock |
| 13 | **A firing set off by knowledge later corrected** goes on a list (D-80, fence 4); an example cannot state that it does | Not written | Reactions and clock |
| 14 | **What a mapping or a workflow is given**: the entity watched, in the draft. A reminder about an invoice sent to its customer reads the customer from the invoice | The entity watched. For a mapping, so drafted: it names the concept it is about ([hole 2 of the mappings](#holes-of-the-mappings)). For a workflow, so drafted: the entities watched as `subject`, and the key as `subject_key` where it gathers ([hole 21 of the agent workflow](#holes-of-the-agent-workflow)) | Reactions and clock |
| 15 | **"Fire for what is already yes at installing"** — a choice for each reaction, proposed in the notes of the reactions and clock | Not in the draft | Reactions and clock |

*Answered by D-189:* holes 1, 2, 7, 8, 11, and 15 ([C5, deciding what fires](../../spec/3-components/c5-reactions-and-clock.md#deciding-what-fires)). *Answered by D-190:* holes 4, 5, 9, 10, and 14 ([C5, a reaction's own action](../../spec/3-components/c5-reactions-and-clock.md#a-reactions-own-action)). *Answered by D-191:* holes 3 and 12 ([C5, gathering](../../spec/3-components/c5-reactions-and-clock.md#gathering-and-waking-agents)). *Answered by D-192:* hole 13 ([C5, reactions across time](../../spec/3-components/c5-reactions-and-clock.md#reactions-across-time)).

### The mappings

Two cards ([mappings](../../spec/3-components/c2-model-store/08-mappings.md#mappings), D-81, D-89, D-96, D-110): `outgoing_mapping` and `incoming_mapping`, one direction each. A mapping is a table — field ↔ part. It computes nothing, calls nothing, and judges nothing. Shown to Fareza as cards on 14 Nov 2026, with nine holes and an answer proposed for each; agreed the same day. The names of the parts and those nine answers are **new**, and stay in this draft. So do the points marked *while writing*: they were not on the cards, and were met when the documents were written.

#### The outgoing mapping

*Entered the specification with the design of the doors out (D-214): [the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-outgoing-mapping), with the parts the doors out added. Where the two differ, the specification wins.*

| Part | Content |
|---|---|
| `label`, `definition`, and the other parts of every card | As on every card |
| `concept` | **The concept the message is about.** A reaction that names the mapping hands it the entity it watches |
| `channel` | `http` or `email` |
| `destination` | Where it goes, and to whom: see below |
| `fields` | The fields of the message, by the name the outside uses: see below |
| `answer` | The incoming mapping that reads the answer |

| Part of `destination` | Content |
|---|---|
| `recipient` | A property of the concept that gives **the entity who receives**. The content is released with that entity as reader (D-110) |
| `system` | Instead of `recipient`: an outside system, by the setting that names it |
| `address` | A property of the concept that gives the address, a text: an e-mail address, or the address of a call put together by a rule from a setting |
| `secret` | The name of a secret; never the secret |

| A field | Content |
|---|---|
| `{"property": …}` | One property of the concept, recorded or computed |
| `{"value": …}` | A fixed value |
| `{"fields": {…}}` | A group of fields |
| `{"each": …, "fields": {…}}` | **A group that repeats**: once for each entity the property `each` gives — the lines of an order. Its fields are properties of that entity |

1. **One property for each field.** The decision speaks of one calculation rule that gives the content, its parts paired with the outside names. A computed property gives one value (`form/06-calculation-rules.md` §2.1), so that cannot be written as it stands. The content is still always computed, and the card holds no formula.
2. **A field takes a text, a number without a unit, yes or no, a date, or an instant.** A number with a unit is divided by its unit in the rule, as for `text`. A choice and an entity are not sent: the rule gives the outside code, or the outside identifier.
3. **An empty value: the field is left out. A value that is not computable: nothing is sent.** *(While writing.)*
4. A group from a collection with no order has no order; an example compares it without its order, as the standard compares two collections.
5. **How a channel writes the fields is not on the card** — JSON or a form, the method of a call, its headers: mechanism (D-81). *Changed by D-209:* what the doors out need of a call — the method, the body, fixed headers, the header of the key, the way of proving who calls — is written on the mapping; the names of its parts with the form ([C11](../../spec/3-components/c11-doors-out.md#channels-and-the-shape-of-a-call)).

```json
"create_stripe_invoice": {
  "form": "outgoing_mapping",
  "concept": "Invoice",
  "channel": "http",
  "destination": {"system": "payment_system", "address": "stripe_invoices_address", "secret": "stripe-key"},
  "fields": {
    "customer": {"property": "stripe_customer"},
    "amount":   {"property": "total_in_cents"},
    "currency": {"value": {"text": "idr"}},
    "metadata": {"fields": {"invoice_number": {"property": "document_number"}}}
  },
  "answer": "stripe_invoice_created"
},
"purchase_order_out": {
  "form": "outgoing_mapping",
  "concept": "PurchaseOrder",
  "channel": "http",
  "destination": {"recipient": "supplier", "address": "address", "secret": "partner-key"},
  "fields": {
    "number": {"property": "document_number"},
    "lines":  {"each": "lines", "fields": {
      "code":     {"property": "supplier_item_code"},
      "quantity": {"property": "quantity"},
      "price":    {"property": "price_in_rupiah"}}}
  }
}
```

#### The incoming mapping

*Entered the specification by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)), with changes; where the two differ, the specification wins. The outgoing mapping, and the examples `message_out` and `answer`, enter with C11.

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card | |
| `sender` | The setting that names the outside system. That entity is the actor of the action | |
| `match` | A list of `field` and `equals`, a fixed text. All must hold | Every message of the sender |
| `number` | The field that holds the number of the message, against recording it twice (D-28) | |
| `valid` | `field` and `time`: the valid time of the call | The time the message is received, to the second |
| `action_kind` | **One** kind of action | |
| `entities` | What gives each entity of the kind of action, by its name | An entity that is always new, and does not repeat, is created once |
| `given` | What fills each part of the kind of action, by its name | The part is not given |

**A field is named by its path**: the names from the top of the message, a list — `["data", "object", "id"]`. Inside a group that repeats, from the member. Structure, not a small language of dots (principle 4).

| An entity | Content |
|---|---|
| `{"field": …, "find": p}` | **Found**: the entity of its concept that holds the text of the field as its property `p` |
| `{"field": …, "find_or_create": p}` | **Found, or created** in the same action when none holds it. Only for an entity the kind of action declares `existing_or_new` |
| `{"about": true}` | **The entity the message sent was about.** Only in a mapping that reads an answer |
| `{"each": …}` | For an entity that repeats: once for each member of the list at that path. With `find`, each member is found |

| A part | Content |
|---|---|
| `{"field": …}`, and at most one change | A field of the message, through the change |
| `{"value": …}` | A fixed value, or a choice |
| `when_new` | Beside either: the part is given **only when its entity is created** by this message. Written only as `true` |

| Change | Written | Example |
|---|---|---|
| Direct | Nothing | `{"field": ["qty"]}` |
| Code table | `codes`, a list of `code` and `choice`; `otherwise`, a choice | `"codes": [{"code": "DLV", "choice": "delivered"}], "otherwise": "to_be_checked"` |
| Scale and unit | `scale`, a number; `unit`. One of the two is enough | `"scale": "0.01", "unit": {"IDR": "1"}` |
| Time format | `time`: `iso_date`, `iso_instant`, `unix_seconds`, `unix_milliseconds` | `"time": "unix_seconds"` |
| Find the entity | `find`, a property | `{"field": ["sku"], "find": "sku"}` |
| Find or create | On an entity only: `find_or_create` | above |

1. **Exactly one mapping fits a message**: none, or two, and the message is rejected. A mapping that an outgoing mapping names as its `answer` reads answers only, and is never chosen for a message that arrives by itself. *(The second sentence while writing.)*
2. **A number is read from its digits**, never through a machine fraction: 1,500,005 cents are 15,000.05, and not 15000.050000000001.
3. **"Direct" reads by the type of the property** *(while writing)*: into a text, a text as it is or a number as its digits are written; into a number, a JSON number or a text written as one; into yes or no, `true` or `false`. An outside identifier is often a JSON number, and is a text with us.
4. **An instant with no offset is no instant.** A time finer than a second is cut to the second *(while writing)*.
5. **An entity is found if exactly one holds the identifier.** It is looked up **as known when the message arrives, not at the valid time of the call** *(while writing)*: an identifier is a name, not a state. Looked up at the valid time, an order that arrives late would create its customer a second time.
6. **A mapping states no fact that its kind of action does not declare** *(while writing)*. The identifier of an entity that is created is given as an ordinary part of the kind of action, marked `when_new`; a mapping that creates an entity without it is at fault.
7. **`null` is a field that is not there.** A field not there for a required part, the number, the valid time, an identifier, or a list: rejected. For another part: the part is not given.
8. **A code table is a list of rows**, not an object of codes: an outside code need not be plain ASCII, and a key must be (principle 8).
9. Only JSON is read.

**The reasons a mapping rejects a message**, before any action exists — a fixed list. The cards showed eight; `not_readable` and `not_a_value` were added while writing.

| Reason | When |
|---|---|
| `not_readable` | The message is not JSON, or not an object |
| `no_mapping`, `several_mappings` | No mapping of the sender fits, or more than one |
| `field_missing` | A field that must be there is not |
| `not_a_value` | An object or a list where a value is expected |
| `not_a_number`, `not_a_time` | The field cannot go through its change |
| `unknown_code` | A code not in the table, and no row "otherwise" |
| `entity_not_found`, `several_entities` | No entity holds the identifier, or more than one |

```json
"shop_order_received": {
  "form": "incoming_mapping",
  "sender": "web_shop",
  "match": [{"field": ["event"], "equals": "order.created"}],
  "number": ["id"],
  "valid": {"field": ["order", "placed_at"], "time": "iso_instant"},
  "action_kind": "record_shop_order",
  "entities": {
    "customer": {"field": ["order", "customer", "id"], "find_or_create": "shop_customer_number"},
    "line":     {"each": ["order", "lines"]}
  },
  "given": {
    "order_number":    {"field": ["order", "number"]},
    "customer_number": {"field": ["order", "customer", "id"], "when_new": true},
    "customer_name":   {"field": ["order", "customer", "name"], "when_new": true},
    "origin":          {"value": {"choice": "web_shop_customer"}, "when_new": true},
    "item":            {"field": ["sku"], "find": "sku"},
    "quantity":        {"field": ["qty"]},
    "unit_price":      {"field": ["price"], "unit": {"IDR": "1"}}
  }
},
"stripe_invoice_created": {
  "form": "incoming_mapping",
  "sender": "payment_system",
  "action_kind": "record_stripe_invoice_number",
  "entities": {"invoice": {"about": true}},
  "given": {"number": {"field": ["id"]}}
}
```

#### The examples of a mapping

Three kinds — decided as "message in → action", "facts → message out", "answer → facts" (D-81, D-77): `message_in`, `message_out`, `answer`. Each has its starting `facts`, and no `action`, `call`, `steps`, or `questions`.

| Part | Content | In |
|---|---|---|
| `message` | `sender`, the setting that names the outside system; `received`, the time; `text`, **the message as it is received, kept as a text** — a document holds no JSON number, and a message does | `message_in`; `answer`, without `sender` |
| `send` | The decision to send: `mapping`, `about` (the entity), `at` (the time of the decision) | `message_out`, `answer` |
| `result` | What the message becomes: see below | All three |

| `result` of a message in, or an answer | Content |
|---|---|
| `{"call": {…}}` | The call the message becomes: `mapping`, `number`, `action_kind`, `actor`, `valid`, and `entities` as in [the example of a call](#the-example-of-a-kind-of-action-a-call). An entity created is named as the example likes, and marked `new` where it could have been found; **two results are compared up to the names of the entities created** *(added 18 Nov 2026, D-137: the judge of step 2 compares them as written; the comparison of step 4 does not)* |
| `"rejected_by"`, with `entity` and `at`, beside the call | The action is rejected by a constraint, or by a rule of the standard. **The mapping judges nothing: the message still becomes its call** |
| `{"rejected": …}` | The mapping rejects the message, for one of its ten reasons |

| `result` of a message out | Content |
|---|---|
| `recipient` or `system` | The entity that receives |
| `address` | The address, a value |
| `fields` | By field: a value; `{"fields": {…}}` for a group; a list of members for a group that repeats |
| `closed` | With the form of read rules: the fields closed to the one who receives; the message is then not sent ([below](#the-example-of-a-read-rule-sees)) |

```json
"a_payment_from_stripe": {
  "form": "example", "kind": "message_in", "zone": "+07:00",
  "facts": {"recorded": "2026-11-01T09:00:00+07:00", "rows": [ … an invoice that holds Stripe's number in_1Q … ]},
  "message": {"sender": "payment_system", "received": "2026-11-02T10:00:07+07:00",
              "text": "{\"id\":\"evt_1\",\"type\":\"invoice.paid\",\"created\":1793588405,\"data\":{\"object\":{\"id\":\"in_1Q\",\"amount_paid\":1500000,\"currency\":\"idr\"}}}"},
  "result": {"call": {
    "mapping": "stripe_payment_received", "number": "evt_1", "action_kind": "record_payment",
    "actor": "stripe_system", "valid": "2026-11-02T10:00:05+07:00",
    "entities": {"payment": [{"id": "the_payment", "given": {"amount": {"number": "15000", "unit": {"IDR": "1"}}}}],
                 "invoice": [{"id": "inv7"}]}}}
},
"a_reminder_in_english": {
  "form": "example", "kind": "message_out", "zone": "+07:00",
  "facts": { … },
  "send": {"mapping": "reminder_email", "about": "inv7", "at": "2026-11-01T00:00:00+07:00"},
  "result": {"recipient": "ana", "address": {"text": "ana@toko.example"},
             "fields": {"subject": {"text": "Reminder: invoice INV-7"},
                        "text": {"text": "Invoice INV-7 of 1000000 IDR was due on 2026-10-31."}}}
}
```

Whole documents: [`samples/mappings/`](../../spec/conformance/module-text/mappings/demo.stripe@v1.json).

**What can be run today.** A mapping is a table, and what a table means is decided: other than a reaction, it can be applied. [`tool/mappings.py`](tool/mappings.py) holds a stand-in for the parts of the system that will do it — the outside doors, the write gate — none of them designed yet.

| Direction | Run |
|---|---|
| In | The message → the call, or the reason it is rejected. The call → the facts, by [the rule from a call to facts](#from-a-call-to-facts). The facts → the standard's reference calculator, which accepts the action, or rejects it by the rule the example names |
| Out | The recipient, the address, and every field are asked of the reference calculator at the time of the decision to send, as known then |
| A pair | The message one side sends is the message the other side's example reads |

Not run, and waiting for their components: sending and receiving; the number of a message as the key against recording twice; the advance approval of the installer, and the list of effects; the order of two messages that arrive together; how a channel writes the fields. The release of the content with the recipient as reader is tried with [the read rule](#the-example-of-a-read-rule-sees).

#### Holes of the mappings

What the format needs and no decision gives; not decided here. Holes 1 – 9 were shown to Fareza as cards, each with the answer the draft takes; the others were met while the documents were written and run.

| # | Hole | In the draft | Belongs to |
|---|---|---|---|
| 1 | **One rule that gives the content, with parts** cannot be written: a computed property gives one value | One property for each field | Mappings. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)) |
| 2 | **What an outgoing mapping is about, and who receives** — closes [hole 14 of the reaction](#holes-of-the-reaction) for mappings | `concept`; `recipient`, an entity; `address`, a property | Mappings. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)): the address a property of the recipient's entity |
| 3 | **A list in an outgoing message** — an order with its lines; the decision gives lists on the way in only | A group with `each` | Mappings. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)) |
| 4 | **How a module names an outside system**: the entity belongs to the organisation, not to the module | A setting whose value is the entity; who fills it at installing is not said | Module lifecycle; the keeper of identities. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): filled at installing, as a setting with no default |
| 5 | **An answer does not say what was sent**: it holds the outside number, and nothing of ours | `about` | Mappings; the doors out. *Answered by D-211* ([C11](../../spec/3-components/c11-doors-out.md#delivering-once)): an answer recorded apart through the doors in, keyed by the decision; a refusal a result of sending (D-197) |
| 6 | **The form of "match"** | Field = a fixed text; all must hold; exactly one mapping fits | Mappings. *Answered by D-197,* point 4 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 7 | **Reading a value**: exact digits; which formats of time; how an example holds a message | Above; four formats; the message as a text | Mappings; the doors in. *Answered by D-197,* point 6 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 8 | **A part given only when an entity is created** — closes [hole 3 of the kind of action](#holes-of-the-systems-forms) for mappings | `when_new` | Mappings. *Answered by D-159 and D-197* ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 9 | **Gathering for a mapping** ([hole 3 of the reaction](#holes-of-the-reaction)) | Refused. A summary is a reaction on the one who receives it, with the list in its content. Whether that serves "every morning" rests on the meaning of a period | Reactions and clock. *Answered by D-191*: only a reaction that wakes a workflow gathers |
| 10 | **The time an identifier is looked up at.** The decision says where in the order (D-96), not at which valid time | As known when the message arrives. A message that arrives late, valid before its customer was created, is then rejected by the standard's own rule (VALUE-16; run), and no second customer is created | The write gate. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): accepted, carried out by the write gate |
| 11 | **"Direct" must know the type of the property**: 4411 is a number in a message, and the text of an identifier with us | Read by the type | The compiler. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): accepted |
| 12 | **A sender that is one of many** — between organisations, every customer's own system. One setting names one system | One setting for each mapping; the pair is tried with one partner on each side | The doors in; the keeper of identities. *Answered by D-197,* point 3 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 13 | **How a channel writes the fields**: JSON or a form; a number as a number or a text; the writing of an instant; the method and the headers of a call | Not written. The pair is compared through a stand-in that writes JSON | The doors out. *Answered by D-209* ([C11](../../spec/3-components/c11-doors-out.md#channels-and-the-shape-of-a-call)) |
| 14 | **Messages that are not JSON**: a form, XML, a file of rows for importing old data (D-29) | Rejected as not readable | The doors in. *Answered by D-197,* point 6 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 15 | **"On behalf of"**, the approver, and the reason where the kind of action requires one | Not on the card — as [hole 5 of the reaction](#holes-of-the-reaction) | The write gate. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): `reason` on the card; an approval judged as for any actor |
| 16 | **Who says that the raw message is attached as evidence** (D-81: "may"); it may hold personal data | Not on the card | The doors in; read rules. *Answered by D-197,* point 7 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 17 | **An answer that is a failure** — the outside refuses the call; choosing among several mappings for an answer | Not written: one mapping reads the answer | The doors out. *Answered by D-211* ([C11](../../spec/3-components/c11-doors-out.md#delivering-once)): an answer recorded apart through the doors in, keyed by the decision; a refusal a result of sending (D-197) |
| 18 | **A field that is empty, or not computable** | Left out; nothing sent | The doors out; the read gate. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)): "not sent", with its reason |
| 19 | **A time finer than a second** | Cut | Values. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): accepted |
| 20 | **Not written by any change**: a unit named by a field (several currencies); a code to yes or no; a member of a list by its place; a part of a line read from the top of the message; a list of plain values for a part with many | Refused, or not written | Mappings. *Answered by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping)): a limit stated openly |
| 21 | **A text has no order**: the standard orders numbers (CALC-24) and times, and the reference calculator refuses two texts. So a list in a message cannot be put in the order of a name. Met when a sample ordered invoices by their number, a text | The sample orders by a number | Rules; a candidate for the extensions. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)): a limit stated openly |
| 22 | **The text of a message that is not in the normal form NFC** | Kept as it is | The doors in. *Answered by D-197,* point 6 ([C6](../../spec/3-components/c6-doors-in.md#messages-from-outside)) |
| 23 | **A pair of mappings generated** where both sides use one community module (D-81); bridges proposed by an agent (D-72) | Written by hand | The compiler; the Studio. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)): written once by the author, proved by a pair example; no generator |
| 24 | **A message of a constraint that holds values** ([hole 10 of the extensions](#holes-of-the-extensions)) | Not answered here: the content of a message is computed from facts, and those values come from the trace | The evaluator; the write gate. *D-210:* not of the outgoing mapping ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)) |
| 25 | **`text` of an instant** ([hole 3 of the extensions](#holes-of-the-extensions)): a field takes an instant as it is, so a call needs none; the body of an e-mail still does | Open | Rules. *Answered by D-160* ([text](../../spec/3-components/c2-model-store/12-module-text-format.md#the-extensions-of-the-rule-language)) |
| 26 | **A property of another concept named as a field** is read as empty, and the field silently left out. Seen in a planted fault | The compiler's to refuse | The compiler. *Answered by D-210* ([C11](../../spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content)): refused at freezing |
| 27 | **A field that is a fixed list** — an agent platform asks for its vaults, and the first message inside a list | Not written | The doors out. *Answered by D-212* ([C11](../../spec/3-components/c11-doors-out.md#waking-agents)): a field may be a list of fields of fixed length; its name written when the form enters the format |
| 28 | **A ceiling per mapping per day** — the brake against a reaction gone wrong | Not written | The doors out. *Answered by D-213* ([C11](../../spec/3-components/c11-doors-out.md#limits-and-kinds-of-kernel)): a setting of the mapping, 1,000 a day by default; its writing decided when the form enters the format |

### The read rule

*Entered the specification with the design of the read gate (D-181): [the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-read-rule). Where the two differ, the specification wins: the mark "opened only when named", the reason of a closed answer, and the holes sorted in [C12](../../spec/3-components/c12-read-gate.md#the-form-of-a-read-rule).*

Decided as a card that applies to a concept or a property, opens or closes, and has a condition that may use the reader and the time of the question (D-82); sharpened later: a condition that is not computable or empty means closed (D-104); a computed property of a module counts as one value, under its own read rule (D-101, D-107); the read gate alone judges what goes out, and a message that holds a closed part is not sent (D-110). Shown to Fareza as cards with nine holes on 16 Nov 2026, and agreed before anything was written.

| Part | Content |
|---|---|
| `applies_to` | `concept` — the concept. `properties` — **new**: a list of its properties and computed properties, by name. Without `properties` the rule is for the whole concept |
| `closes` | Written only as `true`. A rule opens, unless it says this |
| `condition` | A formula that gives yes or no. `this` is the entity read. Two values are the read rule's own: `{"op": "reader"}`, the entity that reads, and `{"op": "question_time"}`, the time asked about |

```json
"a_lead_sees_the_salaries_of_the_team": {
  "form": "read_rule",
  "label": {"en": "A lead sees the salaries of the team"},
  "applies_to": {"concept": "Employee", "properties": ["salary"]},
  "condition": {"op": "equal",
                "a": {"op": "get", "name": "lead",
                      "from": {"op": "get", "name": "department", "from": {"op": "this"}}},
                "b": {"op": "reader"}}
},
"directors_salaries_are_closed_to_finance": {
  "form": "read_rule",
  "applies_to": {"concept": "Employee", "properties": ["salary"]},
  "closes": true,
  "condition": { … this.position = director and reader.department.function = finance … }
},
"a_former_teacher_sees_the_grades_of_their_time": {
  "form": "read_rule",
  "applies_to": {"concept": "Grade"},
  "condition": { … at(question_time, this.pupil.in_class.teacher) = reader … }
}
```

**What the card means.** Rules 3 and 9 are decided as they stand; the others fill what the decision leaves open, as agreed on the cards or met while writing (marked).

| # | Rule | From |
|---|---|---|
| 1 | **A rule for a concept** makes an entity of that concept *be there* for the reader — it appears in lists, and can be asked about — and opens every property of it that is not personal data **and that the rule's module knows**: its own, and those of the modules it uses. A property that another module adds later is not opened by a rule whose author never saw it | D-82 points 2 and 6; "knows" **new**, card 3 |
| 2 | **A rule that names properties** opens or closes those, personal ones included, and says nothing of whether the entity is there. One rule may name several properties of one concept, so that four personal properties under one condition are one rule | **New**, card 2 |
| 3 | **Readable = some rule opens it, and no rule of the organisation closes it.** A closing wins over every opening | D-82 point 3 |
| 4 | **A value is read only where its entity is there for the reader.** A rule that opens a property to readers for whom no rule opens the concept opens nothing | **New**, card 4 |
| 5 | **A closing for a concept closes the entity**: whether it is there, and so every property of it, personal ones and those of other modules included. A closing that names properties closes those only | **New**, card 6 |
| 6 | **A condition that is not computable, or empty:** an opening does not open, and a closing closes. Both lean to the closed side | D-104 for "means closed"; that a closing then closes is **new**, card 6 |
| 7 | **Two times.** `T` in a condition is the time of reading, given by the read gate; everything the condition reads is read at that time, as known then. `question_time` is the valid time the question asks about; `at(question_time, …)` reads at it. "The lead of now sees the whole history" reads plainly; "a former teacher sees the grades of their time" reads through `at` | D-82 point 4; the names **new**, card 1 |
| 8 | **Which rules apply** — whether the entity is of the concept a rule names — is read at the two times of the question, not at the time of reading: what is asked about is the data, and the data may be of another time | **New**, met while writing |
| 9 | **A rule for a concept holds for the concepts below it** | **New**, card 7 |
| 10 | **The condition is always written.** "Open to everyone" is a condition that is yes. A card with no condition is a half-done draft, and opens nothing | **New**, card 5 |
| 11 | **`reader` and `question_time` are written in the condition of a read rule, and nowhere else** — refused in a computed property, a helper, a constraint, and the condition of a reaction. A condition shared by several rules is a helper that takes the reader as a parameter | D-82, fence 4; refused by form |
| 12 | **Which modules are the organisation's own is not in a document.** "Closing only in the organisation's own modules" is a check of a set of modules, when it is installed | D-82 point 3; card 9 |

Refused by form: what a rule applies to written as one text with a dot; a list of properties with no member, or one that names a property twice; `closes` written as `false`; a condition written as text; a list of readers on the card; an unknown value in a formula.

#### The example of a read rule: sees

The kind `sees` — decided as "starting facts, a reader, and a question (entity, property, the two times, the time of reading) → visible or closed" (D-82, D-77).

| Part | Content |
|---|---|
| `facts` | The starting facts, as in every example |
| `reader` | The entity that reads. It may be one of which the facts say nothing |
| `read_at` | The time of reading |
| `questions` | A list. Each has `entity`; `property`, or none for "is this entity there for the reader"; `T` and `R`, the two times of the question; and its `result` |
| `result` of a question | `{"visible": true}` or `{"closed": true}` — not the value, and not the reason |

```json
"the_organisation_closes_directors_salaries": {
  "form": "example", "kind": "sees", "zone": "+07:00",
  "facts": {"as_in": "finance_staff_read_the_payroll", "rows": [ … ]},
  "reader": "fina", "read_at": "2026-11-16",
  "questions": [
    {"entity": "dewi", "property": "salary", "T": "2026-11-16", "R": "2026-11-16", "result": {"closed": true}},
    {"entity": "dewi", "T": "2026-11-16", "R": "2026-11-16", "result": {"visible": true}},
    {"entity": "ani", "property": "salary", "T": "2026-11-16", "R": "2026-11-16", "result": {"visible": true}}]
}
```

An example of the kind `sees` has no `action`, `call`, `steps`, `message`, or `send`; a question of it takes no arguments, since the right is on the property. `reader` and `read_at` belong to this kind only. The rules that count are those of the module of the example and of the modules it uses — the module set of an example, as the standard has it (`form/08` §2.2): the example of a vendor's module proves its defaults, and the example of the organisation's module proves how the three layers combine.

**The variant for the one who receives a message.** The decision asks for "which parts a message to recipient *Y* holds". The result of an example of the kind `message_out` ([above](#the-examples-of-a-mapping)) takes one more part:

| Part | Content |
|---|---|
| `closed` | The fields closed to the one who receives, each by its path — a list of names, as a field of a message is named. For a group that repeats, the path names the group and the field, without a place in the list. With it the example states the `recipient` or the `system`, and no `fields` and no `address`: **a message that holds a closed part is not sent** (D-110) |

```json
"a_message_with_a_closed_part_is_not_sent": {
  "form": "example", "kind": "message_out", "zone": "+07:00",
  "facts": { … the doctor on duty is not the attending doctor of this patient … },
  "send": {"mapping": "critical_result_notice", "about": "r2", "at": "2026-11-16T08:00:00+07:00"},
  "result": {"recipient": "dr_adi", "closed": [["patient"]]}
}
```

A field of a message is one property, so it is judged as one value under its own read rule, with the one who receives as the reader and the time of the decision as the time of reading and of the question. A member of a group that is not there for the reader closes the group. The address is not judged: it is where the message goes, not what it says.

Whole documents: [`samples/read/`](../../spec/conformance/module-text/read/demo.hr@v1.json).

**What can be run today.** How rules combine is decided, so — as for mappings — the form can be applied. [`tool/read_rules.py`](tool/read_rules.py) holds a stand-in for the read gate, which is not designed yet. Every condition is asked of the standard's reference calculator, with the reader and the time of the question given as two names; the stand-in only combines the answers by rules 1 – 9.

Not run, and waiting for the read gate, the door of people, and agent workflows: a trace and which of its parts are closed; a free question, judged in two layers; lists and counts; a schema for each reader; files; an agent acting for a person; rules on the model itself; "who may see this?"; the speed of filtering.

#### Holes of the read rule

What the format needs and no decision gives; not decided here. Holes 1 – 9 were shown to Fareza as cards, each with the answer the draft takes; 10 – 12 were named on the cards with no answer; the others were met while the documents were written and run.

| # | Hole | In the draft | Belongs to |
|---|---|---|---|
| 1 | **The names of the two values, and at which time a condition reads** | `reader`, `question_time`; read at the time of reading | Read rules |
| 2 | **One rule for one property multiplies rules**: name, e-mail, telephone, and birth date are each personal, and each must be named | A list of properties | Read rules |
| 3 | **A property that another module adds to a concept**: does the owner's rule for the concept open it? | No: a rule opens what its module knows. Run: personnel staff do not see the pay grade the payroll module adds | Read rules; module lifecycle |
| 4 | **A property opened, and its concept not** | A value is read only where its entity is there. The price: a module that opens one property to new readers must open the concept to them too, and with it every property that is not personal. A rule that forgets this is dead (hole 15) | Read rules; the Studio |
| 5 | **"Open to everyone"** | A condition that is yes; never an empty one | Read rules |
| 6 | **A closing that cannot tell; what a closing for a concept closes** | It closes; the whole entity | Read rules; the read gate |
| 7 | **Concepts below** | A rule holds for them | Read rules |
| 8 | **The two variants of the example.** A trace, and which of its parts are closed: a trace has no form in a document yet. The one who receives a message | The first is not written. The second is `closed`, in the result of a message out | The evaluator; mappings |
| 9 | **Which modules are the organisation's own** | Not in a document; told to the tool | Module lifecycle |
| 10 | **The reader, for an agent with no person behind it**; and the third value of "may see" in an agent workflow, the subject of the task (D-83) | Not written; an unknown value is refused. Answered in the draft by [the agent workflow](#the-agent-workflow): an agent has no reader of its own — the party's rights, then its fence; the subject is `subject` and `subject_key`, in "may see" only | Agent workflows |
| 11 | **A reader that is no entity** — a public page | Not written. A reader of whom the facts say nothing is tried: it sees what a condition "yes" opens, and nothing else | The door of people |
| 12 | **Read rules on the model itself** (D-82 point 7): the vocabulary of the meta view is not drafted | Not written | The graph |
| 13 | **A vendor's module cannot keep an ordinary property narrower than its concept.** A rule for a concept opens every property that is not personal, and only the organisation closes. A cost price is no personal data, yet not for everyone who may see the item. Marking it personal would misuse the mark, which also says what may be redacted (FACT-23) | In the sample the module is the organisation's own, and closes. Not decided — two ways seen: a property with a rule of its own is left out of the rule for its concept ("a rule per property only where it must differ", D-82 point 2); or a second mark beside personal, "opened only when named" | Read rules |
| 14 | **A closing that cannot tell closes for everyone**, also for readers it was not written about. Run: an employee with no position recorded; the closing compares the position with "director", cannot tell, and closes her salary to personnel staff too | As rule 6 says. The author guards with `exists`; a warning where a closing reads what may be empty | The compiler; the read gate |
| 15 | **A dead rule** — it opens a property to readers for whom no rule opens the concept (hole 4). Nothing of form shows it | Found by the proof "every rule": the set with the rule dropped, and no example fails | The compiler; the Studio |
| 16 | *Decided by D-160: the compiler refuses "not personal" where the formula passes a personal value on unchanged. The claim below that the standard marks properties only is not right: a computed property uses the same property card (`form/06` §2.2), so CONCEPT-20 asks its mark too.* **A computed property that gives a personal value is not personal unless its card says so.** The standard marks properties only (CONCEPT-20); a rule for a concept then opens "the name of the patient" under another name | The card of a computed property takes `personal`, and the stand-in honours it. In the sample it is set by hand; nothing checks it | The compiler; a candidate for the standard |
| 17 | **A reference that is open, to an entity that is not there**: the class is open to everyone, its teacher is not. What the reader gets as the value is not said — decided for a trace only ("closed", without its identity) | Stated as visible | The read gate |
| 18 | **The time "as known at" of the question** is given to no rule: the decision names one time of the question, and a question has two | `question_time` is the valid time | Read rules |
| 19 | **An example cannot say why** a thing is closed — no rule opens it, the organisation closes it, or the entity is not there — as `rejected_by` does for an action. An answer closed for another reason than meant still passes | Not written. The tool prints the reason of every answer; read by hand for this run | Read rules |
| 20 | **An example of `sees` does not state the value** that is visible | A second example, of the kind `compute` | Read rules |
| 21 | **Rules of several concepts do not follow one another.** Run: the former teacher sees the grade of his time, and the pupil it belongs to is not there for him; an employee does not see her own pay grade, since two vendors each wrote their own defaults | As the rules say | Authors; the Studio |
| 22 | **A group that repeats: which member is closed** is not stated; and a member that is not there closes the whole group, where leaving it out is thinkable | The path without a place in the list | Mappings; the read gate |
| 23 | **Whether the address of a message is judged** — the one who receives reads nothing of it, the outside does | Not judged | The doors out; the read gate |

### The agent workflow

*Entered the specification by D-206* ([the format](../../spec/3-components/c2-model-store/12-module-text-format.md#the-agent-workflow)), with changes; where the two differ, the specification wins.

Decided as a fence plus a brief (D-83): what the agent may see, in the form of read rules, with the subject of its task; what it may do, kinds of action each direct or as a proposal, and draft operations; limits from a fixed list, their values settings; whether people use it; who answers for it; and the brief, read by the agent only. Sharpened later: a workflow names the settings it may change, and the subject may be a group (D-89); one fixed list of kinds of limit, widened by "only for these entities" (D-94); every action of an agent names its task, limits are counted from actions recorded and checked as fences, and a limit per period across all tasks (D-95); a limit whose total cannot be computed counts as reached (D-108). Shown to Fareza as two cards with fourteen holes on 16 Nov 2026, and agreed before anything was written.

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card. The definition is its purpose | |
| `may_see` | By name, entries in the form of [read rules](#the-read-rule): `applies_to` and `condition`. **New**: two values of its own, `subject` and `subject_key` | The agent sees nothing |
| `may_do` | By the name of a kind of action: `direct`, where it is recorded directly; `settings`, the settings it may change, for a generic kind that changes a setting | Each kind a proposal |
| `draft_operations` | Names from the closed list of the module lifecycle (D-89) | |
| `limits` | Each kind of the fixed list, naming **the setting that carries its value**: `value_per_action`, `total_per_task`, `actions_per_task`, `task_life`; `actions_per_period` with its `window` — `day`, `week`, `month` — and its `limit`; `only_for`, by kind of action and entity of the action, a setting with many references. `value_of` says, by kind of action, which entity and property the value is | No limit |
| `used_by_people` | People may use it in a chat | Only a reaction wakes it |
| `responsible` | The setting that names who answers for it | |
| `summary` | The name of an outgoing mapping, about the task | |
| `brief` | By language, a text | |

```json
"purchasing_agent": {
  "form": "agent_workflow",
  "label": {"en": "Purchasing agent"},
  "may_see": {
    "the_items_of_the_task": {"applies_to": {"concept": "Item"},
      "condition": { … any_match(subject, s: s.item = this) … }},
    "the_contact_of_the_supplier": {"applies_to": {"concept": "Supplier", "properties": ["contact_person"]},
      "condition": {"op": "equal", "a": {"op": "this"}, "b": {"op": "subject_key"}}}},
  "may_do": {"record_purchase_order": {}, "record_small_purchase": {"direct": true},
             "record_task_note": {"direct": true}},
  "limits": {
    "value_of": {"record_small_purchase": {"entity": "order", "property": "total"}},
    "value_per_action": "small_purchase_limit", "total_per_task": "purchases_per_task_limit",
    "actions_per_task": "agent_actions_per_task", "task_life": "agent_task_life",
    "actions_per_period": {"window": "day", "limit": "agent_actions_per_day"},
    "only_for": {"record_small_purchase": {"supplier": "direct_suppliers"}}},
  "responsible": "purchasing_responsible",
  "brief": {"en": "Group what is low by supplier. Buy directly only what is small and urgent …"}
}
```

**What the card means.** Marked by where it comes from; the cards are numbered as shown to Fareza.

| # | Rule | From |
|---|---|---|
| 1 | **Authority = the party's rights ∩ the workflow.** Woken by a reaction, the party is the organisation, which sees everything. In a chat, the party is the person of the task, judged by the read rules of the set | D-83 point 1 |
| 2 | **What it may see follows the rules of the read rule** — 1 to 9 — **and only opens.** What no entry opens is outside the fence. **One difference: an entry that names properties also makes the entity there**, and opens only those. The fence only narrows what the party may already see, so this opens nothing new | D-83; that it only opens **new**, card 3; the difference **new**, chosen by Fareza 16 Nov 2026 after the first run (hole 15) |
| 3 | **`subject`** is always a collection — one member where nothing was gathered —, and **`subject_key`** the key of the group, empty where nothing was gathered. A chat task has no subject. `reader` is not written here: the rights of a person are judged by the read rules, and the fence only narrows. `question_time` may be written | D-83, D-89; the names and shapes **new**, cards 1, 2, 13 |
| 4 | **A kind is a proposal unless it says `direct`.** Forgetting it falls to the safe side. A direct call of a kind that is not direct is refused, never turned into a proposal (D-93). A kind that is direct may still be proposed | D-83 point 6, D-93; the default **new**, card 4; proposing a direct kind **new**, met while writing |
| 5 | **The settings it may change are named**, and never one of its own — those its limits point to, and the one that names who answers for it: the document is refused, and a call is refused as `own_setting` | D-79, D-89; fence 3 of D-83 |
| 6 | **A limit names the setting that carries its value**, with the default on the card of that setting. One set of limits for each workflow in an organisation | D-83 point 3; the setting on the organisation **new**, card 5 |
| 7 | **The value of a limit of value is a property of one entity of the action**, named by kind of action; a computed property, such as the total of an order, may be named | D-94 point 5; **new**, card 6 |
| 8 | **A limit per period counts actions only**, in a window of the calendar in the organisation's time zone; a week starts on Monday | D-95 point 6; the windows **new**, card 7; Monday **new**, met while writing |
| 9 | **"Only for these entities"** is a setting with many references, by kind of action and entity of the action | D-94 point 5; **new**, card 8 |
| 10 | **What counts.** Every action recorded in the task counts — direct, or a proposal as one action; an attempt refused never counts. A limit of value, and "only for", hold for a direct action only. A value that cannot be set against its limit counts as reached | D-95 point 3, D-108; "only for" on direct actions only **new**, met while writing |
| 11 | **A task is alive** from its start up to its end, not at it: the start and its life, a setting | D-95 point 1; the end **new**, met while writing |
| 12 | **Who answers** is a setting with no default, filled at installing. **The summary** is an outgoing mapping about the task | D-83 point 7; **new**, card 9 |
| 13 | **`used_by_people`** says only yes. Who may use it is not written: that is identity's and the doors' | D-83; card 10 |
| 14 | **Draft operations** are names, not checked here | D-89; card 11 |
| 15 | **The brief** is read by nothing in the system | D-83 point 4 |

Refused by form: `may_see` or `may_do` written as a list; an entry that closes; `reader`, or a list of readers; `subject` or `subject_key` outside what a workflow may see; `direct` written as `false`, or `proposal` written out; a limit of a kind not on the list, or written as a value; a window not on the list; a limit of value with no `value_of`, or `value_of` with no limit of value; `value_of` or `only_for` for a kind not in `may_do`; a workflow that may change its own setting; `used_by_people` written as `false`; a brief written as one text; steps.

#### The example of a workflow: agent

The kind `agent` — decided as "starting facts, a workflow, a task with its subject, then an attempt to read or an action → direct, becomes a proposal, refused by a limit, or refused as outside the fence" (D-83). **New**, card 14: several tasks, and attempts in order.

| Part | Content |
|---|---|
| `facts` | The starting facts, as in every example |
| `tasks` | By name: `workflow`, `started`; `subject`, a list of entities, and `key` where they were gathered; `on_behalf_of`, the person, in a chat |
| `attempts` | In order. Each names its `task`, and is **a question** — `read_at` and a `question` as in an example of the kind `sees` — or **a call** — a `call` as in an example of the kind `call`, and `propose` where the agent proposes it |
| `result` of a call | `{"direct": true}`, `{"proposal": true}`, or `{"refused": [ … ]}` with every reason, **compared without their order** *(added 18 Nov 2026, D-137)*, from a closed list: outside the fence — `not_in_may_do`, `proposal_only`, `own_setting`, `setting_not_named`; a limit — `task_life`, `actions_per_task`, `actions_per_period`, `only_for`, `value_per_action`, `total_per_task` |

**An example has state.** A call recorded directly is there for the attempts after it — it can be read, and it counts; a proposal counts, and records nothing else. Other than [an example of a reaction](#the-example-of-a-reaction-steps), which records nothing by itself.

```json
"three_in_a_task_and_five_in_a_day": {
  "form": "example", "kind": "agent", "zone": "+07:00",
  "facts": { … the organisation set 3 actions a task and 5 a day … },
  "tasks": {"t1": {"workflow": "purchasing_agent", "started": "2026-11-16T08:00:00+07:00",
                   "subject": ["tents_jkt"], "key": {"entity": "nusa_supply"}}, … },
  "attempts": [
    {"task": "t1", "call": { … record_task_note … "result": {"direct": true}}},
    {"task": "t1", "propose": true, "call": { … record_purchase_order … "result": {"proposal": true}}},
    …
    {"task": "t1", "call": { … "result": {"refused": ["actions_per_period", "actions_per_task"]}}}]
}
```

Whole documents: [`samples/workflows/`](../../spec/conformance/module-text/workflows/demo.purchasing@v1.json).

**What can be run today.** What a fence means is decided — what may be seen as read rules, what may be done and the limits at stage 3 of the write gate (D-95) — so, as for read rules, the form can be applied. [`tool/workflows.py`](tool/workflows.py) holds a stand-in for two parts not designed yet: the read gate for an agent, and stage 3 of the write gate. Every condition and every value is asked of the standard's reference calculator, and every action recorded directly is judged by it; the stand-in only combines and counts.

Not run, and waiting for the components: waking the agent and the one-time permission; the list of MCP tools; the summary sent; a proposal approved and recorded; the report of widening between two versions; the draft operations; the brief.

#### Holes of the agent workflow

What the format needs and no decision gives; not decided here. Holes 1 – 14 were shown to Fareza as cards, each with the answer the draft takes; the others were met while the documents were written and run.

| # | Hole | In the draft | Belongs to |
|---|---|---|---|
| 1 | **The names and shape of the subject** | `subject`, a collection; `subject_key` | Agent workflows; reactions and clock. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 2 | **The reader in what may be seen** | Not written | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 3 | **A closing in what may be seen** | None; what is not listed is outside | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 4 | **Direct or proposal, by default** | A proposal | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 5 | **Where the value of a limit is kept** | A setting of the organisation, named by the card. *Weak:* limits that differ by branch or by agent cannot be written | Agent workflows; settings. *Answered by D-201,* point 2 ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 6 | **Which value a limit of value is about** | By kind of action, an entity and its property | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 7 | **The window of a period** | Day, week, month; a count of actions only | Agent workflows; the write gate. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 8 | **"Only for these entities"** | A setting with many references | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 9 | **Who answers, and the summary** | A setting with no default; an outgoing mapping | Agent workflows; module lifecycle; doors out. *Answered by D-190* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 10 | **Who may use it in a chat** | Not written | Identity; doors in. *Answered by D-175 and D-201,* point 3 ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 11 | **Draft operations** | Names, not checked | Module lifecycle. *Answered by D-169 and D-200* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 12 | **The task as an entity**: no concept "task" in the base modules | The example names a task; its facts are not in the kernel | Base modules; identity. *Answered by D-85* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 13 | **A chat task has no subject** | So | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 14 | **The example has state** | Attempts in order, a direct call recorded | Agent workflows. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 15 | **A fence cannot cover an entity without some of its ordinary properties.** An entry that names properties of a concept, and not the concept, opens nothing (rule 4 of the read rule). So the sales assistant of D-83 case 5 cannot see a quote without its cost: covering quotes opens the cost and the margin with them. The same root as [hole 13 of the read rule](#holes-of-the-read-rule). **Two examples, written from the decision, failed with the reading agreed** | Two answers seen: (A) as agreed — case 5 cannot be written; (B) **in a fence, an entry that names properties makes the entity there, and opens only those**. A fence only narrows what the party may already see, so B opens nothing new. Run both ways: the two examples fail with A and pass with B. **Fareza chose B for the draft, 16 Nov 2026** (rule 2) | Agent workflows; read rules. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 16 | **What an agent may do is not tied to the subject of its task.** Run: the stock tuner, woken for one stock point, changes the reorder point of another it cannot see — recorded. The fixed list of limits has no "only the subject of the task"; "only for" is a fixed list in a setting | Not written | Agent workflows; the write gate. *Answered by D-159* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 17 | **An entry that reads the key, in a workflow woken without gathering**, opens nothing — a dead entry, found by the proof "every part", not by its form | As the rules say | The compiler; the Studio. *Answered by D-201,* point 8: a warning before installing ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 18 | **Limits of value and "only for" on a proposal** | Direct actions only. For limits of value, an example sees it (a proposal of 30 million). For "only for", none does: no example proposes a purchase from a supplier outside the list | Agent workflows; the write gate. *Accepted as in the draft by D-201* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 19 | **Several reasons of a refusal.** Every reason of stage 3 is named (D-93); a change of the workflow's own setting is named `own_setting` alone | So | The write gate. *Answered by D-93* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 20 | **Which entity carries a setting of the organisation.** The facts do not say which entity is "the organisation itself" (D-79) | The stand-in reads the one entity that carries the setting | Base modules. *Answered by D-161* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |
| 21 | **What a reaction hands to a workflow** — [hole 14 of the reaction](#holes-of-the-reaction) | The entities watched, as the subject, and the key where it gathers. Checked: the condition is yes and the key is the key of every member when the task starts | Reactions and clock. *Answered by D-191* ([C6](../../spec/3-components/c6-doors-in.md#agents-at-work)) |

## One writing, and the fingerprint

- **The canonical form** follows RFC 8785 (JSON Canonicalization Scheme; informational, June 2020; checked 14 Nov 2026 at [rfc-editor.org](https://www.rfc-editor.org/rfc/rfc8785)): no space between tokens, the keys of every object sorted, text as it is, UTF-8. Its two hard parts never arise here: the writing of numbers (principle 2) and the order of keys beyond ASCII (principle 8). RFC 8785 keeps text as it is and does not normalise it; the normal form NFC is this draft's own rule.
- **The fingerprint** is SHA-256 over the canonical form. *An assumption of the draft:* the specification has not chosen a hash.
- **In a file** a document is kept sorted and indented, for people and for git. The fingerprint is always computed over the canonical form, never over the file.

## What the document does not keep

Only ways of writing, never meaning: comments; line breaks and spacing; the thousands comma; `Oct` or `October`; `day` or `days`; `WIB` or `UTC+7`; the order of cards; a rule written in the short form or in the full form with no parts; that a fact of an example was written without a label. One more comes from the reference calculator, not from this format: a quantity written `money/money` is read as a quantity with nothing left, so the document cannot tell it from `duration/duration` — nor can the calculator.

## Open points of the draft

| # | Point |
|---|---|
| 1 | **Units are spelled as the notation spells them** (`day`), not by their code in the list of units (`d`). The compiler of step 3 will show which serves better |
| 2 | **Lists whose order means nothing** — the bridges of a card, the facts a call records — are kept as written, so two orders give two fingerprints. Small; a rule of one order would close it |
| 3 | **The view for agents** is not part of this check: it belongs to the graph's part D (Q-03, in C6); *decided by D-202:* a map and cards generated from this text ([C6](../../spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents)) |
