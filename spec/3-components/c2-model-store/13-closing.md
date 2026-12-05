# C2 — Model store (the graph): Closing

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Closing

*(D-171)* Part F of [the graph's discussion plan](README.md#discussion-plan), closed on 28 Nov 2026, after part E was done with the module lifecycle (D-166, D-170). A light closing: a consistency check of every part file against the decisions taken since part C closed (D-90), the load map, what part F still held, and a comparison with the plan. No blind paper test: the graph had paper tests A and B (D-78, D-89), and the texts changed since were traced blind in the paper test across the main paths (D-158) and in the closing of the module lifecycle (D-169).

**Part F, item by item:**

| Item of part F | Where it stands |
|---|---|
| Technology | **Done** in the joint session on storage and speed: structures in memory, no graph database (D-121); the module text in JSON, the compiler in the language of the core (D-127); Rust (D-151) |
| Where the store lives | **Decided here:** the local store in the organisation's folder, as truth, backed up and copied to the standby ([02 shape](02-shape.md#module-store), point 7) |
| What the PoC leaves | **Done** by D-156 — no code; its lessons taken up: the file store became the module store (D-62); the seal, the fingerprint and the freeze record, with signatures by the home — *decided by D-218* ([§4](../../4-cross-cutting.md#the-authenticity-of-module-packages)); the transcript, evidence that may be attached (D-62); the computed catalog, the compiled model (D-63); the health report, the health measures (D-166) |
| The load map | **Decided here:** [below](#load-map) |
| Minimal mechanical tests | Those of [§6](../../6-implementation.md#testing): the standard's conformance cases, the system's conformance suite with its reference judge (D-132, D-135), the compiler's three tiers (D-127, D-133), and the fingerprint test — every set ever used compiled again, identical (D-63, point 7). **Nothing is added** |

**Two open points of the format, decided** ([the module text format](12-module-text-format.md)): units are spelled as the notation spells them, confirmed; two lists whose order means nothing — the bridges of a card, the facts a call records — are kept as written, an exception to principle 5 named openly. The third point, the view for agents, stays with part D (Q-03). *Decided by D-202:* a map and cards ([C6](../c6-doors-in.md#the-form-of-the-model-for-agents)).

**A gap decided:** a proposal keeps its proposed facts as facts of their properties, never as one block of text, so that the personal mark and redaction reach them ([base modules](11-base-modules.md#base-modules-the-application-and-the-birth-package); found by D-98, case 6).

**The consistency check** found seven texts left behind by later decisions, each fixed in its place and marked D-171: a withdrawn version already installed may be kept by an application (D-169) — in the module header and in the module store; Rust confirmed (D-151); the mark "at most one contribution" among the mandatory checks of door 41 (D-166); the doors' load pointed to the load map; five generic kinds of action, not two (D-96, D-159); no defaults of settings in an example kernel (D-162).

### Load map

*(D-171)* Stage 1 of measuring speed and load ([§6](../../6-implementation.md#testing), D-49): the graph's operations, how often they run, the size of their data, and which are expensive. Measured numbers come from the small compiler of the joint session ([its result](../../../test/Q-15-compiler/README.md#result)).

| Operation | How often | Size | Expensive? |
|---|---|---|---|
| **The doors** — cards, indexes per caller, the set resolver | Very often: C4 on every action, C3 and C12 on every reading | Answered from memory over a small model | No |
| **Compiling one version** — read, check, index | Once per version ever, kept by its fingerprint and shared by every organisation that uses it (D-63) | About 73 KiB of memory a module | No |
| **Linking one set** | At the preparation of an installation, at start, and on demand — a scenario's draft at every change, a module's own set for its examples, a past set for a question about a past *R* | About 3 – 4 ms a set (3.1 ms for the standard's sets, 4.4 ms for the system's samples) | No; a draft changed often compiles only the draft again and links again |
| **Compiled models kept in memory** | One per set in use | The modules of the set, about 73 KiB each | **Watched:** every organisation's set holds its own application, so whole sets are rarely shared — only versions are. The memory of many organisations on one infrastructure is measured in the load test of the whole system ([§6](../../6-implementation.md#testing), stage 3); a model of a kernel asleep may be dropped, since it is a cache (D-63) |
| **Comparing two sets** — the behaviour-change report | At every installation and freezing | Small | No; **the numbers of the impact** on real data are the evaluator's, in the background (D-105, D-107) |
| **Quality rules and health** over the meta view | At every freezing; health on demand | One meta view per set or draft | Computed by C3 at the call of C10 (D-107) |

**Compared with the plan:** every item of part F is closed; nothing was decided outside it. The decision on where the store lives also aligns the kernel's physical form ([C1 05](../c1-kernel/05-physical-form.md#physical-form)). **What stays open of the graph:** part D, agents, with doors in (D-91) — Q-03 and Q-26. *Moved:* Q-35, whether an ended task still reads, to the read gate ([§2 Open](../../2-architecture.md#open)); the note on identifiers of entities moved to another kernel, to the [kernel's notes](../c1-kernel/README.md#from-the-kernelgraph-paper-test).

**The graph is closed, except part D.** **Next:** identity (C7), then the read gate (C12) (D-91, D-170).
