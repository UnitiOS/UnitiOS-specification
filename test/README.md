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

*(D-112)* For that session only, these rules are looser ([§6](../implementation/3-testing.md#the-method)):

- **Rule 1:** a check may also confirm an analysis, or compare choices side by side; several checks may answer one question. Each check still names its open question, and the part of the [session's plan](../implementation/components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing) it serves.
- **Rule 3:** a check also states its **failure criterion** before it starts.
- **Rule 2:** tools shared by several checks (a data generator, measuring tools) are kept in one folder of their own, `shared/`, created when its first tool exists; reused until the session closes; never product code. *Since D-135:* kept as a reference after the session, not discarded.
- Only the core already designed is touched: the kernel, the write gate, the evaluator, the graph's compiler. *Since D-133:* for correctness, stand-ins for components not designed apply only what is decided; their speed is not measured (D-134).

When the session closes, the rules above hold again unchanged.

## Checks

| Check | Question | Status |
|---|---|---|
| [`Q-15-rust-gate/`](Q-15-rust-gate/README.md) | Can the core be written in Rust? Step 1 of the joint session's six steps (D-126) | **Passed**, run 13 Nov 2026 (D-129); the measure of pauses restated (D-130) |
| [`Q-15-module-format/`](Q-15-module-format/README.md) | Does the module text in JSON hold every form without changing its meaning? Step 2 of the joint session's six steps (D-127) | **Passed** 18 Nov 2026 (D-131): the standard's forms, seven proofs, no difference; all seven of the system's forms drafted and proved, no difference. Its documents and tools kept as the system's conformance suite and reference judge (D-135) |
| [`Q-15-compiler/`](Q-15-compiler/README.md) | Can the graph's compiler be written in Rust, with exactly the reference's meaning for the standard's forms and the system's forms alike? Step 3 of the joint session's six steps (D-136) | **Run** 18 Nov 2026 (D-137): every compiled model, fingerprint, and verdict the same as the reference's, and as the standard's reader; 12 planted faults caught; the draft format corrected by what it found. **Passed** 19 Nov 2026 (D-138) |
| [`Q-15-core/`](Q-15-core/README.md) | Do the kernel on stack B, the write gate, and the evaluator run together behind the small compiler, with exactly the reference's results for the standard's forms and the system's forms? Step 4 of the joint session's six steps (D-139) | **Specified** 19 Nov 2026. **Run** 19 – 20 Nov 2026: every example as expected and the reference's; both fast paths and every replay as the facts give; 42 planted faults caught. **Passed** 20 Nov 2026 (D-140) |
| [`Q-15-measure/`](Q-15-measure/README.md) | Is the speed of the core reasonable against the targets — met at Nusantara's volume, and estimated for the insurer from a curve? Step 5 of the joint session's six steps (D-141) | **Running** — stages 5.1 – 5.3 passed, 21 Nov 2026; stage 5.4 run, the heavy report failed after tuning (D-143), 22 Nov 2026; stage 5.5 run at 15 million actions only, what falls short brought to the closing (D-144), 23 Nov 2026 |
| [`Q-03-agent-view/`](Q-03-agent-view/README.md) | Which form of the model is given to agents — and is the graph a semantic layer? Part G3 of the doors in | **Run** 2 Dec 2026: 12 fresh isolated sessions, 120 of 120 concepts found, no fabrication; map and cards as accurate as the stored form, cheaper. **Decided** 3 Dec 2026 (D-202) |
