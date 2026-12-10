# C2 — Model store (the graph): Closing

*In short:* the graph was closed by a light closing — a consistency check, the load map, and where the local store lives.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Closing

*(D-171)* A light closing, with no blind paper test: the graph had paper tests A and B (D-78, D-89), and its texts were traced blind in the paper test across the main paths (D-158) and in the closing of the module lifecycle (D-169). A consistency check of every part file against the later decisions; the gaps it found — where the local store lives, two points of the format, the mark "at most one contribution" among the mandatory checks, and a proposal keeping its proposed facts as facts of their properties (found by the write gate's test, D-98, case 6) — are decided in the sections above and in [the module text format](12-module-text-format.md), marked D-171. The module text is written in JSON (D-127). What the PoC leaves is taken up (D-156): the file store became the module store (D-62); the seal, the fingerprint and the freeze record, signed by the home (D-218); the transcript, evidence that may be attached (D-62); the computed catalog, the compiled model (D-63); the health report, the health measures (D-166).

### Load map

*(D-171)* The load map ([testing](../../../implementation/3-testing.md#speed-and-load), D-49): the graph's operations, how often they run, the size of their data, and which are expensive. Measured numbers come from the small compiler of the joint session ([its result](../../../test/Q-15-compiler/README.md#result)).

| Operation | How often | Size | Expensive? |
|---|---|---|---|
| **The doors** — cards, indexes per caller, the set resolver | Very often: C4 on every action, C3 and C12 on every reading | Answered from memory over a small model | No |
| **Compiling one version** — read, check, index | Once per version ever, kept by its fingerprint and shared by every organisation that uses it (D-63) | About 73 KiB of memory a module | No |
| **Linking one set** | At the preparation of an installation, at start, and on demand — a scenario's draft at every change, a module's own set for its examples, a past set for a question about a past *R* | About 3 – 4 ms a set (3.1 ms for the standard's sets, 4.4 ms for the system's samples) | No; a draft changed often compiles only the draft again and links again |
| **Compiled models kept in memory** | One per set in use | The modules of the set, about 73 KiB each | **Watched:** every organisation's set holds its own application, so whole sets are rarely shared — only versions are. The memory of many organisations on one infrastructure is measured in the load test of the whole system ([testing](../../../implementation/3-testing.md#speed-and-load)); a model of a kernel asleep may be dropped, since it is a cache (D-63) |
| **Comparing two sets** — the behaviour-change report | At every installation and freezing | Small | No; **the numbers of the impact** on real data are the evaluator's, in the background (D-105, D-107) |
| **Quality rules and health** over the meta view | At every freezing; health on demand | One meta view per set or draft | Computed by C3 at the call of C10 (D-107) |

*For building* — the graph's build sheet, when each part is built, and its tests: [C2 — for building](../../../implementation/components/c2-model-store.md).
