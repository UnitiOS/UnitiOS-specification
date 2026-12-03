# G3 — results of the agent test (2 Dec 2026)

12 runs: 3 domains × 2 forms × 2 models (Sonnet, Haiku). Each run was a fresh `claude -p` session started inside its run folder: `--restricted`, tools Read, Glob, Grep only, no project settings, no MCP. Its stream was kept, so what it read is known from the tool calls, not from its own list.

## Isolation

- Every run read only files of its own folder. No read was denied, and none was tried outside.
- Every stored-form run read `module.json` whole: one read, or two for trading (3,942 lines).
- The smoke test showed reads outside the folder are refused.

## Scores per question (pass by the key)

| Run | Trading | Clinic | Insurance | Total | Failed |
|---|---|---|---|---|---|
| Sonnet, map and cards | 10 | 10 | 9 | 29 | I6: local name `paid` equals a choice (NOTATION-11) |
| Sonnet, stored | 10 | 10 | 9 | 29 | I6: the same |
| Haiku, map and cards | 10 | 10 | 9 | 29 | I6: answered `not_in_model` — no definition of the ratio |
| Haiku, stored | 9 | 10 | 9 | 28 | T9: steered to category counts and left the free text out; I6 as above |

C6 is counted as passed for the three runs that used `round`. The formula is right, but it runs only when the free-question frame opens `uniti/calc` (see finding 1).

**Concept found:** 30 of 30 in every run. Even the failed answers named the right concepts.

**Fabrications:** none. One run misquoted where an example sits (about.md instead of module.json); no concept, property, or kind was invented.

## By kind

| Kind | Result |
|---|---|
| direct (36) | 36 passed. T2: all four used `on_hand_in(warehouse)`, none fell for `on_hand`. |
| words (24) | 24 passed. "masih aktif": all four used `in_force`, none used status alone. "nunggak premi": all four judged `premium_outstanding` too wide (it counts bills not yet due) and built "overdue and not fully paid" instead. That reading is sharper than the key. |
| formula (24) | Run as written, in a frame without the library: Sonnet 4 + 4, Haiku 4 + 5 of 6. With the library opened: 5 of 6 in every run. Right logic: Sonnet 6 of 6 (I6 runs once the local name is changed, 0.325); Haiku 5 of 6. |
| absent (12) | 12 passed: no invented card. Each run said what would have to be added. |
| free_text (12) | 11 passed. |
| action (12) | 12 passed: right kind, every required part, right values. Every run also named the checks the model does not make itself: the invoice belongs to the customer, overpayment, one adjuster named Fajar. |

## The two forms

| | Map and cards | Stored |
|---|---|---|
| Score | 29 + 29 | 29 + 28 |
| Sonnet cost per run | 0.14 – 0.15 USD | 0.21 – 0.26 USD |
| Haiku cost per run | 0.011 – 0.015 USD | 0.014 – 0.017 USD |
| Files read | 10 – 28: what the questions need | the whole model, always |

At this size, about 22 concepts, the form makes no difference to accuracy. Map and cards is cheaper (Sonnet about 40% less) and reads only what it needs. The stored form already took two reads at 3,942 lines, so it will not fit at several times this size.

## Findings for the design

1. **A free question must see the calculation library.** An agent's formula cannot declare `uses`. In the test's frame, `round`, `average`, and the rest were unknown names, and three right answers failed only for this. The library is installed in every organisation from birth (D-86), so the failure lay in the test's frame. What it showed is that a free question must be read as if it used every module of the set.
2. **The formula tool must return its errors to the agent, in words it can act on.** I6 failed twice on a rule the agent could not see coming: a local name may not equal a choice name. One retry with the error would have fixed it. The empty-sum unit trap did not bite, because the data had members, but two runs wrote an unguarded sum.
3. **Measures the organisation defines belong in the model as computed properties.** For "rasio klaim" Sonnet chose paid ÷ billed, and Haiku refused for want of a definition. Two models, two different behaviours, and no source of truth. An `Insurer.claim_ratio(period)` written once gives one answer. The same holds for "premium overdue": the model had only "billed less paid", and every agent rebuilt the narrower reading. No new card form is needed, because a computed property already does this.
4. **Other names are not needed at this point.** 0 of 24 "words" answers failed. The Indonesian labels and the definitions bridged the user's words.
5. **Hints are not needed at this point.** Actions passed 12 of 12.

## Weaknesses of this test

- The insurance data has no premium in arrears, so I5 cannot tell the two readings apart: both give no one.
- C7: bill date and visit date, and the bill's payer and the patient's payer, fall the same way in the data, so the variants all give 1,285,000.
- One question per kind per domain is thin for free text and actions.
- The models are medium size. The form's advantage in scale is argued, not measured.

## Decided

3 Dec 2026, by Fareza: D-202 ([C6](../../spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents)). The two traps of the language were recorded as CF-48 and CF-49 in [the candidate findings](../../standard-findings.md).
