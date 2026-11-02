# Paper Test: The Kernel, the Graph, and Their Boundary

*29–30 Oct 2026. Tests the kernel's decisions ([C1](../spec/3-components/c1-kernel/README.md), D-32 – D-48) and the boundary between the graph and the kernel ([C2](../spec/3-components/c2-model-store/01-concept.md#the-boundary-with-the-kernel), D-51). The boundary and the disciplines it tests are D-51 and D-52; the decisions it led to are D-53 – D-58 in [`log.md`](../log.md).*

## 0. What is tested

Only decisions already taken. Speed (measured later in a thin slice, D-49) and parts of the graph not yet designed are left out; where a case touches them, an assumption is marked.

Questions: (1) does every step have a clear home — the graph, the kernel, or another component? (2) do the kernel's decisions hold, edge cases included? (3) does the boundary hold — no logic in the kernel, no particular data in the graph? (4) is reading at two times never ambiguous? (5) are the limits of v1 honest and explainable?

Organisations: PT Nusantara Distribusi (as in the [reactions paper test](reactions-paper-test.md) §1) and, for case 11, a large insurer (D-49). Numbers are assumptions.

## 1. Cases

### Case 1 — The first day of an organisation

Andi registers Nusantara's account in Community OS as founder. The main kernel is born; the birth action (order number 1) records Nusantara (type Organisation), Andi (type Person), founder → Andi, time zone Asia/Jakarta, and installs the base modules; C10 fills the register of the number of values; Andi installs the permission module and the application; Rina and Budi are recorded with their roles (facts; the meaning of the roles is in the graph). ✔

- The actor of the birth action is an entity created in that same action, and its facts use the versions that same action installs. Both need a written exception.
- **Edge:** Andi installs the permission module without giving anyone, himself included, the right to install. The birth rule ends and **no one can ever install again**. ✘
- **Edge:** Andi leaves, or later every administrator is gone. **No recovery path.** ✘
- **Edge:** the time zone was entered wrong (Makassar instead of Jakarta). By D-45 it can never change; the error (one hour when a date meets an instant) is small but **permanent**. ✘ Too strict for a day-one mistake.

### Case 2 — A setting changes

The sales module offers the setting "approval limit"; Andi records 100 million from 1 Nov. The rule is in the graph, the value is a fact, every order is checked with the limit in force at its date. ✔

- **Edge A:** the limit is set to 1 trillion, switching approvals off in practice. Guards come from the module (who may change it, sensible bounds) and the change is fully recorded. ✔ But **the system cannot tell which properties are settings**: the standard has no such notion, so the freeze judge cannot warn about a setting with no rule on who may change it. ✘
- **Edge B:** on 20 Nov the limit is set to 50 million **from 1 Nov**, while orders of 70 million were accepted without approval in between. The gate checks rules at the action's valid time and every later time (`form/06` §2.12 step 2), so the change is **rejected**. ✔ Right behaviour, but the rejection must name the orders affected, and one setting change may re-check thousands of actions (load).
  - *Corrected 1 Nov 2026 ([D-79](../spec/3-components/c2-model-store/06-settings.md#the-marker-for-settings)):* the change is **accepted**. An approval rule reads the action (it reads the approver), so it is checked only for the entities the action touches (`form/06` §2.12 step 1); a change of a setting touches only the organisation's entity, and old orders are not judged again. Many actions are re-checked only through constraints on state that read the setting.

### Case 3 — A tax rate rises by law

PPN rises from 11% to 12% from 1 January; the law appears on 20 Dec, version 2 of the community tax module is frozen on 5 Jan, Nusantara installs it on 8 Jan. Invoices of 1–7 Jan are recorded with tax version 1.

- An invoice of 3 Jan read today: 11% (what was sent) or 12% (what the law says)? Both are true for different questions.
- **D-22 already depends on the answer:** a message body is produced again from the facts, the module version, and the times, so past computations must be able to use **the version in force then**. This points the parked question (the module set for a past question) to a default: **the module set installed as known at *R***, with "computed with today's rules" as an explicit choice.
- The missing 1% is settled the business way: version 2 offers a report of invoices issued at the old rate after the law took effect; an agent proposes correction invoices. **The law is in the graph; the invoices and their corrections are in the kernel.** ✔
- **Guideline:** values agreed with or sent to outside parties (the price on an order, the total on an invoice) are stated as facts in the transaction itself, not computed again from lists that change.

### Case 4 — A chain of corrections

The list price of soap is 25,000 from 1 Oct; on 10 Oct it is corrected to 24,000 and the reaction "price below cost" fires; on 15 Oct the correction is retracted.

- Reading October's price by the text of the standard: **no value**. The gate warns (D-45); if the writer goes on, every rule needing that price becomes "not computable" — the warning matters more than expected.
- The reaction of 10 Oct is a recorded decision; the module's `late` policy decides what follows. Projections are rebuilt through C9. A correction of a correction reads clearly. Orders of October are untouched, since an order states its own price (case 3's guideline). ✔

### Case 5 — The wrong type

Maju Jaya was recorded as a Person with a birth date and an identity number; it is an Organisation. Five orders refer to it as customer; one sales contact refers to it through "contact person", which accepts only a Person.

- Correcting the type requires retracting the birth date and identity number in the same action (D-44). ✔ The orders stay valid ("customer" accepts both). ✔
- The contact now refers to an entity of the wrong type. ✘ D-44 looks only at the entity's own facts, not at **references from other entities**. The kernel needs a door: **who refers to this entity?**
- **Open:** Maju Jaya recorded twice as two entities. Neither the standard nor the design can say two entities are one: bridges exist between concepts, not between entities.

### Case 6 — An identity card scan, then a request to erase

Rina uploads Siti's identity card at onboarding; three months later Siti asks for erasure under UU PDP.

- Retracting says "never true" (false, and the value stays); ending keeps the value; the scan is referred to by an action, so it is not an orphan. **v1 (as decided in D-42) cannot erase.**
- What v1 can do: record the request and close access through read rules — restriction, not erasure.
- With the three seams of D-42 already in place, a minimal redaction action looks cheap.

### Case 7 — Scenarios and test kernels

- **7a.** A scenario on the main kernel at 30 Oct 08:00 uses draft discount version 4. Reading with it is allowed. **Recording** a hypothetical sale with a property of the draft is forbidden by CHANGE-4, which does not tell kinds of kernel apart — yet in a scenario the fact is not testimony and may be thrown away. ✘
- **7b.** The main kernel installs version 5 while the scenario is open: the scenario stays on its base. Applying it on 2 Nov re-checks with version 5 and must show the differences. ✔
- **7c.** A training scenario lives for months on a base of 1 Oct; reading through the layer costs (load).
- **7d.** A test kernel with Stripe in test mode: if it can use the same key as the main kernel, the guarantee that tests send no real effect falls. ✘ Also: doors must mark the kind of kernel clearly; realistic tests need synthetic data, since real data is not copied.

### Case 8 — A group of three legal entities

Nusantara Group runs one account with PT Distribusi, PT Logistik, and PT Retail as Organisation entities. A sale between two of them is one action with both sides; separation by read rules; books and tax per entity; consolidation and eliminations by a module; consolidation with a supplier on another account through doors. ✔

- **Edge A:** PT Retail is sold. No splitting in v1, but existing parts do it: a new account, the door "who refers to this entity" to find what belongs to Retail, a selective migration, Retail's history kept in Nusantara's kernel. Open: may moved entities keep their identifiers in the new kernel?
- **Edge B:** Retail wants POS module version 2, Distribusi does not. Not possible (CHANGE-16); by D-38 they should run separate accounts. ✔

### Case 9 — Migration, then relocation

Every decision of D-29 holds; scans from the old system enter the attachment store and duplicates are kept once by fingerprint. ✔

- **Edge:** people already work in the system while the migration runs; imports into the past re-check rules up to today's data and collide (stock suddenly negative). Procedure, not mechanism: rehearse in a test kernel, migrate before real use.
- **Relocation** moves the log, register, attachments, and rejection records unchanged. ✔ Missed: **the vault and the map of logins to entities** live in C7 and must move too. ✘ And proving that the log did not change on the way is the first real use of a fingerprint chain over the frames of facts.

### Case 10 — An agent proposes changes

- Raising the approval limit (a setting, so a fact): Budi may not, so the proposal goes to Andi, who approves from his app, not through the agent. ✔
- "VIP customers may exceed their credit limit by 10%" (a rule, so the graph): the agent drafts a small module through closed steps with examples; a person freezes it. ✔ The boundary holds.
- The agent stores "price × 1.1" as a setting, hoping a rule will run it: **impossible by structure** — the standard's operations are closed and none runs text. ✔ The four new forms must not open that door either.
- An agent woken by a reaction changes a setting: lawful with an advance approval, but a setting can change the whole system's behaviour.

### Case 11 — An insurer: a policy change three months back

On 30 Oct an added insured person is recorded on policy P, valid from 1 Aug. Rules are checked from 1 Aug on (few per policy); premiums of Aug–Oct as known now change, while the bills sent stay facts and an agent proposes adjustment bills; a claim refused in September is reviewed through the `late` policy; **the regulator's report as known at the 30 Sep close does not change**, and the restatement is the difference between two *R*. A tariff that changed on 1 Sep is chosen by date inside the rule, while the report of 30 Sep uses the module set installed then — confirming case 3. ✔

- **Edge:** a regulator requires a change to all 3 million policies, back to 1 July. As 3 million facts it is the worst load in the design; but a change for everyone is a **rule**, so by the boundary it belongs in the graph as one dated module version. **The right boundary also saves load.** Long histories per policy matter for indexes.

### Extra cases

- **X1 — Two actions race** for the last five bottles. Both pass a parallel check at state *N*; the first is stored as *N*+1; the second, still saying "follows *N*", is refused by the kernel; checked again at *N*+1, it is rejected. ✔ The order guard works. Storing is therefore always one at a time; only checking can run in parallel; for unrelated actions the gate need not re-check fully but can ask C9 whether the action before touched what it read. Hot items (a flash sale) are the real risk.
- **X2 — Export.** The approval is recorded first; the export is a snapshot up to an order number that includes it; redacted values go out as redacted; secrets never leave; by default only the main kernel; an export is data leaving the system, so a recorded business act.
- **X3 — Destruction.** What if the request comes from an attacker using Andi's account? It cannot be undone.

## 2. Evaluation against the plan

| Question | Result |
|---|---|
| 1. A clear home for every step | Met — and it found steps with no home (recovery, secrets per kind, migration during use, moving the vault) |
| 2. Kernel decisions hold | Mostly; three needed repair (time zone too strict, birth rule can lock out, type correction incomplete) |
| 3. The boundary holds | Met, with a bonus: it saves load; "no logic in the kernel" is guaranteed by the standard's closed operations |
| 4. Reading is never ambiguous | Met (chains of corrections, restatement for the insurer) |
| 5. Honest limits of v1 | Met (erasure, selling a subsidiary, one version per kernel, migration) |

**Not or barely tested:** the order guard under real contention (only X1 on paper), example kernels with stated recorded times, rejection records, removing orphan files, one-time permissions for agents. **Method limits:** the designs were tested by the same party that proposed most of them; for what matters most, an independent checker that has not seen the design work is good practice. Some repairs were proposals to be discussed, not checked as deeply as earlier decisions.

## 3. Findings and how they were handled

| Group | Finding | Handled by |
|---|---|---|
| A. Birth | Lock-out; no recovery; time zone too strict; exceptions of the birth action; a birth package | D-54 |
| B. Personal data | v1 cannot erase | D-55 (minimal redaction in v1) |
| C. The module set of a past question | Default: as installed at *R*; "today's rules" as a choice (cases 3, 11) | Parked to C2 part C and C3 |
| D. A new kernel door | Who refers to this entity | D-56 |
| E. Safety of kinds of kernel | Secrets per kind; drafts only in scenario and example kernels; no new form runs text | D-57; D-52 discipline 3 |
| F. Settings | A marker for settings in the graph; changes of settings by agents without a person present | Parked to C2; decided by D-79 |
| G. Operations | Relocation includes the vault and the login map; export and relocation verifiable; export and destruction refined; migration procedure | D-58; the migration procedure kept as an assumption (D-53) |
| H. Open | Duplicate entities; identifiers when moving entities between kernels; type correction and incoming references | D-56 (incoming references); CF-15, CF-16 |
| I. Guidelines and load | Values agreed with outside parties stated in the transaction; synthetic test data; long histories per entity; a change for everyone is a rule; fan-out of backdated setting changes; hot items | Notes in C1 and C2 |
