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

### Evidence

*(D-274, D-275)* Root question: **how does a document from outside — a scanned invoice, a lab result, a signed contract — become facts that can be traced to their place in the file?**

**What follows** — *D-274, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **The entity "document" in the base module Documents:** its kind, what it belongs to, its date, its issuer, its file, **its text**, its language. **A document issued is a document too** — its origin "issued" —, so that a letter sent is found the same way | D-34: the document entity; finding I of the [documents exploration](../../../explore/documents.md); [C6](../c6-doors-in.md): documents reached through a named reading over Documents |
| 2 | **A pointer to a place: an optional part of every fact** — one attachment of its action and one place. **The write gate checks that the file is an attachment of that action**; that check opened in part H | [§2](../../2-architecture.md#widening-to-come): the write gate widened |
| 3 | **The path from a document to facts, named, with no new mechanism:** uploaded → the document recorded → an agent proposes facts, each pointing to its place → a person approves as is, or records corrected facts themselves, the pointers kept. **Every fact shows "from: page 3 of invoice X"**, and the file opens at that place — the viewer of files is part J | D-21: approval by a proposal; D-248 |
| 4 | **A document's text given by an agent or the uploader**, no OCR in the core; searched by the search that exists (D-122). **The one limit of size for text must fit a document's text** — in the list of [§6](../../6-implementation.md#notes) | D-248; D-122; D-259 |
| 5 | **Reading the file follows the read rules of the facts that refer to it**; a pointer opens nothing more | D-34 |
| 6 | **A document changing roles:** a contract drafted inside and issued, then signed and uploaded again — **a new file and a new document**, referring to the one issued as "signed copy of" | Finding I |

**The kinds of place** — *D-275, decided by Fareza:* **a closed list — a page, or an area on a page**, the area in fractions of the page's width and height, so that it does not depend on resolution. **No place means the whole file.** A file with no pages — a spreadsheet, audio — is pointed to only as a whole in v1. **No text of the file is copied into a pointer.** The list may grow later — a quotation, say —; a kind once used is never removed. *Not chosen:* a quotation of the text — readable without opening the file, but copying content, often personal, into every pointer, so that redaction would have to reach pointers too; positions of characters in the document's text — precise, but broken when the text is extracted again by another tool, and not checkable by a person.

**A document's text marked personal** — *D-275, decided by Fareza:* **always.** Closed unless opened by a read rule — an organisation opens it per kind of document —; within the reach of erasing a person (G3). It follows v1's rule: marked "yes" when its owner may be a person (CF-21). *Not chosen:* the organisation choosing per kind — more flexible, but open by default and easily forgotten.

**Checked against the cases:**

| Case | Result |
|---|---|
| A supplier's scanned invoice; an agent proposes five facts | ✓ Each points to an area of page 1; a person approves |
| A lab result in PDF; the agent misreads one value | ✓ The person records the corrected fact; its pointer kept |
| "Supplier X's invoices of 2026 that mention 'express delivery'" | ✓ Found in the documents' text, by those who may read it |
| A contract issued, signed, uploaded again | ✓ Two documents, one referring to the other |
| A supplier's price list as a spreadsheet | ✓ Pointed to only as a whole file in v1 |
