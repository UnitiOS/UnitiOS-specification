# C2 — Model store (the graph)

*In short:* the graph is **the model of how an organisation works** — concepts, properties, relations, calculation rules, and constraints, as the standard defines them, and the system's own forms: kinds of action, settings, reactions, mappings, read rules, and agent workflows — written as versioned modules by many authors, readable by people and machines, proved by examples, holding no particular data and running no code. It has **four layers**: the module text, a JSON document; the module store, only ever added to — the Community OS store and each organisation's local store, truth, in its folder; the compiled model of one module set, derived and kept in memory; and read-only doors, every answer naming its module set. **C2 holds and serves the graph; the module lifecycle (C10) changes it**; one compiler serves drafts, freezing, examples, and the running system, never changes meaning silently, and never reads the kernel. Shipped with the system is **the birth package**: a configuration layer the mechanisms depend on, which only grows, and a capability layer useful from the first day. Its place: [§2 Components](../../2-architecture.md#components) (D-20); its relation to the kernel: [C1 Relation to the model](../c1-kernel/03-content.md#relation-to-the-model) (D-46).

## Contents

The specification of the component, one file per part, in reading order.

| File | Sections |
|---|---|
| [`01-concept.md`](01-concept.md) | [Definition and terms](01-concept.md#definition-and-terms); [The boundary with the kernel](01-concept.md#the-boundary-with-the-kernel); [Disciplines](01-concept.md#disciplines) |
| [`02-shape.md`](02-shape.md) | [Layers and boundaries](02-shape.md#layers-and-boundaries); [Module text](02-shape.md#module-text); [Module store](02-shape.md#module-store); [Compiled model](02-shape.md#compiled-model); [Compiler](02-shape.md#compiler) |
| [`03-doors.md`](03-doors.md) | [Doors](03-doors.md#doors) |
| [`04-vocabulary.md`](04-vocabulary.md) | [Inventory of the graph](04-vocabulary.md#inventory-of-the-graph); [Values](04-vocabulary.md#values); [Concepts and properties](04-vocabulary.md#concepts-and-properties); [Kinds of action](04-vocabulary.md#kinds-of-action); [Relations and bridges](04-vocabulary.md#relations-and-bridges) |
| [`05-rules-and-examples.md`](05-rules-and-examples.md) | [Calculation rules and constraints](05-rules-and-examples.md#calculation-rules-and-constraints); [The module as a whole, and its examples](05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| [`06-settings.md`](06-settings.md) | [The marker for settings](06-settings.md#the-marker-for-settings) |
| [`07-reactions.md`](07-reactions.md) | [Reactions](07-reactions.md#reactions) |
| [`08-mappings.md`](08-mappings.md) | [Mappings](08-mappings.md#mappings) |
| [`09-read-rules.md`](09-read-rules.md) | [Read rules](09-read-rules.md#read-rules) |
| [`10-agent-workflows.md`](10-agent-workflows.md) | [Agent workflows](10-agent-workflows.md#agent-workflows) |
| [`11-base-modules.md`](11-base-modules.md) | [Base modules, the application, and the birth package](11-base-modules.md#base-modules-the-application-and-the-birth-package) |
| [`12-module-text-format.md`](12-module-text-format.md) | [The format of the module text](12-module-text-format.md#specification), the base: principles, the document, values, cards, formulas, examples, one writing and the fingerprint *(D-152)* |
| [`13-closing.md`](13-closing.md) | [Closing](13-closing.md#closing); [Load map](13-closing.md#load-map) *(D-171)*; [Build sheet](13-closing.md#build-sheet) |

## Open

No open question.

## Notes

### From the architecture discussion

- **What the standard improves over the PoC graph:** addresses that carry their owner, so many authors do not collide (`form/02`); concept cards with a definition, includes, and excludes (CONCEPT-1); bridges `same_as` / `broader` / `narrower` / `similar` between modules (RELATION-8..12); open computed properties and contributions, so a number can receive parts from many modules (`form/06` §2.11); a closed set of core operations plus a calculation library (`form/06` §2.5); versions that never change (CHANGE-1) and examples as proof (`form/08`).
- **For machines and AI:** content must be readable and checkable by humans and machines, including AI (`00-principles.md` P10).
- **Limits of v0.1:** the standard does not govern software, storage, display, security, or access rights (`00-principles.md` §2).
- **Model graph vs. fact data:**

| | Model graph (concepts, properties, relations, rules) | Fact data (what happened) |
|---|---|---|
| Size | hundreds to thousands of nodes | millions of rows, always growing |
| What agents do | read and navigate it to understand | ask through rules, never read it raw |
| Challenge | choosing the relevant slice compactly | answer speed at (*T*, *R*) — C1, C3 |

  Agents reason on the model graph, then ask the system to compute an answer from the facts, with its trace (CALC-44).
- Standard: `form/02`, `form/04`, `form/05`, `form/07`, `appendix/A-notation.md`.
