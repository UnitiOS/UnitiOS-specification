# C13 — Presentation: meeting the gates

*In short:* what the write gate, identity, and the doors add for the shell, with no judge weakened — a refusal naming its part, the official shell a person's own application, "check only" while typing, a door pushing only "changed", the checks of formatted text and of a pointer, and one confirmation of will for a list of approvals, each recorded apart.

## Specification

### Meeting the gates

*(D-279, D-280)* Root question: **what must the write gate, identity, and the doors add so that the shell is good to use — with no judge weakened?**

**What follows** — *D-279:*

| # | Decision | Component | From |
|---|---|---|---|
| 1 | **A refusal names the part of the action at fault** — which entity, which part given, which property —, beside its code and reason; **never a closed value**. So a form marks the field | [C4](../c4-write-gate.md), [§4](../../4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again) | Gap 1 of the [interface](../../../explore/interface.md); the read gate |
| 2 | **The official shell registered as a person's own application from birth**, so that it uses "check only" and the doors for persons only; never an agent | [C7](../c7-identity.md) | Gap 4; the shell part of the core (D-246) |
| 3 | **"Check only" while typing** through the door that exists (D-98); its limit of rate not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)) | C4 | D-98, D-173 |
| 4 | **A door that pushes changes to the shell — carrying only "this page changed", never content.** The shell asks again through the ordinary doors of reading, so **the read gate does not change at all**. The evaluator knows when a value may change (D-104). *Stated openly:* a signal "changed" may hint that a part closed to the reader changed — within the limit already stated, **no promise against inference** (D-25). *D-370:* what tells the doors in that a page changed is not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)) | [C6](../c6-doors-in.md) | Gap 5; D-25; D-104 |
| 5 | **Formatted text as a value:** the write gate checks its writing and refuses what does not parse; the index of search over its plain form; **one limit of size for every value of text**, its number not fixed by this specification ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)) | C4, C6, C1 | D-259 |
| 6 | **Search over the text of clauses**, through the meta view, by its read rules | C6, [C12](../c12-read-gate.md) | D-260 |
| 7 | **A pointer to a place:** the write gate checks — *D-290:* — that its document exists and is open to the actor, and the place's form — a page ≥ 1, an area within 0 – 1. **The gate never reads a file's content** | C4 | D-274, D-275, D-290 |
| 8 | **The confirmations of review of a changed clause** shown on the confirmation page of freezing — one confirmation | C7, [C10](../c10-module-lifecycle.md#freezing) | D-263 |

**Approving several with one confirmation** — *D-280:* **one confirmation of will for a list.** The confirmation page shows **every item**, with its main values, and the totals; **the fingerprint confirmed covers the whole list** (D-173). **Every approval is still recorded apart**, each referring to the same confirmation. **The most items per list is not fixed by this specification** ([§6](../../6-targets-and-conformance.md#not-fixed-by-this-specification)). **Never through an agent's door** (D-26). Advance approvals with limits stay available beside it (D-21). *Made clear (D-291; [the blind paper test](../../../appendix/presentation-blind-test.md)):* **an approval here is that of D-21** — of a proposal, by the one responsible; a module's own action named "approve" is an ordinary action, done on several rows by a list's action on several rows ([B2](02-form-of-a-view.md#page-patterns-and-their-regions)). **An agent may gather the list and hand the person the link** (D-173); only the person confirms. **A list longer than the most items is confirmed in parts.** **One approval refused by the write gate leaves the others recorded**; the page shows which. *Why:* real work — a claims handler approving 200 a day — becomes possible, each item still seen and recorded. *Not chosen:* one by one, with advance approvals for volume — stricter on paper, but pushing organisations to looser automatic approvals.

**Checked against the cases:**

| Case | Result |
|---|---|
| A receptionist types a date of birth in the future | ✓ The field marked, with its reason |
| A claims handler approves 40 claims at once | ✓ One passkey; 40 approvals recorded; the page shows 40 items and their total |
| An agent tries to approve a batch of claims | ✓ Refused — only a person's door |
| An agent builds a module; the map in the Studio changes live | ✓ A signal "changed"; the shell asks again |
| An agent writes formatted text that does not parse | ✓ Refused by the write gate, naming the part |
