# C2 — Model store (the graph): Concept

*In short:* the graph is the model of how an organisation works — what things mean and the rules, never particular data — kept apart from the kernel, which holds what was stated to have happened, under five disciplines: no construct without its runner, one judge, no code, readable by people and machines, and a boundary both ways.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Definition and terms

*(D-50)*

- **The graph is the model of how an organisation works:** its understanding and its rules — concepts with their definitions, properties, relations, calculation rules, constraints, reactions, read rules, mappings, and agent workflows — written as versioned modules by many authors, readable by people and machines, and proved by examples. It is called a graph because everything in it points to something else: concepts to concepts, properties to concepts, rules to properties, modules to modules.
- **The graph is not the data.** Data in the kernel also points to other data (an order refers to a customer), but in these documents "graph" means the model only: **the graph is what things mean and the rules; the kernel is what was stated to have happened.**
- **The graph does not think.** It is the content that thinking uses; the evaluator computes and agents reason with it.
- **Terms to use:**

| Context | Term |
|---|---|
| Technical documents | **"Graph"**, as in all documents, the PoC, and the decisions |
| Explaining the graph's role | **"The model of how the organisation works"**: its understanding and its rules |
| Vision and market, for the whole system | **"A digital twin of the organisation"**: the graph (model) + the kernel (state and history) + the evaluator (computing any state) + scenario kernels (what if). Palantir uses the same term for its Ontology, a semantic and kinetic layer over an organisation's data; Uniti differs by its memory of testimony at two times, simulation built in, and a model that is open and assembled from community modules under an open standard |
| The brain as a metaphor, following the anatomy map ([§2](../../2-architecture.md#anatomy-map)) | Graph = **understanding and rules**; kernel = **memory**; evaluator = **thinking and computing**; agents = **language and nerves**; doors = **senses and hands** |

### The boundary with the kernel

*(D-51)*

| | **Graph** | **Kernel** |
|---|---|---|
| Speaks about | **Kinds** of things and **ways** of doing them — in general | **Particular** things, at particular times, stated by someone |
| Example | "Every order above the approval limit needs the credit manager" | "Nusantara's approval limit is 100 million from 1 November, set by Andi" |
| Changes by | A new version, proved by examples, frozen by a person | A new everyday action, with history and two times |

**The structure of a rule is in the graph; the organisation's own values are in the kernel.**

Three test questions, in order:

1. **General or particular?** About a kind of thing or a way of working → graph. About a particular thing → kernel.
2. **How should it change?** If a change **must be proved and frozen** (it changes how things work) → graph. If it is **everyday operation** by an authorised person, with history → kernel.
3. **Whose is it?** This only decides **which module**: a shared rule in a community module, a rule of one organisation in that organisation's own module — still the graph, because it is still a rule.

| Case (Nusantara) | Graph | Kernel |
|---|---|---|
| Approval limit for orders | The rule "above the limit, the credit manager" | The value 100 million, as a setting |
| Maju Jaya's credit limit | — | A fact about that customer |
| Warehouses | The concept Warehouse; the list of **kinds** of warehouse | Surabaya and Medan, as entities |
| Chart of accounts | Categories of accounts; rules of bookkeeping | The accounts "Cash" and "Bank BCA", as entities |
| Payment methods | The choice list | — |
| Selling price of soap | — | Facts, changing over time |
| Stock | Its formula | — (computed, not stored) |
| Roles | "A credit manager may approve" | "Budi is credit manager from March" |
| Minimum stock | The reaction "below the minimum, wake the agent" | The minimum **per item**; and each decision to send when the reaction fires |
| The purchasing agent | Its workflow and the kinds of its limits | The values of its limits, as settings, and the installer's advance approval (D-83); or a specific advance approval "below 50 million, until December" |
| Stripe | The mapping of fields | Nusantara's Stripe account identifier, as a setting. The API key → the vault, neither |
| Next month's sales forecast | — | A **fact**: a decision or estimate of a person (or an agent, with an approver) (decision 0025 of the standard) |
| Installing a version | — | A fact |
| A module draft | Neither — the draft space | — |
| Examples of proof | Part of the module, with no real personal data (PROOF-9) | — |

- **Tax rates set by law** are a dated rule in a community tax module (the rule picks the rate by date; a new law → a new version). A tax facility that only one organisation has is a fact. The module set follows *R*, so a rule set by law is written as a dated rule (D-101, [C3](../c3-evaluator.md#the-questions-that-can-be-asked), point 4).
- **Rules disguised as settings** — a setting can change behaviour without proof or freezing (for example an approval limit set to 1 trillion). Four guards:
  1. A module **declares its settings** with a mark on the property card and an optional default; **who may change them** and their **sensible bounds** are ordinary constraints, required by a rule of the mandatory quality rules in the configuration layer (D-79, D-86; [the marker for settings](06-settings.md#the-marker-for-settings)).
  2. **Every change of a setting is a fact**, with history, actor, reason, and two times — through the base kind of action "change a setting", which requires the reason (D-79).
  3. A module's **examples cover the range** of its settings.
  4. **The value of a fact never holds logic.** Storing "price × 1.1" as a setting for the system to run would smuggle a rule into the kernel past proof and freezing.
- **And the reverse: the graph holds no particular data** of an organisation — a module does not plant Nusantara's warehouses as a choice list.
- **Guidelines for module authors** (D-90; from the [kernel–graph paper test](../../../appendix/kernel-graph-paper-test.md)): values agreed with or sent to outside parties are stated as facts in the transaction itself, not computed again from lists that change; **a change for everyone is a rule**, not a mass of facts (it also saves load).

### Disciplines

*(D-52)*

| Discipline | Meaning | From |
|---|---|---|
| **1. No construct without its runner** | Every form enters the graph together with the mechanism that runs it. Each of the four new forms (reactions, read rules, mappings, agent workflows) **comes with its mechanism in v1**, or is not in the graph | PoC P2 |
| **2. One judge** | The check at freezing is the only judge. Studio, agents, and editors that want to "check first" **call the same judge**; no second checker can disagree | PoC P2: a second gate and a parallel linter failed |
| **3. Declarative, no code** | The graph holds no code that runs. **No form — the standard's or the system's — may run a text value as a formula or a command** (the standard's operations are closed; the four new forms must not open that door). Computation beyond the standard goes through **outside calculation**: the result enters as a fact with actor and approver (`conformance/13-outside-calculation.md`) | I-B1; the standard |
| **4. Readable by people and machines** | Every concept has a definition, with what it includes and excludes; nothing only a machine understands | The standard (CONCEPT-1, P10) |
| **5. A boundary both ways** | No logic in the kernel; no particular data in the graph | D-51 |
