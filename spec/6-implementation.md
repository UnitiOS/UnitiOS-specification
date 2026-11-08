# §6 — Implementation

**Status: In discussion.** Testing is decided (D-03); the rest is filled last.

## Specification

### Testing

*(D-03)*

- **As few tests as possible, and mostly mechanical.**
- **"Correct" for v1** means: the standard's conformance tests ([`conformance/`](../../uniti-standard/conformance/README.md)), plus the mechanical tests each component file lists.
- **No separate test projects**, reference cases, pilot organisations, or evaluation tracks (D-02).
- **One exception:** when a decision truly cannot be made by analysis, a small, time-boxed mechanical check is allowed, in [`test/`](../test/README.md) under its rules. Otherwise the decision is made by analysis and the risk is written down.
- **Added by D-49: speed and load are measured, as part of the mechanical tests** — not a new test track, and no longer left to analysis alone:

| Stage | When | What |
|---|---|---|
| 1. A load map on paper | From the kernel on, in every component as it is designed | Each component lists its operations, how often they run, the size of their data, and which are expensive |
| 2. A thin slice measured | In the joint session on storage and speed (D-47), before the physical design is locked; by its [plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111) | A small prototype of the core — kernel, write gate, part of the evaluator — filled with data of a reference load, to measure instead of guessing |
| 3. A load test of the whole system | During implementation | All components together, with several organisations at once |

  **Four reference loads**, the same for every component: a small organisation; Nusantara (about 6,000 actions and 150,000 facts a day, three years to migrate); **a large insurer** (sketch, all assumptions: about 3 million policies, perhaps 200,000–500,000 actions and 5–15 million facts a day — 50 to 100 times Nusantara; chosen because insurance leans hardest on two times: backdated policy changes, contracts that live for years, premiums computed again, claims corrected, reports to regulators as known at a closing date); and many organisations on one infrastructure. The insurer's profile is written here, as the first part of the joint session (D-111; before, it was to be drafted in §4 before the session); the thin slice is measured first at Nusantara's size, then at the insurer's.
- **Added by D-112: looser rules for the joint session on storage and speed, for that session only.**

  | Rule | Under D-03 | In the joint session |
  |---|---|---|
  | When a check is made | Only when analysis cannot decide | Also to **confirm** an analysis, and to **compare choices** side by side |
  | Number of checks | One per question | Several per question |
  | Code | Discarded after its check | **Shared tools** (a data generator, measuring tools) reused across checks until the session closes; never product code |
  | Scope | One question | **Kept:** each check names its question, its time limit, and its failure criterion before it starts |
  | What is touched | — | Only the core already designed: the kernel, the write gate, the evaluator, the graph's compiler |
  | Result | A decision in the specification | **Kept:** decisions and numbers, never a prototype |

  When the session closes, D-03 holds again unchanged.
- **Added by D-14:** the outside agent's capability is tested, and must pass, as a completion criterion of v1 ([§1](1-scope.md#when-v1-is-done), criterion 8). This is the one test beyond the mechanical tests.

## Open

| ID | Question |
|---|---|
| Q-23 | How is the outside agent's capability tested, and what counts as passing? |

Still to answer in this section:

1. **Stages** — an ordered list, each with a fixed scope (the parts of the specification it implements) and exit criteria.
2. **Change control during implementation** — what happens when implementation shows that the specification is wrong or incomplete.

## Notes

Proposed during the discussion, not decided:

- **From the evaluator (D-107):** the reference loads have no number yet for **how many questions a day people and agents ask** — an agent may ask dozens in one task. To be added to the reference loads and set in the joint session on storage and speed, with the cost of checking read rules on what a large report really read.
- The specification is corrected first, through a new decision, and only then is the code changed. A finding about the standard itself goes through the standard's *findings gate*.
- A new idea during implementation goes to the out-of-scope list in [§1](1-scope.md#out-of-scope), not into the current stage.
- The first stage cuts through every layer, agents included, instead of building the foundation first and agents last.
- Every piece of work names the part of the specification it implements; work that names none is parked. A similar rule worked in P2.
- The specification is written at the level of behaviour, not implementation detail, and within a time limit.
