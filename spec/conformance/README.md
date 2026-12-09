# The system's own conformance suites

*In short:* this folder holds the example documents of the system's own forms, in the module text. They are the conformance suite of those forms (D-132, D-135). They are part of the specification: an implementation of a form passes its suite, and CI runs it from the stage that builds the form ([§6, testing](../6-implementation.md#testing)). The standard's own conformance cases live in the standard, not here. *(D-351)*

## Specification

1. **What is here.** Each folder holds the whole documents of one kind of the system's forms, written in [the module text](../3-components/c2-model-store/12-module-text-format.md), each with its examples.

   | Folder | The form | Its section | First built in stage |
   |---|---|---|---|
   | [`module-text/`](module-text/paper.s1@v1.json) | One module as kept in a file, and [the same module written back](module-text/paper.s1@v1.uniti) in the standard's notation | [The module text](../3-components/c2-model-store/12-module-text-format.md) | 1 |
   | [`module-text/system/`](module-text/system/demo.team@v1.json) | Kinds of action and settings: sales, a restaurant, shipments, payments, configuration, teams, a registry of parties and purchases | [The kind of action](../3-components/c2-model-store/12-module-text-format.md#the-kind-of-action) | 1 |
   | [`module-text/rules/`](module-text/rules/demo.loan@v1.json) | The extensions of the rule language, each document beside its view in the notation: a loan, document numbers, distances and plots, deposits, stock, growth | [The extensions of the rule language](../3-components/c2-model-store/12-module-text-format.md) | 2 |
   | [`module-text/read/`](module-text/read/demo.hr@v1.json) | Read rules, with examples of the kind `sees`, in four sets of modules: HR with payroll and the organisation's own module, a school, a clinic, prices | [The read rule](../3-components/c2-model-store/12-module-text-format.md#the-read-rule) | 1, in full by 2 |
   | [`module-text/workflows/`](module-text/workflows/demo.purchasing@v1.json) | Agent workflows, with examples of the kind `agent`: purchasing, dunning, a sales assistant in a chat, a stock tuner, the card of the Studio | [The agent workflow](../3-components/c2-model-store/12-module-text-format.md#the-agent-workflow) | 3 |
   | [`module-text/reactions/`](module-text/reactions/demo.dunning@v1.json) | Reactions, with examples of the kind `react`: reminders for invoices, reordering, prices, a clinic | [The reaction](../3-components/c2-model-store/12-module-text-format.md#the-reaction) | 4 |
   | [`module-text/mappings/`](module-text/mappings/demo.stripe@v1.json) | Incoming and outgoing mappings, with examples of messages: payments, a web shop, a reminder by e-mail, a courier, two organisations, waking an agent | [The incoming mapping](../3-components/c2-model-store/12-module-text-format.md#the-incoming-mapping); [the outgoing mapping](../3-components/c2-model-store/12-module-text-format.md#the-outgoing-mapping) | 4 |

2. **How a suite is run.** Each example runs in an example kernel, born bare with exactly its module's set (D-88), which the module lifecycle makes through its door "the birth of a kernel" ([C10](../3-components/c10-module-lifecycle.md#build-sheet)). *D-355:* compute, accept, and reject examples run through the evaluator's door 6 ([C3](../3-components/c3-evaluator.md#the-evaluators-doors)); `react` through C5's door 3 ([C5](../3-components/c5-reactions-and-clock.md#its-doors)); `sees` through the read gate's door 1 ([C12](../3-components/c12-read-gate.md#its-doors)); `shows` through presentation's door 5 ([C13](../3-components/c13-presentation/01-concept.md#its-doors)). Its result is compared by the standard's rules of equality. In stage 1 the harness of conformance drives this ([§6, what stage 1 takes from later stages](../6-implementation.md#what-stage-1-takes-from-later-stages), D-350, D-355).
3. **A sample is specification.** Changing a sample, or adding one, is a change to the specification, made through [change control](../6-implementation.md#change-control). A form that is widened brings its samples with it (D-135).
4. **The reference judge.** The samples were proved with tools in Python on the standard's reference calculator, with no difference. The tools are background, not product code, and implementers do not need them. They read this folder.

### Known debt

The samples below lag behind decisions taken after they were written. **The stage that first builds a form brings its samples in line before it is done**, as part of its work:

| Folder | What is behind | Brought in line by stage |
|---|---|---|
| `read/` | The closed answers of the examples are not yet given their reasons (`no_opening`, `closed_by`, `not_there`, `floor`) | 1 |
| `workflows/` | They know neither `beyond_subject`, `outside_subject`, nor `not_there` | 3 |
| `reactions/` | `once_per` is written as an amount of time, not as a period of the calendar; the variants "fires at installing with `fire_existing`" and "a firing on the list of corrections" have no example yet | 4 |
| `mappings/` | They still reject at the mapping with the draft's ten reasons, and know neither `received`, a sender of a concept, `reason`, nor `keep_raw`; sending, the key of the sending, giving up, the ceiling, a test kernel's list, and a field not computable are not yet run on a sample | 4 |

## Open

No open question.

## Notes

No notes.
