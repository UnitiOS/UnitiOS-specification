# Short Checks

A place for **short, time-boxed checks** allowed by D-03: only when a decision in the specification cannot be made by analysis.

## Rules

1. **Every check answers one open question** (`Q-xx`) from a specification section. No check without a question.
2. **One file or one folder per check**, named after its question: `Q-05-kernel-read-cost.md`, or `Q-05-kernel-read-cost/` when it needs code or data.
3. **The first lines of a check state:** the question, the section it serves, the time limit, and the date.
4. **The result is written in two places only:** at the end of the check, and as a decision in the specification section (see [`../CLAUDE.md`](../CLAUDE.md#6-recording-a-decision)).
5. **Checks are mechanical.** No scenarios, pilots, or evaluation tracks (D-02).
6. **A check never grows into new work.** Whatever it reveals beyond its question goes to the section's **Open** list or to the out-of-scope list in [§1](../spec/1-scope.md#out-of-scope).

## The joint session on storage and speed

*(D-112)* For that session only, these rules are looser ([§6](../spec/6-implementation.md#testing)):

- **Rule 1:** a check may also confirm an analysis, or compare choices side by side; several checks may answer one question. Each check still names its open question, and the part of the [session's plan](../spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) it serves.
- **Rule 3:** a check also states its **failure criterion** before it starts.
- **Rule 2:** tools shared by several checks (a data generator, measuring tools) are kept in one folder of their own, `shared/`, created when its first tool exists; reused until the session closes; never product code.
- Only the core already designed is touched: the kernel, the write gate, the evaluator, the graph's compiler.

When the session closes, the rules above hold again unchanged.

## Checks

| Check | Question | Status |
|---|---|---|
| [`Q-15-rust-gate/`](Q-15-rust-gate/README.md) | Can the core be written in Rust? Step 1 of the joint session's six steps (D-126) | **Passed**, run 13 Nov 2026 (D-129); the measure of pauses restated (D-130) |
| [`Q-15-module-format/`](Q-15-module-format/README.md) | Does the module text in JSON hold every form without changing its meaning? Step 2 of the joint session's six steps (D-127) | **In progress**, started 14 Nov 2026. The standard's forms: seven proofs, no difference. The system's forms: the mark for settings and the kind of action drafted, with the rule from a call to facts; nine proofs, no difference, and the standard's reference calculator accepts the facts; the extensions of the rule language drafted, eight proofs, no difference; the reaction drafted, seven proofs, no difference, its conditions run and nothing fired; the mappings drafted, ten proofs, no difference, applied by a stand-in and nothing sent or received; the read rule drafted 16 Nov 2026, nine proofs, no difference, its conditions computed and combined by a stand-in and nothing filtered; the agent workflow drafted the same day, nine proofs, no difference, its fence applied by a stand-in and no agent woken. All seven forms drafted; the verdict is Fareza's |
