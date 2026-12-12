# C2 — Model store (the graph): The module text format

*In short:* the JSON in which every module is written and kept — its principles, the document, values, cards, formulas, and examples, then the exact writing of each of the system's own forms, the sources of the form versions, the numbered checks of the format, and the canonical form its fingerprint is taken over.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

*(D-152)* **The format of the module text, version 1 of its base.** It writes down the JSON of [the module text](02-shape.md#module-text) (D-61, D-127), under its five guards.

| Part | Where |
|---|---|
| **The base** — principles, the document, values, cards, formulas, examples, one writing and the fingerprint: everything the standard's forms need | **Here** |
| **The forms of the system** — the mark for settings, the kind of action, the extensions of the rule language, the read rule, the reaction, the incoming and outgoing mappings, the agent workflow, the hold for a duty of law, the forms of presentation, the navigation | **Here:** [the first three](#three-of-the-systems-forms) (D-161); [the read rule](#the-read-rule) (D-181); [the reaction](#the-reaction) (D-193); [the incoming mapping](#the-incoming-mapping) and [the agent workflow](#the-agent-workflow) (D-206); [the outgoing mapping](#the-outgoing-mapping) (D-214); [the hold for a duty of law](#the-hold-for-a-duty-of-law) (D-231); [the forms of presentation](#the-forms-of-presentation) — view, view extension, clause, formatted text, the pointer to a clause (D-287); [the navigation](#the-navigation) (D-372) |
| **Its conformance suite** | The standard's forms: the standard's conformance cases. The system's forms: their example documents in [the system's own conformance suites](../../conformance/README.md), each entering with its form (D-135) |

### Principles

| # | Principle | The trap it closes |
|---|---|---|
| 1 | **One document, one module version.** Its head names the modules it uses and the version of every form it uses | An old module stays readable when a form changes |
| 2 | **No JSON number, anywhere.** Numbers, dates, instants, powers, and versions are text, each with one way of writing. `null` is not used | Readers of JSON take numbers as inexact; one value written two ways |
| 3 | **A formula is a tree; the name of an operation is a plain word** (`multiply`, not `×`) | Characters that look alike: `×` and `x`, `−` and `-` |
| 4 | **Structure, not small languages inside text.** A unit is a map of codes and powers, not `"IDR/day"` | A second grammar to read, with its own traps (`a/b·c` is read from the left) |
| 5 | **What has no order is kept without order** — cards, "applies to", labels by language. What has an order is a list — arguments, choices, facts of an example. *D-171:* **two lists whose order means nothing are kept as written** — the bridges of a card, and the facts a call records — **an exception named openly:** two orders give two fingerprints for one meaning. Accepted, since a frozen version is written once and versions are compared by their content, never by their fingerprint | The fingerprint changing when two cards swap places |
| 6 | **The document keeps what the author wrote, and looks nothing up.** A short name stays a short name; "facts as in" stays a reference. One exception: the value of a fact in an example names its kind | A translator that judges meaning before the fingerprint is taken: a second compiler |
| 7 | **Well formed is not complete.** A half-done draft is a well-formed document; completeness is checked by the compiler | Writing tools that cannot save a draft |
| 8 | **Keys are plain ASCII; text is in the Unicode normal form NFC.** A key written twice is refused | Two texts that look the same with two fingerprints |
| 9 | **"No" and the usual case are left out, never written.** `required`, `many`, `setting`, `repeats`, `narrower`, `as_written`, `late` in an example, `when_new`, `about`, `closes`, `named_only`, `visible`, `direct`, `used_by_people`, `propose`, `proposal` — *D-370:* and `published`, `guidance_only`, `formatted`; *D-372:* `by_default` — appear only as `true`; the mode of a part, the way a reaction is late, the change "direct", and a scale of 1 appear only when not the usual one. Not for a part where "no" is a statement of its own: `personal`, `open` | One meaning written two ways: `"required": false` beside nothing at all |

### The document

| Part | Content | Example |
|---|---|---|
| `module` | The module's address | `"paper/s1"` |
| `version` | Its version | `"v1"` |
| `forms` | Every form the document uses, with its version. Required | `{"module": "1", "computed": "1", "formula": "1"}` |
| `uses` | The modules it uses, each with its exact version. *D-268:* **in a view module, the version it was written against** — installed with any version that passes the view's checks of installation and its examples `shows` ([C13](../c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle)) | `{"uniti/item": "v1"}` |
| `content` | The cards, by name. Every card names its `form` | `{"Rental": {"form": "concept"}}` |
| `applies_to` | By concept, then by property; `required` where it is | `{"Rental": {"item": {"required": true}}}` |

Forms of version 1 — the standard's: `module`, `concept`, `property`, `choice_list`, `choice`, `applies_to`, `computed`, `helper`, `constraint`, `contribution`, `example`, `formula`. The system's: `setting`, `action_kind`, `reaction`, `outgoing_mapping`, `incoming_mapping`, `read_rule`, `agent_workflow`, *D-231:* `hold`, *D-236:* `reading` (D-198); the extensions of the rule language, each a form of its own: `iterate`, `text_operations`, `functions`, `order_and_filter`, `action_parts`, `ordered_choices`; *D-370:* the forms of presentation (D-287): `view`, `view_extension`, `clause`, `formatted`, `clauses`, and *D-289:* `title`; *D-372:* `navigation` ([the sources of the form versions](#the-sources-of-the-form-versions)).

**A form used is a form stated.** A document that holds a card of a form, "applies to", the mark for settings, an example that names a kind of action, an example of the kind `react`, an example of a message, an example of the kind `sees`, a message with closed parts, an example of the kind `agent`, or *D-372:* an example of the kind `navigates`, without stating that form, is refused. So is a form or a version the reader does not know: it is never guessed.

*(D-233)* **Versions of forms** ([§4](../../4-cross-cutting.md#the-versions-of-the-module-text-format)): every change of what is written in a form is a new version number; old documents read for ever by their own readers; the Studio and agents write the newest; **a form taken into the standard enters as the next version of the same name**, a table of sources naming where each version comes from; **the rules of a module mean what the version of the standard its form versions name means**. **The checks of the format are named by form and number** — `reaction.3` — never reused, never renumbered.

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

A unit code is spelled as the standard's notation spells it, in the singular: `day`, not `d` and not `days` (D-171). *Why:* spelling by the code of the list of units would make the translator look the unit up, against principle 6.

### Cards

Parts every card may have: `label` and `definition` (by language), `includes`, `excludes`, `note` (by language, each a list), `bridges` (a list of `relation` and `target`).

| `form` | Its own parts |
|---|---|
| `concept` | `parent`; the system's: *D-289:* `title` — the name of one property the same module applies to the concept ([C13](../c13-presentation/04-generated-base.md#the-generated-base)) |
| `property` | `type` (a value type), `personal`; the system's: `named_only` ([below](#the-read-rule), D-181), `setting`, `default` ([below](#the-mark-for-settings)), *D-198:* `searchable`, on a text only ([C6](../c6-doors-in.md#reading-out)); *D-259:* `formatted`, on a text only ([below](#formatted-text)) |
| `choice_list` | `kind` (`open`, `closed`, `code`), `choices` (a list, in order); the system's: `ordered` ([below](#ordered-choices)) |
| `choice` | `list` — the open list of another owner it is added to |
| `computed` | `concept`, `parameters`, `result` (a value type), `open` (*D-166:* with an optional mark **at most one contribution**), `personal`, `formula`. *(D-160)* `personal` is stated as on a property; the compiler refuses "not personal" where the formula passes a personal value on unchanged — read directly, through a branch, or joined into a text; a value worked out of many, as a sum or a count, is not personal |
| `helper` | `concept` (if it has one), `parameters`, `result`, `formula` |
| `constraint` | `concept`, `message` (by language), `formula` |
| `contribution` | `to` (`concept` and `property`), `formula` |
| `example` | See [below](#examples) |
| `action_kind` | The system's. See [below](#the-kind-of-action) |
| `reaction` | The system's. See [below](#the-reaction) |
| `outgoing_mapping`, `incoming_mapping` | The system's. See [below](#the-incoming-mapping) and [below](#the-outgoing-mapping) (D-214) |
| `read_rule` | The system's. See [below](#the-read-rule) |
| `reading` | *D-198:* the system's — **the named reading**: `parameters`, `formula` (a collection of rows), `columns`, `order`, `work_list`; no read rule of its own. See [C6](../c6-doors-in.md#reading-out) |
| `agent_workflow` | The system's. See [below](#the-agent-workflow) |
| `hold` | *D-231:* the system's — `concept`, `properties`, `until` (a formula giving a date), `reason` (by language). See [below](#the-hold-for-a-duty-of-law) |
| `view`, `view_extension`, `clause` | *D-287:* the system's. See [below](#the-forms-of-presentation) |
| `navigation` | *D-372:* the system's — a card of the application. See [below](#the-navigation) |

*D-262:* **every card of a rule may carry `clauses`**, a list of clause addresses ([below](#the-clause)).

**The letters of a name** are the standard's, by the kind of the card (`form/02` §2.4, ADDRESS-2): a concept and a choice list start with a capital, then letters and digits; a property, a choice, a calculation rule, and an example are written in small letters, digits, and underscores, starting with a letter; a choice of a code list is its code, letters and digits. A name that breaks them is refused (D-137). The names of the system's cards are not the standard's to rule; none is set for them.

A **value type**: `type` — `text`, `number`, `yes_no`, `date`, `instant`, `choice`, `reference`; for a helper also `collection`, `record`, `range` —, `to` (the concept or the list), `quantity` (a map from quantity to power), `direction`, `many`.

### Formulas

Every node is an object with its `op`. A number written in a formula is never negative: `−5` is `negate` of `5`, as the notation reads it.

| `op` | Parts | In the notation |
|---|---|---|
| `value` | `value` | `50,000 IDR/day`, `5%`, `"text"`, `yes`, `6 Oct 2026` |
| `name` | `name` | A local name, a choice, or a unit — decided by the compiler |
| `this`, `T`, `this_action`, `contributions` | — | The same words |
| `reader`, `question_time` | — | The system's, in the condition of [a read rule](#the-read-rule) only; `question_time` also in what [a workflow](#the-agent-workflow) may see; *D-372:* `reader` also in a role's condition of [the navigation](#the-navigation). No notation |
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

**The standard's rules on what is written** hold for the document as for the notation (D-137). Each is checked where its kind belongs (principle 7):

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

The measure is the standard's reader itself: every document of the corpus that the compiler takes — well formed, then complete — the reader reads, and every one it refuses the reader refuses.

### Examples

| Part | Content |
|---|---|
| `kind` | `compute`, `accept`, `reject`, as the standard names them; the system's: `call`, `react`, `message_in`, `message_out`, `answer`, `sees`, `agent`, *D-257:* `shows` ([below](#the-example-of-a-view-shows)), *D-372:* `navigates` ([below](#the-example-of-a-navigation-navigates)) |
| `title`, `explanation`, `domain` | As the standard names them |
| `zone` | The default zone, as an offset: `"+07:00"` |
| `status`, `reason`, `replaced_by` | For an example that is replaced |
| `facts` | `as_in` (another example), or `recorded` (for all rows); `rows`, a list of facts |
| `action` | `recorded`, `actor`, `approver`, `facts`, and its `result`; the system's: `action_kind`, the kind of action it names; a `reason`, on any action (D-159); `task` and `on_behalf_of`, two entities by name ([reading the action](#reading-the-action)) |
| `call` | The system's: a call of a kind of action, with its result ([below](#the-example-of-a-kind-of-action-a-call)) |
| `steps` | The system's: the steps of an example of a reaction, each with the firings it sets off ([below](#the-example-of-a-reaction)) |
| `message`, `send`, `result` | The system's: a message received, a decision to send, and what the message becomes ([below](#the-example-of-a-message-in); `send`, and the kinds `message_out` and `answer`, [below](#the-example-of-a-message-out), D-214) |
| `reader`, `read_at` | The system's: who reads, and when, in an example of the kind `sees` ([below](#the-example-of-a-read-rule-sees)); *D-372:* also of the kind `navigates` ([below](#the-example-of-a-navigation-navigates)) |
| `tasks`, `attempts` | The system's: the tasks of agents, and what they try, in order, in an example of the kind `agent` ([below](#the-example-of-a-workflow-agent)) |
| `view`, `with`, `expect` | *D-257:* the system's: the view, its parameters, and what it must show, in an example of the kind `shows` ([below](#the-example-of-a-view-shows)); *D-372:* `expect` also in an example of the kind `navigates` — the reader's entries ([below](#the-example-of-a-navigation-navigates)) |
| `questions` | A list; each has `entity`, `property`, `args`, `T`, `R`, and its `result`. *D-264:* in an example `compute`, a question may state **`cites`** — the clauses expected on the path of its trace. In an example of the kind `sees`: no `args`, `property` may be left out, and the result is visible, or closed with its reason ([below](#the-example-of-a-read-rule-sees)) |

A **fact**: `label`, `entity`, `property`, `value`, `valid`, and where written `recorded`, `kind` (`replacement`, `ending`, `correction`, `retraction`, `redaction`) with its `target`. A time is a date or an instant; a date where an instant is expected means the start of that day in the example's zone, as the standard says (appendix A §2.9; VALUE-10).

**Every fact has a label**, so that a writing tool reaches a fact by name, not by its place in the list. The facts stay a list: their order is the order they are loaded in. A label is written twice in no example, **nor along a chain of `as_in`, across modules** — checked by the compiler (D-160). The standard's notation makes a label optional; the translator names a fact written without one after its example — `three_nights_1`, `three_nights_2`.

A **result** is one of: `{"value": …}` (a formula node), `{"empty": true}`, `{"not_computable": "not single"}`, `{"accepted": true}`, `{"rejected_by": "no_overlap", "entity": "r2", "at": "2026-10-12"}`.


### Three of the system's forms

*(D-161)* **The mark for settings, the kind of action, and the extensions of the rule language.** Their gaps are decided by D-159 and D-160, marked where they apply. What is marked **new** is not in the decisions of the graph these forms write down; it is decided with the form.

#### The mark for settings

Two parts of the property card ([settings](06-settings.md), D-79). A document that uses either states the form `setting`.

| Part | Content | Example |
|---|---|---|
| `setting` | The mark. Written only as `true` | `"setting": true` |
| `default` | The default value: a fixed value, or a choice by name. May be left out — a setting per entity has none | `{"number": "10000000", "unit": {"IDR": "1"}}`, `{"choice": "policy_a"}` |

That the default fits its property, and that a computed property is no setting, is the compiler's to check.

#### The kind of action

A card of the form `action_kind` ([kinds of action](04-vocabulary.md#kinds-of-action), D-71, D-81, D-85). It states **what is recorded together**, and judges nothing.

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
| `when_new` | *(D-159)* Given only where its entity is created, and required then only — an outside number, a starting status. As in the incoming mapping |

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

#### From a call to facts

**New.** Which facts a call records is fixed by the declaration, the call, and what is in force when the action takes its place. *(D-159)* **The write gate carries the rule out, inside the gate, right after the frame** — the action's place in the order — with the state at that place, as "find or create" is (D-96): turning a call into facts reads what is in force, which is meaning, and a door carries but never judges meaning. Two calls at once then never reject each other. **The identifier of a new entity** is the caller's, if it gives one never used (FACT-5), or else made by the gate; the answer names them.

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
9. *(D-159)* **`add` of a value already in force is refused**, as rule 3 refuses to end what is not in force. The general door keeps the standard's result — two members (CF-42).

**Not written by any kind of action** *(D-159)*: moving the valid time of a fact; several fixed values of one property with many values. The general door serves them, for people authorised.

The compiler checks what needs the property: `add` only for many values; `correct` only for one; set on many values only with `many`.

**Two results of the standard to know** — both run on the reference calculator:

- **Two values of one property on one date, both by date, are rejected** (FACT-10): an order recorded and approved on the same day, each with the date as its valid time. With the second valid time to the second, accepted. So a caller that names no time is given "now" to the second, by the write gate, equal to the recorded time (D-196, [C6](../c6-doors-in.md#writing-in)).
- **The same value added twice to a property with many values is read as two members.** The kind of action judges nothing, so the guard is a constraint of the module.

#### A kind whose facts are given as written

**New.** For an action whose facts cannot be declared ahead: "merge entities" corrects every reference to the record that goes, however many there are (D-96). The card has `as_written`, and no `entities`, `given`, or `fixed`. Its example is an ordinary `action` that names the kind, and may carry a `reason`.

- Only in the configuration layer, as the generic kinds; with a reason and a person present, as decided for the merge (D-96).
- **Its fence is checked by the write gate** *(D-159)*: every fact must be one of the steps of the merge (D-96) — a reference to the record that goes corrected to the one that stays, a fact of the record that goes retracted or stated on the one that stays with the same valid time, its type retracted, its identifier kept as a former identifier. Any other fact rejects the action at stage 3. A new kind given as written enters only with such a check of its own.

#### The example of a kind of action: a call

An example of the kind `call` — decided as "a call → the facts recorded" ([examples](05-rules-and-examples.md), D-77). It may have starting `facts` and `questions`, as the other kinds; the questions are asked after the call.

| Part of `call` | Content |
|---|---|
| `action_kind` | The kind called |
| `recorded`, `actor`, `approver`, `reason`, `task`, `on_behalf_of` | As for an action. *(D-159)* An agent's call names its task, as every agent's action does — also in an example kernel |
| `valid` | The valid time of the call |
| `entities` | By the name of the entity, a list of those given. Each has its `id` — the local name the example uses, also for one that is created —, `given` (the parts, by name; a list for a part with `many`; *D-397:* for a part with `which_property`, the property the caller names and its value, `{"property": "approval_limit", "value": …}`), `within` (the `id` it belongs to, where the entity above it repeats), `new` where an entity that may be found or created is created, and `concept` where the caller names a narrower one |
| `result` | `{"recorded": [ … ]}` — **exactly** the facts recorded, no more and no fewer, their order not compared; or `{"rejected_by": …}` with `entity` and `at`, as for an action. **New:** the rejection — the way to prove a status flow, which is a kind of action plus one constraint ([paper test A](../../../appendix/graph-paper-test-a.md), F7) |

**A fact recorded** is written at the level of meaning: `entity`, `property`, `value`, and one mark where the fact is not a plain value — `added`, `ended`, `corrected`, `retracted`. It does not say which earlier fact is replaced: the caller need not know, and the example need not either. [The rule](#from-a-call-to-facts) says it. **A fact that ends or retracts the value of a property with one value carries no `value`**: the value in force is the one that ends. Of a property with many values, it carries the value that ends, since that says which (D-137).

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

Whole documents: [`conformance/module-text/system/`](../../conformance/module-text/system/demo.team@v1.json).

#### The extensions of the rule language

From [calculation rules and constraints](05-rules-and-examples.md#calculation-rules-and-constraints) (D-73, D-89), [values](04-vocabulary.md#values) (D-78, ordered choices), and [honest answers](../c3-evaluator.md#honest-answers) (D-102, the two reason kinds). The names and the call forms are **new**, and so are the answers given below where the decisions were silent.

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

##### Repeat until

`iterate(initial: a, step: s: …, until: s: …, limit: 30)` — level 4, bounded iteration.

| Part | Content |
|---|---|
| `initial` | The starting state: any value, also a record |
| `step` | A binding of one name: the next state from the state |
| `until` | A binding of one name: yes or no, asked of the state |
| `limit` | The most steps taken. **A whole number more than zero, written in the formula as a fixed value** — never computed, never a setting. *(D-160)* At most the bound of the mandatory quality rules, or freezing is refused |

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

**Exact fractions swell in an iteration** *(measured with Python's exact fractions)*. Newton's step for the root of 2, `(x + 2 ÷ x) ÷ 2`, with nothing rounded: the denominator has about 391 digits after 10 steps, 401,369 after 20, and 1.6 million after 22, which took 12.7 seconds. With the state rounded to 12 decimals in every step: 12 digits after 20 steps. The format adds no part for this: the author rounds inside the step, and the Studio warns of a step that does not. A search by halving does not swell: its denominators only double.

##### Text: `length`, `cut`, `join`, `contains`, `text`

| Operation | Result |
|---|---|
| `length(t)` | The number of characters of `t`, **as Unicode numbers them** (code points). A document keeps text in the normal form NFC, so `é` is one; a thumb with a skin tone is two |
| `cut(t, from: 5, count: 4)` | `count` characters of `t`, starting at the character `from`; the first is 1. Beyond the text, a start below 1, or a count below 0: **not computable: outside the domain of the function** — never a shorter text |
| `join(k, with: "-")` | The texts of the collection `k`, in its order, with the text `with` between them. A collection with no order and members that differ: not computable, undefined order |
| `contains(t, part)` | Yes if `part` is found in `t`, character by character. Upper and lower case differ. *(D-160)* No operation of upper and lower case in v1; added when a real need appears |
| `text(x)` | A number or a date as text, **in the one writing of this document**: `-1500.5`, `2026-10-06`. A number with a unit: not computable, unit mismatch — the author divides by the unit first. A number that does not terminate: not computable, needs rounding *(D-160)* **An instant** is written one way, in the organisation's time zone, fixed at birth: `2026-11-01T00:00:00+07:00`; another zone with the named argument `zone`. **A choice** gives its name; **yes or no** gives `yes` or `no`. Words for people — the name of a month, a label — are content, in a library |

`text` is **new**, a widening named openly — the decisions name only the first four: without it a document number or the content of a message cannot be put together. The format of a country — a thousands mark, the name of a month — is content, written in a library from these.

*(D-160)* **The result of every operation on text is put in the normal form NFC**, so that two texts that look the same are the same, and `length` counts as the reader sees. A joined text has no language. **The names `count` and `with`**, taken from the notation's own words, are kept: one name in the notation and in the document.

##### Functions with a written precision

`root(x, n, to: p)`, `exp(x, to: p)`, `ln(x, to: p)`, `sin(x, to: p)`, `cos(x, to: p)`, `atan(x, to: p)`, `pi(to: p)`.

1. **The precision `to` is a number more than zero, written in the formula as a fixed value**; *(D-160)* not finer than the bound of the mandatory quality rules, or freezing is refused.
2. **The result is the largest multiple of `to` that is not more than the true value** — as `floor_multiple`, the one rounding of the core. So the result is exact, and the same on every machine.
3. `root(x, n, …)`: `n` is a whole number, 2 or more. The root takes the unit with it: the root of `m²` is in `m`, and `to` is written in that unit. A unit whose powers do not divide by `n`: not computable, unit mismatch.
4. The others take and give a number without a unit. **An angle is a number without a unit, in radians**; degrees are converted with `pi`.
5. Outside the domain — the logarithm of zero or less, an even root of a negative number — the result is **not computable: outside the domain of the function**. *(D-160)* An odd root of a negative number is computed: the third root of −8 is −2. A logarithm to another base, a tangent, and the other inverse functions are written from these seven, in the calculation library.

`power(a, n)` of the core stays the way to a whole power. A power that is not whole is `exp(n × ln(a, …), …)`.

##### Descending order, and a filter

| Written | Meaning |
|---|---|
| `fold(k, order_by: x: …, descending: yes, initial: …, step: …)` | The members are gone through in **the exact reverse of the ascending order, the tie-breaker included**. Without `order_by`, on a collection that has an order: from its last member to its first. Written only as `yes`; left out otherwise |
| `filter(k, x: condition)` | The members of `k` for which the condition is yes, **in the order of `k`**; a collection with no order stays without one. For any collection, also groups and records worked out in the rule |

The tie matters: with two receipts on one day, last in first out gives 2,100 when the tie is reversed too, and 1,950 when it is left as it is (an example of `demo.stock`).

##### Reading the action

In a constraint that reads the action, beside `this_action.actor` and `this_action.approver`:

| Written | Gives |
|---|---|
| `this_action.kind` | The kind of action the action names. Compared with a kind by its name, as a choice is: `this_action.kind = approve_order`. *(D-160)* A kind of another module is named as every name is, by the standard's rules of address: by its short name where that is unique among the modules used, by its full address otherwise; the compiler refuses a name it cannot tell apart. The compiler looks the name up |
| `this_action.task` | The task of an agent's action, an entity |
| `this_action.on_behalf_of` | The party the action is on behalf of, an entity; its properties are read as any entity's: `this_action.on_behalf_of.position` |

Each is **empty** where the action carries none: an action through the general door has no kind, a person's own action no task. A comparison with an empty value is not computable, and a constraint that is not computable counts as not met (`form/06` §2.12); so `this_action.kind = approve_order` rejects every action through the general door, an import among them. Guarded with `exists`, as the standard guards the approver.

In an example, the action states them as it states its actor: `"action_kind": "approve_order", "task": "t1", "on_behalf_of": "sam"`.

##### Ordered choices

`"ordered": true` on the card of a **closed** list: its choices are in order as listed, and `<`, `≤`, `>`, `≥` hold between two choices of that list. Written only as `true`. On an open list or a code list it is refused.

### The read rule

*(D-181)* **The read rule.** The meaning of combining rules is the graph's ([read rules](09-read-rules.md#read-rules), D-82); how the read gate judges with them is [C12](../c12-read-gate.md).

| Part | Content |
|---|---|
| `applies_to` | `concept` — the concept. `properties` — a list of its properties and computed properties, by name. Without `properties` the rule is for the whole concept |
| `closes` | Written only as `true`. A rule opens, unless it says this |
| `condition` | A formula that gives yes or no. `this` is the entity read. Two values are the read rule's own: `{"op": "reader"}`, the entity that reads, and `{"op": "question_time"}`, the valid time asked about |

```json
"a_lead_sees_the_salaries_of_the_team": {
  "form": "read_rule",
  "label": {"en": "A lead sees the salaries of the team"},
  "applies_to": {"concept": "Employee", "properties": ["salary"]},
  "condition": {"op": "equal",
                "a": {"op": "get", "name": "lead",
                      "from": {"op": "get", "name": "department", "from": {"op": "this"}}},
                "b": {"op": "reader"}}
}
```

**The mark "opened only when named"** — the property card's `named_only`, written only as `true` ([principle 9](#principles)). A property so marked is **not opened by a rule for its concept**; only a rule that names it opens it. **Every personal property is opened only when named** (D-25), with or without the mark. Set by the owner of the property, so that a vendor can keep an ordinary property — a cost price — narrower than its concept without marking it personal, which would also make it open to redaction (FACT-23). Changing it is a change of who may see what, reported as a behaviour change (D-82). Candidate for the standard: CF-46. *D-186:* **a computed property that passes such a value on unchanged must carry the mark too** — the compiler refuses it otherwise, as for personal values (D-160).

**What the card means.**

| # | Rule |
|---|---|
| 1 | **A rule for a concept** makes an entity of that concept *be there* for the reader — it appears in lists, and can be asked about — and opens every property of it **that its module knows** — its own, and those of the modules it uses — **except properties opened only when named**, personal ones among them. A property that another module adds is opened by that module's own rules |
| 2 | **A rule that names properties** opens or closes those, personal ones included, and says nothing of whether the entity is there. One rule may name several properties of one concept |
| 3 | **Readable = some rule opens it, and no rule of the organisation closes it.** A closing wins over every opening (D-82, point 3) |
| 4 | **A value is read only where its entity is there for the reader.** A rule that opens a property to readers for whom no rule opens the concept opens nothing |
| 5 | **A closing for a concept closes the entity**: whether it is there, and so every property of it. A closing that names properties closes those only |
| 6 | **A condition that is not computable, or empty:** an opening does not open, and a closing closes (D-104), for every reader ([C12, how it judges](../c12-read-gate.md#how-it-judges), D-182). *D-186:* `and` and `or` are read from the left (`form/06` §2.9), so a side that cannot tell, written first, decides; the Studio advises writing the reader's side first, and **the gate never reorders a condition** |
| 7 | **Two times.** `T` in a condition is the time of reading, given by the read gate; everything the condition reads is read at that time, as known then. `question_time` is the valid time the question asks about; `at(question_time, …)` reads at it — *D-186:* for a history, each row's own valid time; for a range, its start, as the standard reads `at` with a range. **The time "as known at" of a question is given to no rule**: rights do not depend on when something became known |
| 8 | **Which rules apply** — whether the entity is of the concept a rule names — is read at the two times of the question, not at the time of reading |
| 9 | **A rule for a concept holds for the concepts below it** |
| 10 | **The condition is always written.** "Open to everyone" is a condition that is yes. A card with no condition is a half-done draft, and opens nothing |
| 11 | **`reader` and `question_time` are written in the condition of a read rule, and nowhere else**; *in "may see" of an agent workflow too, with its own two values ([below](#the-agent-workflow))*. *D-257:* **`reader` also** in the parameters of a named reading (D-198), and in a view — its conditions for showing and its sources of values ([C13](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof), D-255). *D-372:* **`reader` also** in a role's condition of [the navigation](#the-navigation). A condition shared by several rules is a helper that takes the reader as a parameter |
| 12 | **The organisation's own modules** — where a closing may be written — are those whose owner is the organisation's account ([C10](../c10-module-lifecycle.md#installing), D-39); checked for a set of modules when it is installed |

Refused by form: what a rule applies to written as one text with a dot; a list of properties with no member, or one that names a property twice; `closes` written as `false`; a condition written as text; a list of readers on the card; an unknown value in a formula; `named_only` written as `false`.

#### The example of a read rule: sees

| Part | Content |
|---|---|
| `facts` | The starting facts, as in every example |
| `reader` | The entity that reads. It may be one of which the facts say nothing |
| `on_behalf_of`, `workflow` | *D-186:* for an agent as reader — the person it acts for, and its workflow, if any ([C12, who reads](../c12-read-gate.md#who-reads)) |
| `read_at` | The time of reading |
| `questions` | A list. Each has `entity`; `property`, or none for "is this entity there for the reader"; `T` and `R`, the two times of the question; and its `result` |
| `result` of a question | `{"visible": true}`, or a closed answer **with its reason**: `{"closed": "no_opening"}` — no rule opens it, or none could tell; `{"closed_by": "<the address of the closing rule>"}`; `{"closed": "not_there"}` — the property of an entity that is not there for the reader; *D-186:* `{"closed": "floor"}` — closed by the floor ([C12](../c12-read-gate.md#concept-and-boundaries)) or, for an agent with no workflow, a personal value. **An entity not there** is answered `no_opening` or `closed_by`. **A closing that closes because it cannot tell** reports `closed_by`. A rule is named as everywhere in the document, by its name ([principle 6](#principles)). Not the value: a value is stated by an example of the kind `compute` |

**A closed answer always states why** (D-181), as a rejection names the constraint that rejected (`form/08`): an answer closed for another reason than the author meant fails, instead of passing.

```json
"the_organisation_closes_directors_salaries": {
  "form": "example", "kind": "sees", "zone": "+07:00",
  "facts": {"as_in": "finance_staff_read_the_payroll", "rows": [ … ]},
  "reader": "fina", "read_at": "2026-11-16",
  "questions": [
    {"entity": "dewi", "property": "salary", "T": "2026-11-16", "R": "2026-11-16", "result": {"closed_by": "directors_salaries_are_closed_to_finance"}},
    {"entity": "dewi", "T": "2026-11-16", "R": "2026-11-16", "result": {"visible": true}},
    {"entity": "ani", "property": "salary", "T": "2026-11-16", "R": "2026-11-16", "result": {"visible": true}}]
}
```

An example of the kind `sees` has no `action`, `call`, `steps`, `message`, or `send`; a question of it takes no arguments. `reader` and `read_at` belong to this kind only. The rules that count are those of the module set of the example (`form/08` §2.2): the example of a vendor's module proves its defaults, and the example of the organisation's module proves how the three layers combine.

**A field of a message is one property**, judged as one value under its own read rule — a computed property among them counting as one value (D-107) — with the one who receives as reader, and the time of the decision as the time of reading and of the question (D-186). **The one who receives a message** is stated in the result of an example of the kind `message_out`, by `closed`: the fields closed to the one who receives, each by its path ([the example of a message out](#the-example-of-a-message-out)). How a trace shows its closed parts: [C12, what is released](../c12-read-gate.md#what-is-released-and-how) (D-183). *D-184:* a member of a group that repeats closed to the one who receives — the whole message is not sent; the address of a message is not judged ([C12, messages out](../c12-read-gate.md#messages-out-and-exports)).

**Quality.** A read rule that no example sees — dropped from the set, no example fails — is a health measure, never a refusal ([C10 Quality](../c10-module-lifecycle.md#quality)). *D-182:* the Studio warns where a closing reads a value that may be empty, and advises where an example shows a value visible and the entity it refers to not there ([C12](../c12-read-gate.md#how-it-judges)).

**Its conformance suite:** the six documents of [`module-text/read/`](../../conformance/module-text/read/demo.hr@v1.json) (D-135). *D-396:* every closed answer states its reason, as the stand-in for the read gate gives it, and a reason changed is caught.

### The reaction

*(D-193)* **The reaction.** Its meaning is the graph's ([reactions](07-reactions.md#reactions), D-80) and C5's ([C5](../c5-reactions-and-clock.md)).

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card | |
| `concept` | The concept watched | |
| `condition` | A yes/no formula in the ordinary rule language; `this` is the entity watched | |
| `consequence` | **One** thing to do: see below | |
| `once_per` | `{"period": "day"}` — `day`, `week`, or `month` of the calendar, in the organisation's time zone; and `key`, a formula on `this`, left out for the entity itself | Once for each entity, armed again only when the condition becomes no |
| `late` | `fire_marked` or `skip` | Current only |
| `at_install` | `fire_existing` (D-189) | The baseline |
| `gather` | `window`, an amount of time, and `key`, a formula on `this` | Nothing is gathered |

**The consequence** names exactly one of three:

| Written | Does |
|---|---|
| `{"action_kind": …, "entities": {…}, "given": {…}}` | Calls a kind of action. `entities` gives each entity of the action, and `given` each part, by a formula |
| `{"mapping": …}` | Sends through an outgoing mapping |
| `{"workflow": …}` | Wakes an agent through a workflow |

**Three values are the firing's own**, read only in the formulas of the consequence: `{"op": "since"}`, when the condition became yes; `{"op": "learned"}`, when that was learned; `{"op": "late"}`, yes or no ([C5](../c5-reactions-and-clock.md#a-reactions-own-action)).

1. **When the condition is evaluated is not written**: the compiler derives it (D-80).
2. **An amount of time is written as a fixed value** — a number more than zero with its unit, `{"number": "15", "unit": {"minute": "1"}}` — never computed and never a setting.
3. **`once_per` without `period` has no key**: a key with no period is refused (D-189).
4. **Only a reaction that wakes a workflow gathers** (D-191).
5. **A formula of the consequence is read at *T* = `since`**, at the position of the change for a kind of action (D-190, D-193); it reads `this` — or, for once per key, the key — and the three values. To read who holds a role now, a formula reads it at `learned`; the Studio advises it for a reaction marked `fire_marked` (D-193).
6. **A reaction gives each entity of its kind of action once**: no entity that repeats.
7. The name of a mapping or a workflow stays a name ([principle 6](#principles)). A mapping so named is about the concept the reaction watches.
8. **For the condition of a reaction, the Studio does not advise guarding an optional value with `exists`** (D-189).

```json
"raise_price_on_low_margin": {
  "form": "reaction",
  "label": {"en": "Raise the price when the margin is low"},
  "concept": "Item",
  "condition": {"op": "less", "a": {"op": "get", "name": "margin", "from": {"op": "this"}},
                              "b": {"op": "value", "value": {"percent": "8"}}},
  "consequence": {"action_kind": "set_price",
                  "entities": {"item": {"op": "this"}},
                  "given": {"price": {"op": "multiply", "a": {"op": "get", "name": "list_price", "from": {"op": "this"}},
                                                        "b": {"op": "value", "value": {"number": "1.03"}}}}},
  "once_per": {"period": "day"}
},
"reorder": {
  "form": "reaction",
  "concept": "StockPoint",
  "condition": {"op": "less", "a": {"op": "get", "name": "projected", "from": {"op": "this"}},
                              "b": {"op": "get", "name": "reorder_point", "from": {"op": "this"}}},
  "consequence": {"workflow": "purchasing_agent"},
  "late": "fire_marked",
  "at_install": "fire_existing",
  "gather": {"window": {"number": "15", "unit": {"minute": "1"}},
             "key": {"op": "get", "name": "preferred_supplier",
                     "from": {"op": "get", "name": "item", "from": {"op": "this"}}}}
}
```

#### The example of a reaction

An example of the kind `react` (D-77, D-80): its starting `facts` and its `steps`; no `action`, `call`, or `questions`.

| Part of a step | Content |
|---|---|
| `clock` | The clock is run to this time. Or: |
| `action` | An action is recorded, as in the other kinds of example |
| `fires` | **Exactly** the firings the step sets off. An empty list: nothing fires |
| `corrected` | The earlier firings, by `reaction`, `entity`, and `at`, that go on the list of firings set off by knowledge later corrected at this step (D-192) |

| Part of a firing | Content |
|---|---|
| `reaction`, `entity` | The reaction, and the entity it fires for |
| `at` | ***since*** (D-190). In a step that is an action it may be left out: then it is when the action's change begins |
| `late` | Written only as `true`, in a step that is an action (D-193: the change begins before the day of recording) |
| `entities`, `given` | For a kind of action: the action expected, **compared with the action the example kernel computes** (D-190) |
| `key`, `members` | For a reaction that gathers: the key of the group, and its members, each with `entity`, `at`, and `late` where it is |

1. **The starting facts are the baseline** (D-189): the clock starts at the latest recorded time among them, and what is yes then does not fire.
2. The steps are in the order of time; a firing set off by time alone is stated in a step of the clock.
3. **An example records nothing by itself.** Where a later step needs the facts of a consequence, the example states that action as a step of its own.
4. Nothing is ever sent, and no agent is woken (D-80). The system entity, the actor of a firing, is only a name, as every actor in an example (D-88).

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

**The variants the graph asks for** *(D-351)*:

| Variant | Written as | Example in [`reactions/`](../../conformance/module-text/reactions/demo.dunning@v1.json) |
|---|---|---|
| Fires, and does not fire | A step with a firing; a step with an empty list | `critical_result_recorded`, `normal_result_recorded` |
| Does not fire twice | A later step with an empty list, the condition still yes | `reminder_on_the_first_day`, `no_second_proposal_while_below` |
| Late knowledge | A step that is an action with an earlier valid time; the firing marked `late`, or none | `receipt_corrected`, `appointment_learned_late` |
| Does not fire when a version is installed | Starting facts for which the condition is yes already; the clock run; an empty list | `already_overdue_at_the_start` |
| Fires at installing with `fire_existing` | Starting facts for which the condition is yes already; the firing marked `at_install` | Not yet written — [debt](../../conformance/README.md#known-debt) |
| A firing on the list of corrections | A step that is an action correcting a fact a firing used; the firing marked `corrected` | Not yet written — [debt](../../conformance/README.md#known-debt) |

**Its conformance suite:** the documents of [`module-text/reactions/`](../../conformance/module-text/reactions/demo.dunning@v1.json) (D-135); what they still lack: [known debt](../../conformance/README.md#known-debt).

### The incoming mapping

*(D-206)* **The incoming mapping.** Its meaning is the graph's ([mappings](08-mappings.md#mappings), D-81) and the doors in's ([messages from outside](../c6-doors-in.md#messages-from-outside), D-197). The outgoing mapping, and the examples `message_out` and `answer`, belong to the doors out, C11: [below](#the-outgoing-mapping).

**Set by the doors in:**

| What | Rule | Decision |
|---|---|---|
| The sender | One outside system — a setting — **or every outside system of a concept** | D-197, point 3 |
| Formats | **JSON, a web form, and CSV**, each row one message; XML not in v1 | D-197, point 6 |
| Text | Put in the Unicode normal form NFC | D-197, point 6 |
| The raw message | Kept as evidence only where the mapping is marked `keep_raw` | D-197, point 7 |
| No mapping fits | **Answered "received"; nothing recorded.** Two mappings of one sender that can fit one message are refused at freezing | D-197, point 4 |
| What is refused | **The doors refuse only what is not readable.** A value they cannot change goes on **as written**; a field not there leaves its part not given; finding an entity is the write gate's. So a missing field, a value of the wrong shape, a code not in the table, and an entity not found **become rejections by the write gate**, with its reasons | D-194, point 3; D-96; D-197 |
| The number in a header | `number` may name **a header of the call**, `{"header": …}`; a message in an example states its `headers` — *a widening, named openly* | D-215 ([C11, delivering once](../c11-doors-out.md#delivering-once)) |

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card | |
| `sender` | The setting that names the outside system — that entity is the actor of the action —, or `{"concept": …}`: **every outside system of that concept**, each the actor of its own messages | |
| `match` | A list of `field` and `equals`, a fixed text. All must hold | Every message of the sender |
| `number` | The field that holds the number of the message — *D-215:* or `{"header": …}`, a header of the call that holds it, its name compared without case. **The request key is the sender with this number** (D-97, D-197) | |
| `valid` | `field` and `time`: the valid time of the call | Given by the write gate, equal to the recorded time (D-196) |
| `action_kind` | **One** kind of action | |
| `entities` | What gives each entity of the kind of action, by its name | An entity that is always new, and does not repeat, is created once |
| `given` | What fills each part of the kind of action, by its name | The part is not given |
| `reason` | A fixed text, or `{"field": …}` | No reason. A kind that requires one then rejects the action |
| `keep_raw` | Written only as `true`: the raw message is attached to the action as evidence — *D-207:* and kept with the rejection record, so a person may send it again ([C6](../c6-doors-in.md#closing)) | Not kept |

**A field is named by its path**: the names from the top of the message, a list — `["data", "object", "id"]`. Inside a group that repeats, from the member. In a web form or a CSV row, a path of one name. Structure, not a small language of dots (principle 4).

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

1. **Exactly one mapping fits a message**, checked at freezing. A message that none fits is answered "received" and records nothing. A mapping that an outgoing mapping names as its `answer` reads answers only, and is never chosen for a message that arrives by itself.
2. **A number is read from its digits**, never through a machine fraction: 1,500,005 cents are 15,000.05, and not 15000.050000000001.
3. **"Direct" reads by the type of the property**: into a text, a text as it is or a number as its digits are written; into a number, a JSON number or a text written as the module text writes a number — digits and a point, `-` for negative, no thousands mark ([values](#values)) (D-207); into yes or no, `true` or `false`. An outside identifier is often a JSON number, and is a text with us.
4. **An instant with no offset is no instant. A time finer than a second is cut to the second.**
5. **An entity is found if exactly one holds the identifier**, looked up **as known when the message arrives, not at the valid time of the call** — an identifier is a name, not a state; looked up at the valid time, an order that arrives late would create its customer a second time. **The write gate does it**, inside the gate (D-96, D-159); not found, or found twice, rejects the action.
6. **A mapping states no fact that its kind of action does not declare.** The identifier of an entity that is created is given as an ordinary part of the kind of action, marked `when_new`.
7. **`null` is a field that is not there.** Not there for the number: no request key, so refused at the door as not readable (D-194, point 3). For another part: the part is not given, and the write gate judges what is required.
8. **A value the doors cannot change goes on as written**, as the text received: a code not in the table with no row "otherwise", or a number or a time that does not read. The whole value goes on as written: **no scale and no unit are applied to it** *(D-207)*. The write gate rejects it, or accepts it as written (D-194, point 3).
9. **A code table is a list of rows**, not an object of codes: an outside code need not be plain ASCII, and a key must be (principle 8).
10. **The setting that names an outside system is filled at installing**, as other settings with no default; the entity belongs to the organisation, not to the module. *D-207:* **it refers to the party it belongs to**; with a sender of a concept, a constraint of the module ties the actor to what it touches, and the Studio warns where none does ([C6](../c6-doors-in.md#closing)).
11. **A reason and an approval.** A kind of action that requires a reason takes it from `reason`. **An approval has no rule of its own here**: the write gate judges it as for any actor, and an outside system never approves — the approver is always a person (D-26). An action that needs one waits as a proposal, or is covered by an advance approval with its limits (D-21).

**Not written by any change, a limit stated openly:** a unit named by a field, as for several currencies; a code to yes or no; a member of a list by its place; a part of a line read from the top of the message; a list of plain values for a part with many.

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
"supplier_confirmation": {
  "form": "incoming_mapping",
  "sender": {"concept": "Supplier"},
  "match": [{"field": ["type"], "equals": "order.confirmed"}],
  "number": ["message_id"],
  "action_kind": "record_supplier_confirmation",
  "entities": {"order": {"field": ["our_order_number"], "find": "order_number"}},
  "given": {"confirmed_date": {"field": ["delivery_date"], "time": "iso_date"}},
  "keep_raw": true
}
```

#### The example of a message in

An example of the kind `message_in` — decided as "message in → action" (D-81, D-77): its starting `facts`, a `message`, and its `result`; no `action`, `call`, `steps`, or `questions`.

| Part | Content |
|---|---|
| `message` | `sender`, the outside system; `received`, the time; `text`, **the message as it is received, kept as a text** — a document holds no JSON number, and a message does; *D-215:* `headers`, a list of `name` and `value`, where the mapping reads its number from one |
| `result` | One of the four below |

| `result` | Content |
|---|---|
| `{"call": {…}}` | The call the message becomes: `mapping`, `number`, `action_kind`, `actor`, `valid`, `reason`, and `entities` as in [the example of a call](#the-example-of-a-kind-of-action-a-call). An entity created is named as the example likes, and marked `new` where it could have been found; **two results are compared up to the names of the entities created** (D-137). A value that goes on as written is the text received |
| `"rejected_by"`, with `entity` and `at`, beside the call | The write gate rejects the action — a constraint, a rule of the standard, or its own check: a part required not given, a value of the wrong type, an entity not found. **The mapping judges nothing: the message still becomes its call** |
| `{"received": true}` | No mapping fits: nothing recorded |
| `{"refused": "not_readable"}` | Refused at the door: not readable in its format, or no number |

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
}
```

Whole documents: [`module-text/mappings/`](../../conformance/module-text/mappings/demo.stripe@v1.json); what they still lack: [known debt](../../conformance/README.md#known-debt).

### The outgoing mapping

*(D-214)* **The outgoing mapping.** Its meaning is the graph's ([mappings](08-mappings.md#mappings), D-81) and the doors out's ([C11](../c11-doors-out.md#specification)); the release of its content, the read gate's ([messages out](../c12-read-gate.md#messages-out-and-exports), D-184).

**Set by the doors out:**

| What | Rule | Decision |
|---|---|---|
| The mark "safe to send again" | `safe_to_send_again` | D-208 |
| The shape of a call | `http`: method, body, fixed headers, the header of the key, a path | D-209 |
| Proving who calls | `proof` in `destination`, from a closed list | D-209 |
| An e-mail | **Exactly the fields `subject` and `text`**, plain text | D-210 |
| A field | Also **a list of fixed length**, `list`, and **the task's token**, `task_token` | D-212 |
| The ceiling per day | `ceiling`: the default; the organisation's value is a setting | D-213 |
| A message not sent | `not_sent` in the result of an example, with its reason | D-210 |
| The address | **A property of the recipient's entity**; for an outside system, **a setting**, the path of the call after it | D-184, D-210, D-215 |
| The path of a call | A text, or **a list of parts**: fixed texts and properties of the concept | D-209, D-216 |

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card | |
| `concept` | **The concept the message is about.** A reaction that names the mapping hands it the entity it watches (D-193) | |
| `channel` | `http` or `email` | |
| `destination` | Where it goes, and to whom: below | |
| `fields` | The fields of the message, by the name the outside uses: below | |
| `http` | The shape of a call: below. **Required for `http`; not written for `email`** | |
| `safe_to_send_again` | Written only as `true`: **the recipient recognises the key of the sending, or a message received twice does no harm** (D-208) | Not safe: a message whose outcome is not known is not sent again |
| `ceiling` | **The default ceiling of messages a day**, a whole number above 0; the organisation changes it as a setting of the base module System (D-213) | The system's default, 1,000 a day *(an assumption)* |
| `answer` | The incoming mapping that reads the answer ([the incoming mapping](#the-incoming-mapping), rule 1) | No answer read |

| Part of `destination` | Content |
|---|---|
| `recipient` | A property of the concept that gives **the entity who receives**. The content is released with that entity as reader (D-110) |
| `system` | Instead of `recipient`: an outside system, by the setting that names it ([the incoming mapping](#the-incoming-mapping), rule 10) |
| `address` | The address, a text. **With `recipient`: a property of the recipient's entity**, read at the position of the decision — an e-mail address, or the address of a call (D-184, D-210). **With `system`: a setting**, the base address of the outside system; `http.path` goes after it (D-209). Not judged as content (D-184, D-215) |
| `secret` | The name of a secret, kept per kind of kernel in the vault (D-57); never the secret |
| `proof` | For a call: `way` — `header_key`, `name_and_password`, `body_signature`, `secret_address`, or `google_service_account` (D-209); `header`, the header of a key, only for `header_key`. Not written for an e-mail: its account is a setting |

| `http` | Content |
|---|---|
| `method` | `GET`, `POST`, `PUT`, `PATCH`, or `DELETE` |
| `body` | `json` or `form`. Not written for `GET`; required otherwise |
| `headers` | Fixed headers: a list of `name` and `value`, both texts — a header's name is not a key of JSON (principle 8) |
| `key_header` | **The header that carries the key of the sending** — the identity of the decision to send (D-211). Left out where the recipient recognises no key (D-215) |
| `path` | A path put after the address: **a text**, or, where a part of it is a value, **a list of parts** — each a fixed text, or `{"property": …}`, one property of the concept, recorded or computed (*D-216*). A list holds at least one property; a path of fixed parts only is one text. The value is a text or a whole number, **put in as one segment** — a `/` in it does not make two |

| A field | Content |
|---|---|
| `{"property": …}` | One property of the concept, recorded or computed |
| `{"value": …}` | A fixed value |
| `{"fields": {…}}` | A group of fields |
| `{"each": …, "fields": {…}}` | **A group that repeats**: once for each entity the property `each` gives — the lines of an order. Its fields are properties of that entity |
| `{"list": […]}` | **A list of fixed length**: its members are fields (D-212) |
| `{"task_token": true}` | **The token of the woken task**, issued by identity; only in a mapping about tasks (D-212) |

1. **One property for each field** (D-210). A property of another concept named as a field is **refused at freezing**; the content is always computed, and the card holds no formula.
2. **A field takes a text, a number without a unit, yes or no, a date, or an instant.** A number with a unit is divided by its unit in the rule. A choice and an entity are not sent: the rule gives the outside code, or the outside identifier.
3. **An empty value: the field is left out — in a list of fixed length, the member** (D-215). **A field not computable, or an address that is empty: the message is not sent**, the result naming its reason (D-210).
4. **A group from a collection with no order has no order**; an example compares it without its order. *A limit stated openly:* a text has no order, so a list cannot be put in the order of a name (D-210).
5. **An e-mail has exactly the fields `subject` and `text`**, both plain text, one recipient (D-209, D-210). **Its text is one value**, judged under its own read rule with the one who receives as reader (D-107): a module that puts a value into a text closes the text where that value would be closed. A message whose parts must be closed one by one goes by a call. *D-215:* **the Studio warns** where a field is computed from a property closed to some readers while its own property is not closed as tightly ([C10](../c10-module-lifecycle.md#quality)).
6. **A mapping that wakes an agent** is about the concept of tasks: **its fields hold only the identity of the task, its token, and fixed values or settings**; any other property is refused at freezing (D-212).
7. **A pair of mappings between two Unitis is written once** by the module's author and proved by a pair example (D-210).
8. **A property in the path of a call is content** (*D-216*): judged as a field, under its own read rule with the one who receives as reader (D-110); closed, the message is not sent, the part named `["http", "path", i]` by its place in the list. **Empty: the call has no address** — the message is not sent, reason `no_address`. Not computable: reason `not_computable`, with the same name. *The address itself is still not judged* (D-184).
9. **How the content of a call is written** — JSON or a web form; a number as its digits; an instant in the formats of the way in — is mechanism (D-209), not on the card.

```json
"create_stripe_invoice": {
  "form": "outgoing_mapping",
  "concept": "Invoice",
  "channel": "http",
  "http": {"method": "POST", "body": "form", "key_header": "Idempotency-Key", "path": "/v1/invoices"},
  "destination": {"system": "payment_system", "address": "stripe_address", "secret": "stripe-key",
                  "proof": {"way": "header_key", "header": "Authorization"}},
  "safe_to_send_again": true,
  "fields": {
    "customer": {"property": "stripe_customer"},
    "amount":   {"property": "total_in_cents"},
    "currency": {"value": {"text": "idr"}},
    "metadata": {"fields": {"invoice_number": {"property": "document_number"}}}
  },
  "answer": "stripe_invoice_created"
},
"wake_with_a_workflow_key": {
  "form": "outgoing_mapping",
  "concept": "Task",
  "channel": "http",
  "http": {"method": "POST", "body": "json", "key_header": "Idempotency-Key", "path": "/v1/sessions"},
  "destination": {"system": "agent_platform", "address": "agent_platform_address", "secret": "agent-platform-key",
                  "proof": {"way": "header_key", "header": "x-api-key"}},
  "safe_to_send_again": true,
  "fields": {
    "agent":     {"value": {"text": "agent_01"}},
    "vault_ids": {"list": [{"value": {"text": "vlt_purchasing"}}]},
    "events":    {"list": [{"fields": {"type": {"value": {"text": "user.message"}}, "text": {"property": "wake_text"}}}]}
  }
}
```

#### The example of a message out

An example of the kind `message_out` — decided as "facts → message out" (D-81, D-77): its starting `facts`, the decision to send, and its `result`; no `action`, `call`, `steps`, or `questions`. **It runs without sending** (D-81).

| Part | Content |
|---|---|
| `send` | The decision to send: `mapping`, `about` (the entity), `at` (the time of the decision). **The content is computed at that time, as known then** (D-107) |
| `result` | What is sent, or why not: below |

| `result` | Content |
|---|---|
| `recipient` or `system` | The entity that receives |
| `address` | The address, a value |
| `fields` | By field: a value; `{"fields": {…}}` for a group; a list of members for a group that repeats; `{"list": […]}` for a list; `{"task_token": true}` where the token goes — its value is identity's, never in an example |
| `closed` | Instead of `address` and `fields`: **the fields closed to the one who receives**, each by its path — a list of names, as a field of a message is named; for a group that repeats, the path names the group and the field, without a place in the list. The message is not sent ([the read rule](#the-read-rule), D-184) |
| `not_sent` | Instead of `address` and `fields`: `reason` — `not_computable`, with `fields`, the paths of the fields not computable; or `no_address` (D-210). *The two other reasons — cancelled at the ceiling, a test kernel — cannot happen in an example kernel, which sends nothing (D-213).* A part closed is written `closed`, above, not as a reason of `not_sent` (D-215) |

```json
"a_reminder_in_english": {
  "form": "example", "kind": "message_out", "zone": "+07:00",
  "facts": { … },
  "send": {"mapping": "reminder_email", "about": "inv7", "at": "2026-11-01T00:00:00+07:00"},
  "result": {"recipient": "ana", "address": {"text": "ana@toko.example"},
             "fields": {"subject": {"text": "Reminder: invoice INV-7"},
                        "text": {"text": "Invoice INV-7 of 1000000 IDR was due on 2026-10-31."}}}
},
"a_reminder_with_no_address": {
  "form": "example", "kind": "message_out", "zone": "+07:00",
  "facts": { … Ana has no e-mail address … },
  "send": {"mapping": "reminder_email", "about": "inv7", "at": "2026-11-01T00:00:00+07:00"},
  "result": {"not_sent": {"reason": "no_address"}}
},
"a_message_with_a_closed_part_is_not_sent": {
  "form": "example", "kind": "message_out", "zone": "+07:00",
  "facts": { … the doctor on duty is not the attending doctor of this patient … },
  "send": {"mapping": "critical_result_notice", "about": "r2", "at": "2026-11-16T08:00:00+07:00"},
  "result": {"recipient": "dr_adi", "closed": [["patient"]]}
}
```

#### The example of an answer

An example of the kind `answer` — decided as "answer → facts" (D-81, D-77): its starting `facts`, the decision to send that the answer answers, the `message` that comes back, and its `result`, as in [the example of a message in](#the-example-of-a-message-in). The message has no `sender`: **the answer comes on the same call**, from the system called (D-197). The mapping that reads it may name the entity the message was about with `{"about": true}`. **A refusal by the recipient is no answer**: it is a result of sending, recorded by the doors out (D-197, D-211), so an example of an answer reads only a reply that was accepted.

```json
"stripe_answers_with_its_number": {
  "form": "example", "kind": "answer", "zone": "+07:00",
  "facts": { … },
  "send": {"mapping": "create_stripe_invoice", "about": "inv8", "at": "2026-11-03T09:00:00+07:00"},
  "message": {"received": "2026-11-03T09:00:02+07:00", "text": "{\"id\":\"in_9Z\",\"object\":\"invoice\",\"status\":\"draft\"}"},
  "result": {"call": {"mapping": "stripe_invoice_created", "action_kind": "record_stripe_invoice_number", "actor": "stripe_system",
                      "entities": {"invoice": [{"id": "inv8", "given": {"number": {"text": "in_9Z"}}}]}}}
}
```

**Its conformance suite:** the six documents of [`module-text/mappings/`](../../conformance/module-text/mappings/demo.wake@v1.json) (D-135); three messages of [`module-text/read/`](../../conformance/module-text/read/demo.clinic@v1.json) whose parts are closed one by one go by a call, as rule 5 says. They prove the recipient, the address — from the recipient's entity, or a setting with the path (D-215) —, a path with a property, judged as a field and empty leaving no address (D-216), every field, a list, the token's place, "not sent" for no address, and the number of a message read from a header; what they do not yet prove: [known debt](../../conformance/README.md#known-debt).

### The agent workflow

*(D-206)* **The agent workflow.** Its meaning is the graph's ([agent workflows](10-agent-workflows.md#agent-workflows), D-83) and the doors in's ([agents at work](../c6-doors-in.md#agents-at-work), D-200, D-201).

**Set by the doors in:**

| What | Rule | Decision |
|---|---|---|
| `responsible` | May be left out: **the installer** | D-26, D-190 |
| Only the subject of the task | On, for every kind of action, in a task woken by a reaction; **switched off per kind with `beyond_subject`** | D-159; point 5 below |
| Draft operations | Names from C10's closed list, guarded by C10; **never on the card of the workflow the agent runs under** | D-169, D-205 |
| Refusals | Among the reasons: `outside_subject`; `not_there`, for an entity the agent may not see, the same answer as for one that does not exist | D-159; D-186, D-201 point 4 |
| The limit per period | Counted per workflow, and **per person in a chat** | D-201, point 3 |
| An entry reading `subject_key` where no reaction gathers | A warning before installing | D-201, point 8 |

| Part | Content | Left out |
|---|---|---|
| `label`, `definition`, and the other parts of every card | As on every card. The definition is its purpose | |
| `may_see` | By name, entries in the form of [read rules](#the-read-rule): `applies_to` and `condition`, with two values of its own, `subject` and `subject_key` | The agent sees nothing |
| `may_do` | By the name of a kind of action: `direct`, where it is recorded directly; `settings`, the settings it may change, for a generic kind that changes a setting; **`beyond_subject`**, where it may touch an existing entity outside the subject of the task | Each kind a proposal, within the subject |
| `draft_operations` | Names from the closed list of the module lifecycle (D-164) | |
| `limits` | Each kind of the fixed list, naming **the setting that carries its value**: `value_per_action`, `total_per_task`, `actions_per_task`, `task_life`; `actions_per_period` with its `window` — `day`, `week`, `month` — and its `limit`; `only_for`, by kind of action and entity of the action, a setting with many references. `value_of` says, by kind of action, which entity and property the value is | No limit |
| `used_by_people` | People may use it in a chat | Only a reaction wakes it |
| `responsible` | The setting that names who answers for it | The installer |
| `summary` | The name of an outgoing mapping, about the task ([the outgoing mapping](#the-outgoing-mapping), D-214) | |
| `wake` | *D-355:* the name of the outgoing mapping about the task that wakes the agent ([C11](../c11-doors-out.md#waking-agents)). With a field `task_token`, the permission travels as a token per task (way a); without, as a key per workflow (way b) | No agent is woken: the workflow is used only by people in a chat, and a reaction naming it is refused at freezing (D-355) |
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

1. **Authority = the party's rights ∩ the workflow.** Woken by a reaction, the party is the organisation; in a chat, the person of the task (D-83, D-200).
2. **What it may see follows the rules of [the read rule](#the-read-rule), and only opens**: what no entry opens is outside the fence. **An entry that names properties also makes the entity there**, and opens only those; the fence only narrows what the party may already see, so this opens nothing new.
3. **`subject`** is always a collection — one member where nothing was gathered —, and **`subject_key`** the key of the group, empty where nothing was gathered. A chat task has no subject. `reader` is not written here; `question_time` may be.
4. **A kind is a proposal unless it says `direct`.** A direct call of a kind that is not direct is refused, never turned into a proposal (D-93). A kind that is direct may still be proposed — **the way an agent says it is unsure**, with why in the reason (D-201, point 6).
5. **Only the subject of the task** (D-159): in a task woken by a reaction, an existing entity whose facts the action changes must be in the subject, or be its key — unless the kind says `beyond_subject`, written only as `true`. A chat task has no subject, so the rule does not apply there. **Two rules, kept apart** (D-207): this one counts the entities whose facts the action **changes**; every entity it **touches** — the subject of a fact, or one referred to — must be there for the agent, and one that does not exist counts as not there (D-201, point 4; D-207).
6. **The settings it may change are named**, and never one of its own — those its limits point to, and the one that names who answers for it: the document is refused, and a call is refused as `own_setting`, **proposed or direct** *(D-207)*.
7. **A limit names the setting that carries its value**, with the default on the card of that setting. One set of limits for each workflow in an organisation; a difference by person comes from the person's rights, by branch from a second workflow (D-201, point 2).
8. **The value of a limit of value is a property of one entity of the action**, named by kind of action; a computed property may be named.
9. **A limit per period counts actions only**, in a window of the calendar in the organisation's time zone; a week starts on Monday.
10. **What counts.** Every action recorded in the task counts — direct, or a proposal as one action; an attempt refused never counts. A limit of value, and "only for", hold for a direct action only: a proposal is judged by the person who approves it. A value that cannot be set against its limit counts as reached (D-108).
11. **A task is alive** from its start up to its end, not at it.
12. **The summary** is an outgoing mapping about the task, computed from the actions really recorded (D-83).
13. **`used_by_people`** says only yes. Who may use it is identity's: whoever may allow a client (D-175, D-201 point 3).
14. **Draft operations** are guarded by the module lifecycle (D-169); never on the card of the workflow the agent runs under (D-205).
15. **The brief** is read by nothing in the system (D-52).

Refused by form: `may_see` or `may_do` written as a list; an entry that closes; `reader`, or a list of readers; `subject` or `subject_key` outside what a workflow may see; `direct` or `beyond_subject` written as `false`, or `proposal` written out; a limit of a kind not on the list, or written as a value; a window not on the list; a limit of value with no `value_of`, or `value_of` with no limit of value; `value_of` or `only_for` for a kind not in `may_do`; a workflow that may change its own setting; `used_by_people` written as `false`; a brief written as one text; steps.

#### The example of a workflow: agent

An example of the kind `agent` — decided as "starting facts, a workflow, a task with its subject, then an attempt to read or an action → direct, becomes a proposal, refused by a limit, or refused as outside the fence" (D-83).

| Part | Content |
|---|---|
| `facts` | The starting facts, as in every example |
| `tasks` | By name: `workflow`, `started`; `subject`, a list of entities, and `key` where they were gathered; `on_behalf_of`, the person, in a chat |
| `attempts` | In order. Each names its `task`, and is **a question** — `read_at` and a `question` as in [an example of the kind `sees`](#the-example-of-a-read-rule-sees) — or **a call** — a `call` as in [an example of the kind `call`](#the-example-of-a-kind-of-action-a-call), and `propose` where the agent proposes it |
| `result` of a call | `{"direct": true}`, `{"proposal": true}`, or `{"refused": [ … ]}` with every reason, **compared without their order** (D-137), from a closed list: outside the fence — `not_in_may_do`, `proposal_only`, `own_setting`, `setting_not_named`, **`outside_subject`**, **`not_there`**; a limit — `task_life`, `actions_per_task`, `actions_per_period`, `only_for`, `value_per_action`, `total_per_task` — *D-226:* codes of [the system's catalogue](../../4-cross-cutting.md#the-catalogue-of-codes) |

**An example has state.** A call recorded directly is there for the attempts after it — it can be read, and it counts; a proposal counts, and records nothing else. Other than [an example of a reaction](#the-example-of-a-reaction), which records nothing by itself.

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

**Its conformance suite:** the documents of [`module-text/workflows/`](../../conformance/module-text/workflows/demo.purchasing@v1.json) (D-135); what they still lack: [known debt](../../conformance/README.md#known-debt).

### The hold for a duty of law

*(D-231)* The written form of the hold decided by D-228 ([§4](../../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about), point 2). **A form of its own**, as a constraint is — not a mark on a property card, since a property card is not tied to one concept, and the date needs an entity.

```json
{"form": "hold",
 "concept": "Customer",
 "properties": ["name", "tax_number"],
 "until": "<a formula over the entity giving a date: the date of its last invoice + 10 years>",
 "reason": {"id": "UU Perpajakan: faktur disimpan 10 tahun",
            "en": "Tax law: invoices kept 10 years"}}
```

| Part | Meaning |
|---|---|
| `concept` | The concept whose entities the hold reads |
| `properties` | The properties held — **each marked personal**, since a redaction reaches only those (FACT-23) |
| `until` | A formula over the entity, giving a date; **while the date has not come, the write gate refuses a redaction** of those values (`held_by_law`) |
| `reason` | Why, by language — shown on the confirmation page of an erasure |

**Checks at freezing** (compiling): the concept exists; every property named applies to it and is marked personal; the formula gives a date. **When the formula is not computable, the values are held**, its reason shown on the page: holding can be undone later, erasing cannot. **A hold may name another owner's property**: a duty of law is the organisation's. Several holds on one value: the latest date holds.

### The forms of presentation

*(D-287)* The forms decided in [C13](../c13-presentation/README.md) — **`view`, `view_extension`, `clause`**, the mark **`formatted`**, the pointer **`clauses`**, and the example's **`shows`** and **`cites`** — written here as the system's other forms are. **Version 1 of each; its exact writing may still change at implementation, before any version of it is frozen** ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)). Their reasons are in C13; this section only writes them. *D-375:* **`view` and `view_extension` live only in a view module**, which holds no card of logic; an application holds neither (`module.7`, checked at freezing).

#### The view

*(D-249, D-253 – D-257; C13 [B](../c13-presentation/02-form-of-a-view.md))* One card, one page.

| Part | Content |
|---|---|
| `label`, `help` | By language |
| `pattern` | One of the closed list: `list`, `detail`, `form`, `board`, `calendar`, `timeline`, `composed`, `flow`, `document` |
| `subject` | What the page is about, by its pattern: `{"reading": …, "with": {…}}` or `{"concept": …}` for a list, a board, a calendar, a timeline; `{"concept": …}` for a detail, a flow, a document — the entity then `{"op": "this"}`; `{"action": …, "on": …}` for a form; none, a concept, or parameters for a composed page or a document |
| `parameters` | The page's parameters, each with its value type |
| `first` | For a form: first values by part, from the closed list of sources — a proposal |
| `by`, `date`, `range`, `lane` | For a board: its choice property; a calendar: its date or range; a timeline: its range, and perhaps its lane |
| `regions` | The regions of its pattern ([C13 B2](../c13-presentation/02-form-of-a-view.md#page-patterns-and-their-regions)): `columns`, `row_actions`, `many_actions` (list); `head`, `sections`, `related`, `actions` (detail); `groups`, `side` (form); `card`, `move_action` (board); `event`, `move_action`, `slot_action` (calendar); `bar` (timeline); `grid` (composed); `steps` (flow); `sections` (document) |

**An item** — a pointer, never a formula:

| Item | Written |
|---|---|
| A property | `{"property": …}`, or `{"path": [ … ]}` — references with one value |
| A column of a reading | `{"column": …}` |
| A computed value | `{"computed": …, "args": {…}}` |
| A reading, a work list | `{"reading": …, "with": {…}}` |
| A kind of action | `{"action": …, "on": …, "first": {…}}` — first values from the closed list of sources |
| A link | `{"link": <view>, "with": {…}}` |
| Fixed text | `{"text": {<language>: <formatted text>}}` |
| A group, a tab | `{"group": …, "items": [ … ]}`, `{"tab": …, "items": [ … ]}` |
| A published section of another view | `{"section": <address>}` |
| A citation (*D-262*) | `{"cite": <computed>, "args": {…}}` |
| A field of prose (*D-272*) | `{"prose": <name>}` — in a document, filled at issue |
| A chart (*D-282*) | `{"chart": "bars" \| "stacked_bars" \| "lines" \| "number", "reading": …, "category": …, "value": …, "series": …}` |

Every item and part may carry **`name`** (its address in the view, never used again for another meaning), **`label`** (for its context), **`when`** (the condition for showing — a formula giving yes or no), **`help`**, and on a section or container **`published`** (written only as `true`). **Sources of values** are nodes of the formula family: `this`, `row`, `parameter`, `reader`, `relative_time`, or a fixed value. *D-291:* **the names of `relative_time`** — `today` and `yesterday`; `start_of_week`, `end_of_week`, and the same for `month`, `quarter`, and `year`, each also with `previous_` before it (`previous_end_of_month`). A week starts on Monday (ISO 8601); a start is the first instant of its period, an end its last, in the organisation's time zone.

**One example per page pattern** (D-257):

*List* — the claims I must approve:

```json
"claims_to_approve": {"form": "view", "pattern": "list",
 "label": {"en": "Claims to approve", "id": "Klaim untuk disetujui"},
 "subject": {"reading": "claims/waiting_for_approval",
             "with": {"approver": {"op": "reader"}}},
 "regions": {"columns": [{"column": "number"}, {"column": "amount"},
                         {"name": "holder", "path": ["policy", "holder", "name"]}],
             "row_actions": [{"action": "claims/approve", "on": {"op": "row"}}]}}
```

*Detail* — a patient, with a published section:

```json
"patient": {"form": "view", "pattern": "detail", "subject": {"concept": "clinic/Patient"},
 "regions": {"head": [{"property": "name"}, {"property": "status"}],
             "sections": [{"name": "card", "published": true,
                           "items": [{"property": "date_of_birth"}, {"property": "blood_type"}]}],
             "related": [{"reading": "clinic/visits_of", "with": {"patient": {"op": "this"}}}],
             "actions": [{"action": "clinic/book_visit", "on": {"op": "this"}}]}}
```

*Form* — registering a patient, its first value today:

```json
"register_patient": {"form": "view", "pattern": "form",
 "subject": {"action": "clinic/register_patient"},
 "regions": {"groups": [{"group": "who", "items": [{"property": "name"}, {"property": "date_of_birth"}]},
                        {"group": "visit", "items": [{"property": "first_visit"}]}],
             "side": [{"reading": "clinic/appointments_today"}]},
 "first": {"first_visit": {"op": "relative_time", "name": "today"}}}
```

*Board* — claims by status, moved by a kind of action:

```json
"claims_board": {"form": "view", "pattern": "board",
 "subject": {"concept": "claims/Claim"}, "by": "status",
 "regions": {"card": [{"property": "number"}, {"property": "amount"}],
             "move_action": {"action": "claims/change_status", "on": {"op": "row"}}}}
```

*Calendar* — appointments, an empty slot booking one:

```json
"appointments": {"form": "view", "pattern": "calendar",
 "subject": {"concept": "clinic/Appointment"}, "date": "starts",
 "regions": {"event": [{"path": ["patient", "name"]}],
             "slot_action": {"action": "clinic/book_visit", "first": {"starts": {"op": "parameter", "name": "slot"}}}}}
```

*Timeline* — rentals per item, read only:

```json
"rentals_timeline": {"form": "view", "pattern": "timeline",
 "subject": {"concept": "rental/Rental"}, "range": "period", "lane": "item",
 "regions": {"bar": [{"path": ["customer", "name"]}]}}
```

*Composed page* — a home for a sales manager:

```json
"sales_home": {"form": "view", "pattern": "composed",
 "parameters": {"period": {"type": "range"}},
 "regions": {"grid": [
   {"name": "total", "size": "small", "chart": "number", "reading": "sales/total", "value": "amount"},
   {"name": "by_month", "size": "wide", "chart": "bars", "reading": "sales/by_month",
    "category": "month", "value": "amount"},
   {"name": "to_do", "size": "medium", "reading": "sales/my_follow_ups", "with": {"owner": {"op": "reader"}}}]}}
```

*Flow of steps* — onboarding a member of staff:

```json
"onboarding": {"form": "view", "pattern": "flow", "subject": {"concept": "hr/Hire"},
 "regions": {"steps": [
   {"name": "contract", "title": {"en": "Contract"}, "done_when": "hr/contract_signed",
    "items": [{"action": "hr/sign_contract", "on": {"op": "this"}}]},
   {"name": "identity", "title": {"en": "Sign in"}, "done_when": "hr/has_login",
    "items": [{"link": "identity/invite"}]}]}}
```

*Document* — a letter refusing a claim, citing its clause:

```json
"claim_refused_letter": {"form": "view", "pattern": "document",
 "subject": {"concept": "claims/Claim"},
 "regions": {"sections": [
   {"name": "opening", "items": [{"text": {"en": [{"p": ["Dear ",
      {"slot": {"path": ["policy", "holder", "name"]}}, ","]}]}}]},
   {"name": "decision", "items": [{"computed": "claims/payable", "args": {}},
                                  {"cite": "claims/payable", "args": {}}]},
   {"name": "personal_note", "items": [{"prose": "note"}]}]}}
```

#### The view extension

*(D-256)* `extends` — the view's address; `operations` — a list, each one of the closed five: `{"op": "add", "into": …, "before" | "after": …, "item": {…}}`; `{"op": "hide", "part": …}`; `{"op": "move", "part": …, "into": …, "before" | "after": …}`; `{"op": "relabel", "part": …, "label": {…}}`; `{"op": "condition", "part": …, "when": …}` — joined by "and".

#### The example of a view: shows

*(D-257)* The kind `shows`: `facts`, `reader`, `read_at`, `view`, its parameters `with`, and **`expect`** — `rows`; `parts`, each `shown`, `not_shown`, `shown_for` (rows), `closed` (with its reason), or `not_computable`; `first` — the first values of a form. **Never a computed value.**

```json
"hana_sees_two_claims": {"form": "example", "kind": "shows",
 "facts": {"recorded": "2026-12-01", "rows": [ … ]}, "reader": "hana", "read_at": "2026-12-07",
 "view": "claims_to_approve",
 "expect": {"rows": ["c1", "c2"], "parts": {"amount": {"closed": "no_opening"}}}}
```

#### Formatted text

*(D-259)* **In the graph — a view's fixed text, a clause — a tree:** a list of blocks — `{"p": [ … ]}`, `{"h1": [ … ]}`, `{"h2": [ … ]}`, `{"h3": [ … ]}` — no JSON number ([principle 2](#principles)), `{"ul": [[ … ], …]}`, `{"ol": [[ … ], …]}`, lists nested —; inside a block, inline parts — a text, `{"em": [ … ]}`, `{"strong": [ … ]}`, `{"br": true}`, `{"slot": <an item>}` (in a view only), `{"ref": <a clause>}` (in a clause only, D-261). **In the kernel**, a property marked **`formatted`** (written only as `true`, on a text only) holds the standard's text, written in the strict part of CommonMark of D-259; its exact grammar at implementation.

#### The clause

*(D-260 – D-265; C13 [C](../c13-presentation/03-text.md))*

```json
"benefits_4_2": {"form": "clause", "parent": "benefits", "number": "4.2",
 "title": {"id": "Pengecualian", "en": "Exclusions"},
 "text": {"id": [ {"p": [ … ]} ], "en": [ {"p": [ … ]} ]}},
"policy_wording": {"form": "clause", "number": "", "holds_in": "id",
 "title": {"id": "Isi Polis"}, "order": ["general", "benefits", "claims"]}
```

| Part | Content |
|---|---|
| `parent` | Its parent clause; none for a whole text |
| `order` | On a parent: its children, in order |
| `number` | Written by its author, a label |
| `title`, `text` | By language; `text` formatted text |
| `holds_in` | On a whole text: the language that holds (D-261) |
| `guidance_only` | Written only as `true` |
| `copy_of` | On a whole text copied from outside (D-263): `issuer`, `number`, `date`, `fingerprint` of the original file |

**The pointer** (*D-262*): every card of a rule — `computed`, `helper`, `constraint`, `contribution`, `read_rule`, `reaction`, `action_kind`, `agent_workflow`, `hold` — may carry **`clauses`**, a list of clause addresses. **An example `compute`** may state, on a question, **`cites`** — the clauses expected on the path of its trace (D-264).

### The navigation

*(D-372)* **The navigation per role** ([C13 E](../c13-presentation/05-composition-and-life-cycle.md#composition-and-life-cycle), point 1) — **the form `navigation`, version 1: a card of the application.** It changes no computed result, so the application holds it (D-87; [the application](11-base-modules.md#base-modules-the-application-and-the-birth-package)). *D-375:* **only in an application, at most one — checked at freezing** (`navigation.1`), so that no other module is frozen with it.

```json
"navigation": {"form": "navigation",
 "roles": [
   {"name": "claims_handlers",
    "condition": {"op": "get", "name": "handles_claims", "from": {"op": "reader"}},
    "entries": [{"view": "claims_to_approve"}, {"model": "Claim"}]},
   {"name": "everyone",
    "condition": {"op": "value", "value": {"yes_no": true}},
    "entries": [{"model": "Customer"}]}]}
```

| Part | Content |
|---|---|
| `roles` | A list, in order. Each role has a `name`, a `condition`, and its `entries` |
| `condition` | A formula that gives yes or no — **a condition over the reader, as in a read rule**: `{"op": "reader"}` is the entity that reads ([the read rule](#the-read-rule)) |
| `entries` | A list, in order. Each is `{"view": …}` — a view of a view module in the set — or `{"model": …}` — a part of the generated base by its model address: the list of a concept, the form of a kind of action, the list of a named reading ([C13 D](../c13-presentation/04-generated-base.md#the-generated-base), D-267). Named as every name is, by the standard's rules of address |

**What the card means.**

| # | Rule |
|---|---|
| 1 | **A role fits a reader** when its condition gives yes at the time of reading. It is judged through the read gate as a free question, as a view's condition for showing ([C13 B3](../c13-presentation/02-form-of-a-view.md#pointing-and-conditions)). A condition that cannot tell does not fit, as an opening does not open (read rule, rule 6) |
| 2 | **A reader's entries:** those of every role that fits, in the order of the roles; an entry already given is not given again. *D-375:* **the first entry is the page opened first** — the reader's home ([C13 B2](../c13-presentation/02-form-of-a-view.md#page-patterns-and-their-regions)) |
| 3 | **No role fits, or no card `navigation`:** the navigation by default ([C13 D](../c13-presentation/04-generated-base.md#the-generated-base), point 6) — *D-378:* the generated base, then the views of the view modules installed, grouped by module. A role that fits replaces it for that reader |
| 4 | **Checked for the set at installing:** every entry exists in the set; **a view not installed is refused**, naming the role and the entry. *D-375:* where the card may be, and that there is one at most, is checked at freezing (`navigation.1`) |

Refused by form: a condition written as text; a role with no entry; a role's name written twice; an entry written twice in one role.

#### The example of a navigation: navigates

**The kind `navigates`** — "reader *X* sees these entries":

| Part | Content |
|---|---|
| `facts` | The starting facts, as in every example |
| `reader` | The entity that reads |
| `read_at` | The time of reading |
| `expect` | `entries` — the reader's entries, in order, written as on the card; or `by_default`, written only as `true` — no role fits the reader |

```json
"hana_sees_the_claims_entries": {"form": "example", "kind": "navigates",
 "facts": {"recorded": "2026-12-01", "rows": [ … ]}, "reader": "hana", "read_at": "2026-12-07",
 "expect": {"entries": [{"view": "claims_to_approve"}, {"model": "Claim"}, {"model": "Customer"}]}}
```

**Compared exactly, the order included.** An example of the kind `navigates` holds only these parts — never a value. It is an example of the application, run as an acceptance test before installing (D-77), by the module lifecycle's runner of examples ([C10](../c10-module-lifecycle.md#its-doors), door 4), through presentation's door 5 ([C13](../c13-presentation/01-concept.md#its-doors)).

**Its conformance suite:** no samples yet ([known debt](../../conformance/README.md#known-debt)).

### The sources of the form versions

*(D-236)* For every version of every form: where it comes from, and the first release of the system that reads it (D-233, D-235). A form taken into the standard is added here as the next version of its name. *D-245:* **every freeze record names the first release that reads every form version it uses**, from this table, so an older release reads it from the package ([§4](../../4-cross-cutting.md#closing-of-the-cross-cutting-section)).

| Form | Version | Source | First release |
|---|---|---|---|
| `module`, `concept`, `property`, `choice_list`, `choice`, `applies_to`, `computed`, `helper`, `constraint`, `contribution`, `example`, `formula` | 1 | The standard, v0.1 | 1.0.0 |
| `setting`, `action_kind`, `reaction`, `outgoing_mapping`, `incoming_mapping`, `read_rule`, `agent_workflow`, `reading`, `hold` | 1 | The system | 1.0.0 |
| `iterate`, `text_operations`, `functions`, `order_and_filter`, `action_parts`, `ordered_choices` | 1 | The system | 1.0.0 |
| `view`, `view_extension`, `clause`, `formatted`, `clauses` — *D-287* | 1 | The system | 1.0.0 |
| `title` — *D-289* | 1 | The system | 1.0.0 |
| `navigation` — *D-372* | 1 | The system | 1.0.0 |

### The checks of the format

*(D-236)* **Every check of the format the system adds, named by form and number** (D-233): never reused, never renumbered; a check removed keeps its number, marked retired. A finding at freezing names one of these, **or the standard's rule ID** where the standard states the check — those are not numbered here (CONCEPT-1 – CONCEPT-22, VALUE-12 – VALUE-19, CALC-4, CALC-17, NOTATION-15, NOTATION-16, ADDRESS-2, ADDRESS-3, RELATION-8, PROOF-9, CHANGE-4, CHANGE-11, among them) —, or the address of a mandatory quality rule, or a check of the lifecycle's own (D-226). Studio warnings and behaviour-change reports are not checks: they refuse nothing. A check that holds for a whole set is named "per set".

| Number | Check | Where stated |
|---|---|---|
| `module.1` | Keys are plain ASCII, text is in NFC; a key written twice is refused | [Principles](#principles), 8 |
| `module.2` | No JSON number and no `null`, anywhere | [Principles](#principles), 2 |
| `module.3` | `forms` is present, and every form the document uses is stated in it | [The document](#the-document) |
| `module.4` | A form, or a version of a form, the reader does not know is refused, never guessed | [The document](#the-document) |
| `module.5` | A mark that is "no", or a usual case, is not written — `false` written for a mark of principle 9 is refused — *D-370:* `published` and `guidance_only` among them | [Principles](#principles), 9 |
| `module.6` | The module's own chain of dependencies holds no two versions of one module — *D-268:* a view module's `uses` excepted | [Module header](05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| `module.7` | *D-375:* A module holding a card `view` or `view_extension` holds no card of logic — `concept`, `property`, `choice_list`, `choice`, `computed`, `helper`, `constraint`, `contribution`, `action_kind`, `reaction`, `incoming_mapping`, `outgoing_mapping`, `read_rule`, `reading`, `agent_workflow`, `hold`, `clause`; an application holds no `view` and no `view_extension` | [The forms of presentation](#the-forms-of-presentation); [§2 Presentation](../../2-architecture.md#presentation) |
| `module.8` | *D-395:* **The shape of a document:** every part is one its form's table gives, of the kind it gives, written the one way it gives — an unknown part, a part of the wrong kind (an object, a list, a text, yes or no), a required part missing, a value with not exactly one kind, and a number, a date, an instant, an offset, a power, or a label written otherwise are refused | [Principles](#principles), 2, 4, and 8; [the document](#the-document); [values](#values); [examples](#examples) |
| `formula.1` | A name in a formula, after a dot, of a record part, and in "applies to" is written as the notation writes a name; a local name in small letters, digits, and underscores; neither a word of the notation nor the name of an operation | [Formulas](#formulas); appendix A §2.5, §2.7 |
| `formula.2` | The parts of a record have different names | [Formulas](#formulas); CF-40 |
| `formula.3` | A unit has a code above the line | [Formulas](#formulas); appendix A §2.4 |
| `formula.4` | A number written in a formula is never negative: a negative is `negate` | [Formulas](#formulas) |
| `formula.5` | `reader` and `question_time` only in the condition of a read rule, and in what a workflow may see — *D-257:* `reader` also in a named reading's parameters and in a view; `subject` and `subject_key` only in what a workflow may see; *D-372:* `reader` also in a role's condition of the navigation | [Formulas](#formulas); [the read rule](#the-read-rule), rule 11 |
| `formula.6` | An argument is a node, a binding, or a unit; a named argument is one of the list | [Formulas](#formulas) |
| `property.1` | `searchable` only on a property of type text | [Cards](#cards) (D-198) |
| `computed.1` | A computed property that passes a personal value on unchanged is not marked "not personal" | [Cards](#cards) (D-160) |
| `computed.2` | A computed property that passes on unchanged a value opened only when named carries `named_only` | [The read rule](#the-read-rule) (D-186) |
| `setting.1` | The default fits its property — value type, unit and quantity, choice list, direction | [The mark for settings](#the-mark-for-settings); [settings](06-settings.md) |
| `setting.2` | A computed property is no setting | [The mark for settings](#the-mark-for-settings) |
| `example.1` | A label is written twice in no example, nor along a chain of `as_in`, across modules | [Examples](#examples) (D-160) |
| `example.2` | An example holds only the parts of its kind — `sees` no action, call, steps, message, or send; `react` no action, call, or questions; `message_in`, `message_out`, and `answer` no action, call, steps, or questions; *D-257:* `shows` only its parts; *D-372:* `navigates` only its parts | [Examples](#examples) and the examples of each form |
| `action_kind.1` | Its concepts and properties exist in the module set and apply | [Kinds of action](04-vocabulary.md#kinds-of-action) |
| `action_kind.2` | Its fixed facts fit their properties | [Kinds of action](04-vocabulary.md#kinds-of-action) |
| `action_kind.3` | The parts the caller gives are properties that apply | [Kinds of action](04-vocabulary.md#kinds-of-action) |
| `action_kind.4` | `which_concept` and `which_property` — a generic kind — only in the configuration layer | [The kind of action](#the-kind-of-action) (D-85) |
| `action_kind.5` | `as_written` only in the configuration layer, and with no `entities`, `given`, or `fixed` | [A kind whose facts are given as written](#a-kind-whose-facts-are-given-as-written) |
| `action_kind.6` | `add` only on a property with many values; `correct` only on one with one value; set on many values only with `many` | [From a call to facts](#from-a-call-to-facts) |
| `iterate.1` | `limit` is a whole number above zero, written as a fixed value | [Repeat until](#repeat-until) |
| `functions.1` | The precision `to` is a number above zero, written as a fixed value | [Functions with a written precision](#functions-with-a-written-precision) |
| `action_parts.1` | A kind named in `this_action.kind` can be told apart among the modules used | [Reading the action](#reading-the-action) (D-160) |
| `ordered_choices.1` | `ordered` only on a closed list | [Ordered choices](#ordered-choices) |
| `extension.1` | An operation of an extension is used only where its form is stated | [The extensions of the rule language](#the-extensions-of-the-rule-language) |
| `read_rule.1` | `applies_to` names a concept, never one text with a dot; a list of properties has members, none twice | [The read rule](#the-read-rule) |
| `read_rule.2` | The condition is a formula, never a text, and gives yes or no | [The read rule](#the-read-rule); [read rules](09-read-rules.md) |
| `read_rule.3` | No list of readers on the card | [The read rule](#the-read-rule) |
| `read_rule.4` | What the rule names exists | [Read rules](09-read-rules.md) |
| `read_rule.5` | A closing only in the organisation's own modules — checked for the set at installing | [The read rule](#the-read-rule), rule 12 |
| `reaction.1` | The condition gives yes or no | [Reactions](07-reactions.md) |
| `reaction.2` | The consequence names exactly one of a kind of action, a mapping, or a workflow; it exists in the set, and its parts fit | [The reaction](#the-reaction); [reactions](07-reactions.md) |
| `reaction.3` | An amount of time is a fixed value above zero with its unit | [The reaction](#the-reaction), rule 2 |
| `reaction.4` | `once_per` with a key has a period | [The reaction](#the-reaction), rule 3 (D-189) |
| `reaction.5` | Only a reaction that wakes a workflow gathers | [The reaction](#the-reaction), rule 4 (D-191) |
| `reaction.6` | `late` and `at_install` are of their fixed options | [The reaction](#the-reaction) |
| `reaction.7` | Its kind of action gives each entity once: no entity that repeats | [The reaction](#the-reaction), rule 6 |
| `reaction.8` | The firing's three values only in the formulas of the consequence | [The reaction](#the-reaction) |
| `reaction.9` | Examples of the kind `react` exist | [Reactions](07-reactions.md) |
| `reaction.10` | Per set: reactions that record automatically do not set each other off without end, unless a person is in the loop or a limit per period is stated | [Reactions](07-reactions.md) (CF-04) |
| `incoming_mapping.1` | Two mappings of one sender that can fit one message are refused | [The incoming mapping](#the-incoming-mapping), rule 1 |
| `incoming_mapping.2` | The kind of action exists, and every required part is filled, by the mapping or by the kind's fixed facts | [Mappings](08-mappings.md) |
| `incoming_mapping.3` | Every change fits: the choices of a code table in the effective list; a scale giving a fitting unit; the property to find by exists | [Mappings](08-mappings.md) |
| `incoming_mapping.4` | At most one change for a part | [The incoming mapping](#the-incoming-mapping) |
| `incoming_mapping.5` | `find_or_create` only for an entity the kind declares `existing_or_new` | [The incoming mapping](#the-incoming-mapping) |
| `incoming_mapping.6` | `{"about": true}` only in a mapping that reads an answer | [The incoming mapping](#the-incoming-mapping) |
| `incoming_mapping.7` | No fact the kind of action does not declare | [The incoming mapping](#the-incoming-mapping), rule 6 |
| `incoming_mapping.8` | A setting it names carries the mark for settings | [Mappings](08-mappings.md) |
| `outgoing_mapping.1` | One property for each field; a property of another concept is refused | [The outgoing mapping](#the-outgoing-mapping), rule 1 |
| `outgoing_mapping.2` | A field takes a text, a number without a unit, yes or no, a date, or an instant — no choice, no entity | [The outgoing mapping](#the-outgoing-mapping), rule 2 |
| `outgoing_mapping.3` | The channel is `http` or `email`; `http` required for a call, not written for an e-mail | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.4` | An e-mail has exactly the fields `subject` and `text` | [The outgoing mapping](#the-outgoing-mapping), rule 5 |
| `outgoing_mapping.5` | `body` not written for `GET`, required otherwise | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.6` | `proof` only for a call, its way from the closed list; `header` only with `header_key` | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.7` | A mapping that wakes an agent holds only the identity of the task, its token, and fixed values or settings | [The outgoing mapping](#the-outgoing-mapping), rule 6 |
| `outgoing_mapping.8` | `task_token` only in a mapping about tasks | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.9` | A path written as a list holds at least one property | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.10` | `ceiling` is a whole number above zero | [The outgoing mapping](#the-outgoing-mapping) |
| `outgoing_mapping.11` | `answer` names an incoming mapping | [The outgoing mapping](#the-outgoing-mapping) |
| `agent_workflow.1` | `may_see` and `may_do` are written by name, not as lists | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.2` | An entry of `may_see` never closes, and is a valid condition | [The agent workflow](#the-agent-workflow); [agent workflows](10-agent-workflows.md) |
| `agent_workflow.3` | The kinds of action named exist | [Agent workflows](10-agent-workflows.md) |
| `agent_workflow.4` | `proposal` is never written out | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.5` | A limit is of a kind on the fixed list, and names a setting that carries the mark and a default — never a value | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.6` | A window is `day`, `week`, or `month` | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.7` | A limit of value has `value_of`, and `value_of` has a limit of value | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.8` | `value_of` and `only_for` only for a kind in `may_do` | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.9` | No setting of its own may be changed — those its limits point to, and its responsible —, and no kind that freezes or installs modules | [The agent workflow](#the-agent-workflow), rule 6 |
| `agent_workflow.10` | Draft operations are names from the module lifecycle's closed list | [The agent workflow](#the-agent-workflow) |
| `agent_workflow.11` | The brief is written by language, never as one text; no steps | [The agent workflow](#the-agent-workflow) |
| `hold.1` | The concept exists | [The hold for a duty of law](#the-hold-for-a-duty-of-law) |
| `hold.2` | Every property named applies to the concept and is marked personal | [The hold for a duty of law](#the-hold-for-a-duty-of-law) |
| `hold.3` | `until` gives a date | [The hold for a duty of law](#the-hold-for-a-duty-of-law) |
| `view.1` | The pattern is from the closed list; the regions are its pattern's | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.2` | The subject fits the pattern — a board has a choice property, a calendar a date | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.3` | Everything pointed to exists in the set and applies — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.4` | A path follows only references with one value — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.5` | Sources of values from the closed list; a relative time from its list | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.6` | A condition for showing gives yes or no | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.7` | A form adds no field; its first values fit their parts — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.8` | A card moved names a kind of action whose part takes the new value — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.9` | The names of parts are unique in a view; a name frozen is not used again for another meaning — against earlier versions | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.10` | Only published sections are used again; no loop — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.11` | "Done when" points to a computed property that gives yes or no — checked for the set at installing | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.12` | Text is written by language, never as one text | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view.13` | A view with a condition for showing has at least one example `shows` | [The view](#the-view); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view_extension.1` | Its operations are from the closed list; their targets exist — checked for the set at installing | [The view extension](#the-view-extension); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view_extension.2` | No required field with no first value hidden; no step of a flow hidden — checked for the set at installing | [The view extension](#the-view-extension); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `view_extension.3` | Two relabellings or two moves of one part in one layer conflict — checked for the set at installing | [The view extension](#the-view-extension); [C13 B5](../c13-presentation/02-form-of-a-view.md#the-written-form-and-its-proof) |
| `clause.1` | Its parent is a clause of the same module; no loop | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.2` | The order on a parent names exactly its children, each once | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.3` | A whole text names its language that holds; every clause has text in that language | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.4` | Two clauses under one parent never share a number | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.5` | Its text is formatted text of the closed model (D-259); **no slot**; a reference points only to a clause | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.6` | A clause referred to exists — in the module, or in a module used | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.7` | The mark "copy of text from outside" only on a whole text, with issuer, number, date, and the fingerprint of the original file | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause.8` | A name frozen is not used again for another clause — against earlier versions | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clauses.1` | Every address in a rule's `clauses` is a clause — in the module, or in a module used | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `clause_review.1` | Every rule pointing to a clause whose text that holds, or place, changed is changed in the draft or confirmed by a person (D-263) — a stage of the freeze gate | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `formatted.1` | Text marked formatted in a module — a view's fixed text, a clause — is a tree of the closed model | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `view.14` | A citation points to a computed value — checked for the set at installing | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `example.3` | `cites` only in an example `compute`, and only clauses | [The clause](#the-clause); [C13 C5](../c13-presentation/03-text.md#import-and-proof) |
| `title.1` | `title` names a property the same module applies to the concept, with one value, of the type text, number, date, or instant | [Cards](#cards); [C13](../c13-presentation/04-generated-base.md#the-generated-base) (D-289) |
| `navigation.1` | Only in an application, at most one card `navigation` — *D-375:* checked at freezing, stage 1 | [The navigation](#the-navigation) (D-372, D-375) |
| `navigation.2` | Every role has a name, written once in the card, a condition, and at least one entry; no entry twice in one role | [The navigation](#the-navigation) (D-372) |
| `navigation.3` | A role's condition is a formula, never a text, and gives yes or no | [The navigation](#the-navigation) (D-372) |
| `navigation.4` | Every entry is a view or a model address of the generated base, and exists in the set; a view not installed is refused — checked for the set at installing | [The navigation](#the-navigation), rule 4 (D-372) |

### One writing, and the fingerprint

- **The canonical form** follows RFC 8785 (JSON Canonicalization Scheme; informational, June 2020; checked 14 Nov 2026 at [rfc-editor.org](https://www.rfc-editor.org/rfc/rfc8785)): no space between tokens, the keys of every object sorted, text as it is, UTF-8. Its two hard parts never arise here: the writing of numbers (principle 2) and the order of keys beyond ASCII (principle 8). RFC 8785 keeps text as it is and does not normalise it; the normal form NFC is this format's own rule.
- **The fingerprint** is SHA-256 over the canonical form. *An assumption:* no other hash has been chosen.
- **In a file** a document is kept sorted and indented, for people and for git. The fingerprint is always computed over the canonical form, never over the file.

### What the document does not keep

Only ways of writing, never meaning: comments; line breaks and spacing; the thousands comma; `Oct` or `October`; `day` or `days`; `WIB` or `UTC+7`; the order of cards; a rule written in the short form or in the full form with no parts; that a fact of an example was written without a label. One more comes from the reference calculator, not from this format: a quantity written `money/money` is read as a quantity with nothing left, so the document cannot tell it from `duration/duration` — nor can the calculator.
