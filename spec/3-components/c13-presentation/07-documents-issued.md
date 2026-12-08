# C13 — Presentation: evidence and documents issued

Part G of the [discussion plan](README.md#discussion-plan), in three steps (agreed 8 Dec 2026): **G1** the action "issue" and who its reader is; **G2** evidence — a pointer to a place in a file, a document's text searchable, the path from a document to facts; **G3** erasing a person within a document issued, and discussion as facts.

## Specification

### The action "issue" and its reader

*(D-272, D-273)* Root question: **what is recorded when a document is issued, and as whom is its content read?**

**What follows** — *D-272, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **A kind of action "issue" in the base module Documents.** Its parts: the view — its version the one in the module set at the decision —, its parameters, the position (*T*, *R*), **the fields of prose by the names the view gives them** (formatted text, D-259), **one recipient, optional**, and the language. The view is of the pattern "a document" | [§2](../../2-architecture.md#main-paths), path 8; one recipient per message ([C11](../c11-doors-out.md), D-184) |
| 2 | **The content computed at the position of the decision**, rendered into a file, its fingerprint computed; **a fact of result attaches the file — the legal copy**. Its format in [§5](../../5-technology.md) | §2, path 8 (D-249, D-252) |
| 3 | **Produced again** from the action's parts: the same content exactly; the pixels not promised | §2 (D-249) |
| 4 | **A preview by a person before issuing**, through the path "show a page"; an issue by a reaction has none | §2, path 8, step 1 |
| 5 | **A reaction may issue** — a monthly invoice —, its recipient from a property, as an outgoing mapping's | [C11](../c11-doors-out.md); D-184 |
| 6 | **Personal values leaving to an outside recipient written in the record of releases** | §2 (D-228); D-179 |
| 7 | **Citations and the logo frozen in the file** | D-262, point 4; D-270, point 9 |
| 8 | **Sending the file stays outside v1**: downloaded and sent by hand. **The recipient is still recorded**, since that is the reader meant | [§1](../../1-scope.md#documents) |

**Who the reader is** — *D-273, decided by Fareza:* **the recipient, as for a message out** ([C11](../c11-doors-out.md); D-184, D-186). With no recipient — an internal report — **the issuer**; a reaction with no recipient — **its responsible person**. **A part closed to the reader: the document is not issued**, and the issuer is told which parts — never their values. **The issuer's preview** shows what the issuer may see, the rest locked.

- **So:** what leaves is guarded by the read rules of **the one it goes to**. A letter to a customer holds only what that customer may see.
- **A consequence** (D-262): **a clause of a private module cited in a letter must be opened to the recipient by a read rule** — the policy wording to its holders —, or the letter is refused, naming the clause.
- *Not chosen:* always the issuer — simpler, but the issuer's rights would decide what an outsider receives, and the read gate would no longer guard what leaves; the issuer and the recipient both — the strictest, but a clerk could not issue a patient their own lab result the clerk may not see, which is lawful work.

**Checked against the cases:**

| Case | Result |
|---|---|
| A letter refusing a claim, citing clause 4.2 of a private policy wording | ✓ Issued once the clause is opened to holders; otherwise refused, naming the clause |
| A monthly invoice issued by a reaction | ✓ The customer the reader; personal values in the record of releases |
| A monthly report with commentary, internal | ✓ The issuer the reader |
| An administrator issues a lab result to a patient | ✓ Issued; the values locked in the administrator's preview |
| A letter holding "margin" by mistake | ✓ Refused — margin closed to the customer |
