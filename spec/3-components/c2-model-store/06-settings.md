# C2 — Model store (the graph): Settings

*In short:* a setting is an ordinary property marked on its card, with an optional default recorded as a fact at installation; who may change it and its bounds are ordinary constraints, required by the mandatory quality rules, and every change goes through the kind of action "change a setting", with a reason.

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### The marker for settings

*(D-79)* Root question: **which values may an organisation adjust, without a module of its own, to tune how a module works — and how are their changes guarded?** Settings as facts are the most recommended way to adjust a module ([§2](../../2-architecture.md#module-lifecycle), D-39), so they are a main path, not a side one.

**Kept.** The standard has no notion of a setting (searched 1 Nov 2026), but gives almost every part: a setting is an ordinary property whose values are facts with history and two times; who may change it, its bounds, and approval are ordinary constraints (`form/06` §2.12, "Reading the action"); a value for the whole organisation is read through a single entity, as the standard reads exchange rates (`single(all(ExchangeRate))`, `content/calc.md`).

**Holes:**

| # | Hole | Consequence |
|---|---|---|
| 1 | The system cannot tell which properties are settings | The freeze judge cannot require their guards; displays and agents cannot list what can be adjusted; the gate cannot treat their changes apart |
| 2 | No default value | Until a value is set, a rule reading it is not computable, and a constraint that is not computable is treated as not met (`form/06` §2.12 step 5): with no approval limit set, **every purchase without an approver is rejected** |
| 3 | Two pitfalls of the standard's mechanics | Decision 8 |

Decisions:

1. **A part of the property card, not a new form.** Two card parts: a mark **"setting"** and an optional **default value**. **The marker judges nothing**, as kinds of action (D-71): constraints remain the judge.
2. **Who may change a setting and its sensible bounds are ordinary constraints.** That every setting has them is **a rule of the mandatory quality rules** in the configuration layer (D-86), run by the one judge over the meta view (D-66, D-73) — no new check in the compiler.
3. **Defaults are recorded as facts at installation**, in the installation action, with the person who installs as actor, valid from the installation's valid time, and shown in the preview before installing (D-23); only for settings that have no fact yet. *D-171:* **not in an example kernel** — its bare birth has no organisation to carry them; an example states the settings it needs (D-162). *Why:* the standard's reading stays whole — a result never depends on a value that is not a fact; the history says where a value came from; results stay the same after an export. *Not chosen:* the compiler or the evaluator reading the default from the card, which would give results that differ from the standard's for the same facts. A default changed in a new version does not change organisations that set or received the old one (I-A11); it is reported as a behaviour change. **Settings per entity** (minimum stock per item) get no default at installation; guideline: the rule falls back to a setting for the whole organisation when the value is empty, guarded by `exists` (D-78).
4. **Agents with no person present:** an advance approval covers the change of a setting **only if it names that setting explicitly** — closed unless opened, as read rules (D-25). Approval at once, or later through a proposal, always works (D-21). A person who may change a setting alone needs no approver (FACT-20).
5. **Changes go through one base kind of action, "change a setting"**, with **a reason required** — an extension: the standard requires a reason only for correction, retraction, and redaction (FACT-21). Agents act only through kinds of action (D-71). Its place: the [base modules](11-base-modules.md#base-modules-the-application-and-the-birth-package).
6. **"This organisation" in rules:** a helper in the base module System returns the organisation's own entity — writable today, with no extension of the language. The organisation's own entity has a concept of its own, apart from the *Organization* used for customers and suppliers (D-85, [base modules](11-base-modules.md#base-modules-the-application-and-the-birth-package)).
7. **A preview of a change (impact):** the graph answers "which rules read this setting" from the dependency index (D-73), and a change can be tried first in a scenario kernel (D-40). The procedure belongs to C10 and displays, not to the graph.
8. **Two pitfalls, as guidelines for authors**, warned by Studio rules:
   - **A constraint on state that reads a setting** (one that does not read the action): changing the setting re-checks every entity of the constraint's concept at every later time (`form/06` §2.12 step 2), and the change may be rejected — "no negative stock" switched back on is rejected while any item is negative. Chosen knowingly, or written as a rule that reads the action, which is checked only for the entities the action touches (step 1).
   - **A rule that reads a setting at the asked time instead of the event's time:** a rate policy changed on 1 December would change October's rentals as known now. Read it at the event, for example `at(this.term.start, …)`.
9. **What is not a setting:** terms agreed with an outside party (a policy's coverage and cap) are facts in the transaction (a guideline in [the boundary with the kernel](01-concept.md#the-boundary-with-the-kernel)); a change for everyone required by law or a regulator is a rule, in a new version (D-51).

**Lowering the approval limit with an earlier valid time is accepted**, not rejected: an approval rule must read the action (it reads the approver), so it is checked only for the entities the action touches (`form/06` §2.12 step 1), and a change of a setting touches only the organisation's entity. Old orders are not judged again — the right behaviour, since an approval is judged at the time of its action. Many actions are re-checked only through constraints on state (decision 8).

Tested on seven cases:

| Domain | Case | Result |
|---|---|---|
| Organisation (conformance O2) | A purchase approval limit, a constant 10,000,000 in the standard's example | ✓ A setting with a default of 10 million; lowered with an earlier valid time, accepted; old purchases not judged again |
| Rental (conformance S2) | Rate policy A or B | ✓ A choice from a closed list, legitimate since it only selects ([paper test A](../../../appendix/graph-paper-test-a.md), F6); read at the rental's start |
| Inventory (built on P4's stock constraint) | "Negative stock allowed": yes or no | ✓ with care: a constraint on state, so switching the ban back on is rejected while an item is negative — chosen knowingly |
| Payroll (built on G3) | An overtime factor for the whole organisation | ✓ Read at the salary's period, not at the asked time |
| Clinic (conformance C1) | Coverage 80%, cap 10 million | ✓ **Not a setting:** terms of the policy, facts in the transaction |
| Insurer | A tariff changed by a regulator | ✓ **Not a setting:** a rule, a new version |
| Integration | A Stripe account | ✓ A text setting; the key stays in the vault (D-27) |

**Four boxes.** (a) **Text:** on the property card, the mark "setting" and an optional default value. (b) **Check at freezing:** by the compiler — the default fits its property (value type, unit and quantity, choice list, direction); a computed property cannot be a setting. By the mandatory quality rules over the meta view (decision 2, D-86) — every setting has constraints on who may change it and on its sensible bounds. By Studio warnings (advice, D-86) — examples cover every choice of a setting that selects among rules, and its bounds; the two pitfalls. Against the previous version: a changed default or marker is reported as a behaviour change. (c) **Structure, per set:** the list of settings with their defaults and concepts, and for each setting the rules that read it (from the dependency index). (d) **Doors:** C10 — the defaults to record at installation; C4 — is a fact a change of a setting (for advance approvals); C6 — a view of settings and the tool "change a setting"; agents and displays — what can be adjusted and what it affects.

Three goal questions: **held?** every kind of setting — for the whole organisation, per scope or entity, selecting among declared rules — has a way, and the boundary with contract terms and rules holds; **easy?** defaults, so that a module works at once after installing; a list of what can be adjusted; a reason recorded; a preview of the effect; **impact?** organisations tune modules safely without modules of their own, agents tune within clear fences, and changes of behaviour are seen before they happen. Candidate finding: CF-28.
