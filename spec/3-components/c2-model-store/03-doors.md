# C2 — Model store (the graph): Doors

*In short:* the graph's doors are read only, logical, and deterministic, every question and answer naming its module set — but door 49, the one door that writes, called only by the module lifecycle; components inside call them directly, outside parties only through the doors in and the read gate — 49 numbered doors, door 1, the set resolver, offered by the module lifecycle.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Doors

*(D-65)* Five points fix the nature and the kinds of the doors; the concrete doors, **collected from box (d) of every form**, are in the table below (D-90).

1. **Nature:** **read only** — the model never changes through a door; every change goes through C10 (D-60). *D-366:* **except door 49, the one door that writes, called only by C10** (D-353). **Logical** — "the rules that read this property", not a query to run — so the inside may change without disturbing callers. **Deterministic.** **Every answer names the fingerprint of its module set**, since every computed value names its module set (`form/06` §2.14).
2. **Every question names its module set.** C2 **never reads the kernel**. "Which set does kernel *K* use at *R* (or at order number *N*)?" is answered by a **set resolver owned by C10**, which installs versions and so owns what "installed" means. It reads installation facts **directly from the kernel, with no model** — the mechanism code knows the addresses of the base module "System" (D-46), so finding the set needs no set first. For the **current** set it keeps a **pointer**, moved at the cut (D-63). C10 is a caller of the kernel's door 2 (D-48).
3. **Seven kinds of door** (kinds, not the list) — *D-366:* the seventh, storing:

| Kind | What | Main callers |
|---|---|---|
| a. Resolving a set | Kernel *K* at *R* or at order number *N* → a set fingerprint. *Offered by C10* | All |
| b. Asking by address | The card of a concept or property, a rule, a choice list, a module's record, the number of values of a property | All |
| c. An index per caller | Checks for C4; computing plans for C3; dependencies for C3 (D-109); conditions for C5; the schema of the API and MCP for C6; read rules for C12; mappings for C11 | One each — the compiler's emitters (D-64); adding one is free |
| d. Comparing two sets | What changed, and the kind of change — computed, not stated by the author (CHANGE-5) | C10, for the behaviour-change report |
| e. Compiling on demand | A draft or a set → the model and all its holes, as data | C10, the Studio, agents |
| f. Views for agents | The whole map and a compact slice | Agents |
| g. Storing — *D-366* | A frozen version, or an owner's statement, into the store | C10 only |

4. **Who may call directly.** **Components inside** — C4, C3, C5, C6, C7, C12, C11, C10, and C13 (door 48, D-354) — call directly (D-90). **Outside parties** — agents, displays, applications built by others — **only through C6 (API and MCP), and always through the read gate** (D-30). The kernel never calls the graph: the register of the number of values is written by C10 at installation (D-46).
5. **Reading the model itself.** The read decisions on facts (D-25) do not cover the graph, which is not all public: community modules are open in Community OS's catalog, while an organisation's private modules may hold a price formula or a credit rule that some employees, or an outside party's agent, should not read. Every reading of the model by an outside party passes the read gate (point 4); **which part of the model whom may read** is judged by read rules over the meta view (D-82, [read rules](09-read-rules.md#read-rules), point 7). Computing a result for someone without showing the formula stays possible.

**The concrete doors** *(D-90)*, collected from box (d) of every form and from [paper test B](../../../appendix/graph-paper-test-b.md). Every one is logical and names its module set, and falls into one of the seven kinds above; every one but door 49 is read only. *D-367:* **every door answers what its question names, with the fingerprint of its module set** (point 1).

| # | Caller | Question → answered | Kind | From |
|---|---|---|---|---|
| 1 | All | Which set does kernel *K* use at *R* or at order number *N*; the pointer to the current set | a (C10's resolver) | D-63, D-65 |
| 2 | All | The card of a concept, property, choice list, rule, kind of action, reaction, mapping, read rule, or workflow, with its labels by language | b | D-61, D-70 |
| 3 | All | A module's record: freeze record, modules used, form versions, deprecated or withdrawn | b | D-62, D-77 |
| 4 | All | The effective choice list of a list | b | D-68 |
| 5 | All | Unit → quantity, with the algebra of quantities | b | D-68, D-78 |
| 6 | C4 | For an action: which properties apply and are required; is *A* a descendant of *B* | c | D-70 |
| 7 | C4 | Does a value fit: the choice in the effective list, the unit, the direction | c | D-68 |
| 8 | C4 | The declaration of a kind of action — generic kinds and repeating parts included — and does an action fit it | c | D-71, D-81, D-85 |
| 9 | C4 | Which constraints must be checked for an action, which may be skipped, which read the action (its kind, task, and on behalf of included) | c | D-73, D-89 |
| 10 | C4 | Is a fact a change of a setting; which settings belong to the workflow running | c | D-79, D-83 |
| 11 | C4, C10 (D-169) | A workflow's fences: kinds of action and draft operations allowed, direct or proposal, limits and their settings, settings named | c | D-83, D-89 |
| 12 | C4 | The kind of action of an incoming mapping; the properties for "find (or create) the entity" | c | D-81, D-89 |
| 13 | C4 | The kind of an actor: *Person*, agent, outside system, or the system (D-94) | c | D-85 |
| 14 | C3 | Computing plans: typed formula trees, contributions per open property, levels | c | D-73 |
| 15 | C3 | Which part of a trace belongs to which readable thing | c | D-82 |
| 16 | C3 | A module's examples, with the module's own set | c | D-77 |
| 17 | C3 | Which rules, constraints, and projections read property *X* (both shapes of path) | c | D-73, D-78 |
| 18 | C3 | Which reaction conditions read *X* | c | D-80 |
| 19 | C3 | What read rules read, for changes of position | c | D-82 |
| 20 | C5; C3 for the condition and its time plan (D-109) | A reaction: condition, time plan (a moment that can be computed, or periodic), once per, late, gather, consequence | c | D-80 |
| 21 | C12 | The condition behind a proposal, to compute whether it still holds when the proposal is read | c | D-85, D-110 |
| 22 | C6 | The schema per concept — the whole, per set; which part each reader sees is C12's, through door 33 | c | D-70, D-82, D-110 |
| 23 | C6 | One tool and endpoint per kind of action; the tools of a workflow | c | D-71, D-83 |
| 24 | C6 | Points of entry and their mappings; documentation for outside developers | c | D-81 |
| 25 | C6 | Hints of requirements from constraints | c | D-70, D-73 |
| 26 | C6 | The settings and the tool "change a setting" | c | D-79 |
| 27 | C6 | Web vocabulary through bridges (JSON-LD) | c | D-72 |
| 28 | C7 | The outside systems and names of secrets a set needs | c | D-81 |
| 29 | C7 | The workflow of a task or permission | c | D-83 |
| 30 | C7 | The concepts of actors, for mapping logins | c | D-85 |
| 31 | C11, C12 | Outgoing mappings: for C11, *D-355:* **the whole outgoing mapping** — every part, `http`, `safe_to_send_again`, `ceiling`, `answer`, and `proof` included; for C12, the rules of the content and of the recipient, to ask C3 | c | D-81, D-110, D-355 |
| 32 | — | *Withdrawn (D-110):* a recipient is a reader, judged by C12 through door 33. The number is not reused | | |
| 33 | C12 | The effective read rules per readable thing, parts of the model included through the meta view — for every reader, recipients of messages and the schema of the doors included (D-110) | c | D-82, D-110 |
| 34 | C12 | A workflow's read limits | c | D-83 |
| 35 | C12 | Personal data marks; the mark "opened only when named" (D-181); the properties that refer to files | c | D-70, D-85, D-186 |
| 36 | C10 | The number of values per property, for the kernel's register | b | D-46, D-70 |
| 37 | C10 | The plan of chained installs; one version per module | c | D-77 |
| 38 | C10 | The effects shown apart before installing: reactions recording automatically, incoming mappings, workflows and their widening, openings on others' content and on personal data | c | D-80 – D-83 |
| 39 | C10 | The cycle check of reactions per set | c | D-80 |
| 40 | C10 | The defaults of settings to record at installing and at birth | c | D-79, D-88 |
| 41 | C10 | Mandatory checks: configuration modules only grow; an application holds every configuration module and changes no result; *D-171:* a property marked "at most one contribution" has at most one in the set (D-166, D-169) | c | D-84, D-87, D-166 |
| 42 | C10 | The freeze gate: running examples, the map of coverage | c | D-77 |
| 43 | C10, agents | **Comparing two sets** — the behaviour-change report: reactions, mappings, openings, workflows widened, defaults | d | D-65, D-79 – D-83 |
| 44 | C10, Studio, agents; C12 | **Compiling on demand** — a draft or a set → the model and all its holes, mandatory quality rules and the Studio's warnings included; for a free question, **what its formula may read** (D-107, layer 1). Quality rules are formulas over the meta view, computed by C3 at the call of C10 — the compiler never calls the evaluator | e | D-65, D-73, D-86, D-107 |
| 45 | Agents (through C6 and C12) | The whole map and a compact slice; cards; examples as teaching material; a workflow's letter of assignment — as a map and cards (D-202, [C6](../c6-doors-in.md#the-form-of-the-model-for-agents)) | f | D-65, D-77, D-83 |
| 46 | Agents and people (through C6 and C12) | "What happens automatically?", "Which outside systems do we talk to?", "Who may see this?", "What may this agent do?" | c, f | D-80 – D-83 |
| 47 | C3 | **The meta view** of a set or a draft — its entities and facts of the meta vocabulary, read as the evaluator reads facts, at no time but the set's ([rules and examples](05-rules-and-examples.md), point 6). *D-353:* read by the default read rules and the navigation | c | D-66, D-203, D-353 |
| 48 | C13 | **The views of a set** — the structure of every view, for presentation ([C13](../c13-presentation/01-concept.md#its-doors)). *D-354.* *D-366:* **and the structure of the generated base** ([C13 part D](../c13-presentation/04-generated-base.md#the-generated-base)): concepts with their properties, grouped by the module that gives each; a concept's `title`; personal marks; kinds of action with their parts `given`, in written order; named readings and work lists; references between concepts. Labels, help, and which parts a reader may see are not answered here: presentation asks them of the read gate's door 1, the model through the meta view (D-82, point 7) | c | D-252, D-354, D-366 |
| 49 | C10 only (D-353) | *D-366:* **Store a version** — at freezing, and when a package is brought in. A frozen version — its document, its freeze record, its home's signature — or an owner's statement, signed → stored, **confirmed only after the standby has stored it** (D-171); or **an error, never a rejection** (D-60): it existed before; its number does not follow the previous version; its fingerprint does not match; its owner is wrong; its freeze record is incomplete; a module it uses is missing ([layers](02-shape.md#layers-and-boundaries), point 4; [module store](02-shape.md#module-store), point 4) | g | D-60, D-171, D-353, D-366 |

*Load:* called very often (C4 on every action), but answered from memory over a small model; *D-171:* in [the graph's load map](13-closing.md#load-map).
