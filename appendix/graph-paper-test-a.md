# Paper test A — the forms of the standard in the graph

*31 Oct 2026. Planned in [C2](../spec/3-components/c2-model-store/README.md#discussion-plan) (D-67). It tests the decisions of C0 – C5 (D-67 – D-77) on cases from the standard's own conformance tests, and looks for ideas for the extensions left open (packaging units, ordered choices; D-75). Findings are proposals until Fareza decides; each names the place it would go.*

## Cases

Chosen before the test; none added during it.

| # | Domain | Conformance examples | What is tested |
|---|---|---|---|
| 1 | Finance | K2 `october_revenue`, `september_revenue`; K3 `unbalanced_journal` | Units and currencies, a rate as a fact, the library, a constraint that rejects |
| 2 | Inventory | P1 `available_while_rented`, `without_rental_module`; P2 `cogs_after_issue_15`; P4 `stock_short_one_day` | Contributions per set, level 2 (`fold`), a constraint over future days; ideas for packaging units |
| 3 | Rental | S2 `rate_every_day`; S4 `twelve_days_late` | History of a value, ranges, a capped fee |
| 4 | Payroll | G3 `october_salary` | A parameter, a change in the middle of a period |
| 5 | Clinic | C1 `claim_october`; C2 `median_six_visits` | A running state, the library median (level 2); ideas for ordered choices |
| 6 | Organisation | O1 `company_cost`; O2 `large_approved_by_self`; O3 `posted_back_to_draft` | Level 3, a constraint reading actor and approver, status transitions |
| 7 | Change | U3 `march_accumulated` (v3 → v4) | Contract between versions, a replaced example, the behaviour-change report |
| 8 | Module swap | `return_through_other_cashier` | Different sets, a shared concept, child concepts from other owners |

## Results per case

**Written** = expressible in the stored form (a structured document, formulas as trees, D-61, D-73). **Compiled** = what the compiler produces. **Boxes** = text, check, structure, doors (D-64).

| # | Written | Compiled (main structures) | Boxes | Notes |
|---|---|---|---|---|
| 1 | ✓ | Compound units IDR/USD and quantity money/money; a choice constant `IDR` in a formula; the reason kind "not single" | ✓ | Units need algebra (F2). The balance constraint is on *Journal* but read through its lines (F3) |
| 2 | ✓ | The effective contributions of `Item.available` **per set**: three in one shop, two in the other (D-63, D-73) ✓; records and lists inside `fold`; a helper with no concept (`take_out`) | ✓ | Amounts are pure numbers — the place where packaging units hurt (F11). The rejection names the action's time, not the failing day (F4) |
| 3 | ✓ | `history` over a range; durations divided by `1 day` | ✓ | Two policies for one notion; an organisation picks one (F6) |
| 4 | ✓ | A parameter of type range; a path through a reference (`this.contract.monthly_salary`) | ✓ | The path must be indexed backward too (F3) |
| 5 | ✓ | A `fold` per policy read by every claim; `median` from the library | ✓ | At an insurer's scale, a projection (C3). No ordered choice is needed here |
| 6 | ✓ | Bounded recursion (level 3); `this_action.actor/approver`; `before_action` | ✓ | Comparing a possibly empty reference needs `exists` (the standard's finding A32) — a pitfall (F5). Status transitions fit kinds of action (F7) |
| 7 | ✓ | Example status, reason, and replacement inside the text of v4; the behaviour-change report through comparing sets (D-65, door d) | ✓ | Where "replaced by" lives differs for examples and for deprecated content (F8) |
| 8 | ✓ | Child concepts of another owner's concept; VALUE-16 against concept descendants per set; an application module that only uses others (D-77) | ✓ | An organisation cannot align two vendors' concepts (F9) |

**Verdict:** all eight cases can be written, compiled, and given their four boxes. No foundation decision of C0 – C5 failed. The application mark (D-77) is confirmed by two cases (P1's shop, the Happy Camp shop). The conformance modules use the short form with no cards; they run as drafts in example kernels, which D-57 allows, through the translator (D-61).

## Findings

| # | Finding | Kind | Proposed place |
|---|---|---|---|
| F1 | Conformance modules are in the short form (no cards), so they cannot be frozen; they run as drafts in example kernels through the translator | Confirms D-57, D-61 | None needed |
| F2 | **Compound units and unit algebra**: IDR/day, IDR/USD, money/money, a duration divided by `1 day`. The unit structure of D-68 ("a map from unit to quantity") must also compute compound units and check quantities by algebra | Refines a decision | C2 values (D-68), box (c) |
| F3 | **Two shapes of path in the dependency index.** A *forward path* (`this.contract.monthly_salary`): a change on the contract affects every employee that refers to it, found through kernel door 10. A *reverse selection* (`all(JournalLine, b: b.journal = this)`): a change on a line affects the journal it names. Without recognising both, C4 must re-check every entity of a concept at every time touched (`form/06` §2.12 step 2) — unscalable | Refines a decision; impact on speed | C4 rules (D-73), box (c); input to C3, C4, C9 |
| F4 | **The rejection names the action's time, not the failing day** (P4 rejects at 15 Oct; the shortage is on 21 Oct — the standard's finding A30). For ease, the rejection should carry the place it failed from the trace, and a message may hold values from it ("short on 21 Oct") | Extension | C4 rules: a constraint's message with values; C3/C4 for the trace |
| F5 | **The empty-value pitfall**: comparing a reference that may be empty makes the whole result not computable (O1, the standard's A32). The compiler should warn on comparisons with optional properties not guarded by `exists` | Ease | C4 rules, box (b), as a warning |
| F6 | **Settings that select among declared rules** (rental policy A or B): legitimate — the value only selects, the logic stays in the graph (D-51, guard 4) | Input | C6 settings |
| F7 | **Status transitions are kinds of action plus one constraint** (submit, approve, post, each stating its status, guarded by `before_action`) — no state-machine form is needed | Confirms D-71 | None needed |
| F8 | "Replaced by" lives **in the module text** for examples (an example's status in the new version) but **in the store** for deprecated content (D-67) | Clarification | C2 inventory (D-67) |
| F9 | **An organisation cannot align two vendors' concepts.** QuickRent's Booking cannot be made a Rental: only the owner of a child concept may state its parent (`form/05` §2.3), and a bridge never changes a result (RELATION-9). Integrating two vendors needs the vendors' cooperation — a limit on assembly | Question; possible extension | Open question in C2 |
| F10 | **Ordered choices — an idea.** O2's positions (staff < manager) and priorities need order; transitions (O3) do not. Minimal extension: a card part **"ordered"** on **closed** lists, order as listed, allowing `<`, `≤`, `>`, `≥` between choices of the same list. Open lists stay unordered, since an added choice has no place in another owner's order | Extension | C2 values (revisits D-68; CF-19) |
| F11 | **Packaging units — an idea, by analogy with currency.** Currencies already work this way: units differ, so adding them is a mismatch, and converting needs a **fact** (the exchange rate). Packaging units can follow the same pattern: a quantity **"count"** whose units are an **open list** (carton, box, bottle — as annotations, like UCUM's `{carton}`), so adding cartons to bottles is a unit mismatch the compiler catches; conversion reads **a fact per item** ("24 bottles per carton"), through a library helper like `convert_money`. The unit check is restored; the standard's closed code lists are untouched | Extension | C2 values (revisits D-68; CF-18) |
| F12 | Load: a `fold` per policy read by every claim (C1) is heavy at an insurer's scale | Input | C3 projections; the load map (D-49) |

## Three goal questions, over the whole test

- **Held?** Yes: eight domains, levels 1 – 3, contributions across modules, the two times, version contracts. The limits found are an organisation aligning vendors' concepts (F9) and the two values extensions (F10, F11), each with a way.
- **Easy?** Weakest point: rejections and empty values (F4, F5) — where a person or an agent is told *why*. Kinds of action make status changes natural (F7).
- **Impact?** The dependency index with both path shapes (F3) is what makes checking and noticing scale; packaging units by analogy with currency (F11) keep the protection of units where mistakes are most common.
