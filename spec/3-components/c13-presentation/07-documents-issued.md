# C13 — Presentation: evidence and documents issued

Part G of the [discussion plan](README.md#discussion-plan), in three steps (agreed 8 Dec 2026): **G1** the action "issue" and who its reader is; **G2** evidence — a pointer to a place in a file, a document's text searchable, the path from a document to facts; **G3** erasing a person within a document issued, and discussion as facts. **Done** (D-272 – D-278).

## Specification

### The action "issue" and its reader

*(D-272, D-273)* Root question: **what is recorded when a document is issued, and as whom is its content read?**

**What follows** — *D-272, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **A kind of action "issue" in the base module Documents.** Its parts: the view — its version the one in the module set at the decision —, its parameters, the position (*T*, *R*), **the fields of prose by the names the view gives them** (formatted text, D-259) — *D-291:* one part, its names checked against the view's fields of prose; *D-298:* **recorded as facts of the document issued**, values of its property "prose", formatted and marked personal — so within the reach of erasure, **one recipient, optional**, and the language. The view is of the pattern "a document" | [§2](../../2-architecture.md#main-paths), path 8; one recipient per message ([C11](../c11-doors-out.md), D-184) |
| 2 | **The content computed at the position of the decision**, rendered into a file, its fingerprint computed; **a fact of result attaches the file — the legal copy**. Its format in [§5](../../5-technology.md#specification) — *D-302:* PDF/A, made by Typst on the server, a second renderer of the pattern "a document" | §2, path 8 (D-249, D-252) |
| 3 | **Produced again** from the action's parts ([its doors](01-concept.md#its-doors), door 3): the same content exactly; the pixels not promised. *D-309:* unless a fault of the system was fixed since (D-234), which is shown; the renderer's version recorded with the fact of result; the file PDF/A-2b ([§5](../../5-technology.md#closing-of-the-technology-section)). *D-291:* **a correction is a new issue**; the one before stays as issued, the kernel only adding; the document's page lists every issue | §2 (D-249) |
| 4 | **A preview by a person before issuing**, through the path "show a page" ([its doors](01-concept.md#its-doors), door 1); an issue by a reaction has none | §2, path 8, step 1 |
| 5 | **A reaction may issue** — a monthly invoice —, its recipient from a property, as an outgoing mapping's | [C11](../c11-doors-out.md); D-184 |
| 6 | **Personal values leaving to an outside recipient written in the record of releases** | §2 (D-228); D-179 |
| 7 | **Citations and the logo frozen in the file** — *D-291:* and the marks "translation" and "translation behind" in force at issue | D-262, point 4; D-270, point 9 |
| 8 | **Sending the file stays outside v1**: downloaded and sent by hand. **The recipient is still recorded**, since that is the reader meant. *D-298:* the person who downloads it to send must be allowed to read the document | [§1](../../1-scope.md#documents) |

**How an issue is carried out** — *D-354:* **as the doors out deliver a decision to send.** Presentation reads the decisions to issue recorded, and those with no result, through the evaluator's door 13; asks the read gate's door 12 for the content ([C12](../c12-read-gate.md#its-doors)); renders; stores the file through the kernel's door 7; and submits the fact of result through the write gate — door 2 of [its doors](01-concept.md#its-doors).

**Who the reader is** — *D-273, decided by Fareza:* **the recipient, as for a message out** ([C11](../c11-doors-out.md); D-184, D-186). With no recipient — an internal report — **the issuer**; a reaction with no recipient — **its responsible person**. **A part closed to the reader: the document is not issued**, and the issuer is told which parts — never their values. **The issuer's preview** shows what the issuer may see, the rest locked.

- **So:** what leaves is guarded by the read rules of **the one it goes to**. A letter to a customer holds only what that customer may see.
- **A consequence** (D-262): **a clause of a private module cited in a letter must be opened to the recipient by a read rule** — the policy wording to its holders —, or the letter is refused, naming the clause. *D-298:* the opening is a read rule over the meta view whose condition relates the reader to the wording — "the reader holds a policy on this wording" ([C2 read rules](../c2-model-store/09-read-rules.md#read-rules), point 7).
- *D-291, corrected by D-298:* **the decision "issue" stays recorded, and its result is "not issued"**, naming the parts closed, never their values (D-279) — as a message out not sent ([§2](../../2-architecture.md#main-paths), path 8; [C11](../c11-doors-out.md)).
- *D-291:* **the fields of prose reach readers only through the document issued**, whose text and file are marked personal (D-275, D-277).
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
| 1 | **The entity "document" in the base module Documents:** its kind, what it belongs to, its date, its issuer, its file, **its text**, its language. **A document issued is a document too** — its origin "issued"; *D-298:* it belongs to the subject of its view, the invoice it shows —, so that a letter sent is found the same way | D-34: the document entity; finding I of the [documents exploration](../../../explore/documents.md); [C6](../c6-doors-in.md): documents reached through a named reading over Documents |
| 2 | **A pointer to a place: an optional part of every fact** — *D-290:* **the document and one place**, not the file itself. **The write gate checks that the document exists and is open to the actor**, and the place's form; that check opened in part H — *D-279*. *Until D-290:* one attachment of its action — but a scan is attached to the action that recorded its document, never to the proposal or the approval | [§2](../../2-architecture.md#widening-to-come): the write gate widened |
| 3 | **The path from a document to facts, named, with no new mechanism:** uploaded → the document recorded → an agent proposes facts, each pointing to its place → a person approves as is, or records corrected facts themselves, the pointers kept. *D-291:* five facts may be one action, or five proposals confirmed as one list (D-280); **an agent reads a document's text and file only within a workflow whose "may see" names them**, both being personal (D-180). **Every fact shows "from: page 3 of invoice X"**, and the file opens at that place — the viewer of files is part J — *D-282* | D-21: approval by a proposal; D-248 |
| 4 | **A document's text given by an agent or the uploader**, no OCR in the core; searched by the search that exists (D-122). **The one limit of size for text must fit a document's text** — in the list of [§6](../../6-implementation.md#notes) | D-248; D-122; D-259 |
| 5 | **Reading the file follows the read rules of the facts that refer to it** — *D-290:* the document's own, its file marked personal (D-277); a pointer opens nothing more | D-34 |
| 6 | **A document changing roles:** a contract drafted inside and issued, then signed and uploaded again — **a new file and a new document**, referring to the one issued as "signed copy of" | Finding I |

**The kinds of place** — *D-275, decided by Fareza:* **a closed list — a page, or an area on a page**, the area in fractions of the page's width and height, so that it does not depend on resolution. **No place means the whole file.** A file with no pages — a spreadsheet, audio — is pointed to only as a whole in v1. **No text of the file is copied into a pointer.** The list may grow later — a quotation, say —; a kind once used is never removed. *Not chosen:* a quotation of the text — readable without opening the file, but copying content, often personal, into every pointer, so that redaction would have to reach pointers too; positions of characters in the document's text — precise, but broken when the text is extracted again by another tool, and not checkable by a person.

**A document's text marked personal** — *D-275, decided by Fareza:* **always.** Closed unless opened by a read rule — an organisation opens it per kind of document —; within the reach of erasing a person (G3). It follows v1's rule: marked "yes" when its owner may be a person (CF-21). *Not chosen:* the organisation choosing per kind — more flexible, but open by default and easily forgotten.

**What a pointer names** — *D-290, decided by Fareza after the [blind paper test](../../../appendix/presentation-blind-test.md):* **the document entity, not its file**, with its place. The write gate checks that the document exists and is open to the actor; the file is reached only through the document and its read rules. *Why:* it points through meaning, as the rest of the system does; whoever approves need not attach the file again; the rule "only the one who uploads attaches" stays. *Not chosen:* letting an approving action attach a file already in the store — it would loosen that rule.

**Checked against the cases:**

| Case | Result |
|---|---|
| A supplier's scanned invoice; an agent proposes five facts | ✓ Each points to an area of page 1; a person approves |
| A lab result in PDF; the agent misreads one value | ✓ The person records the corrected fact; its pointer kept |
| "Supplier X's invoices of 2026 that mention 'express delivery'" | ✓ Found in the documents' text, by those who may read it |
| A contract issued, signed, uploaded again | ✓ Two documents, one referring to the other |
| A supplier's price list as a spreadsheet | ✓ Pointed to only as a whole file in v1 |

### Erasing within a document issued, and discussion as facts

*(D-276, D-277)* Root question: **what happens to a document issued when a person asks to be erased, and how is a discussion kept with no new mechanism?**

**A fact of the standard:** it has **no top concept** — "a concept without a parent stands at the top; the form does not provide one top concept for all entities" (`form/04` §2.4) —, and a reference names its concept (VALUE-16). So "a comment on any entity" cannot be written in the standard's forms.

**What follows** — *D-276, decided by Claude:*

| # | Decision | From |
|---|---|---|
| 1 | **The text of a document issued** is marked personal (D-275), so within the reach of erasure as any personal value | D-275 |
| 2 | **What stays at erasure:** the frame of the fact and **the file's fingerprint** — proof that a document was issued | Redaction keeps the frame (D-55) |
| 3 | **Produced again after an erasure:** a value redacted shows marked "redacted" | v1 reads "redacted" at every *R* (CF-53) |
| 4 | **A duty of law to keep** — a tax invoice for ten years — is content per kind of document, through the hold that exists ([§4](../../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about), D-228). *D-291:* a hold on the document's file and text, its formula giving, for a kind not held, the document's own date — a hold already ended —, so that "not computable means held" never holds the other kinds | D-228 |
| 5 | **The recipients of a document** shown from the record of releases ([C12](../c12-read-gate.md#its-doors), door 14), so that they can be told — *D-355:* read from stage 7 | D-228, point 4; D-355 |
| 6 | **Approved minutes are a document issued**; their decisions and follow-ups facts; private drafts after v1 | Case 4 of the [documents exploration](../../../explore/documents.md) |
| 7 | **The text of a discussion** formatted, marked personal, never removed whole | D-259, D-275; the kernel only adds |

**Erasing within a document issued** — *D-277, decided by Fareza:* **within reach.** A document issued **whose recipient is the person, or whose subject refers to them**, enters the reach of "erase a person" — grouped by the property through which it refers, chosen by the confirming person, as every group is ([§4](../../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)). **The file's content is destroyed; its fingerprint and frame stay.** So **a document's file is marked personal, as its text** (D-275). **A hold for a duty of law blocks it while in force.** The person's name written freely in the prose of others stays **a limit stated openly** (D-228). *Not chosen:* the legal copy always whole — simpler, but personal data kept in files for ever after any duty of law has ended.

**A comment on any entity** — *D-277, decided by Fareza:* **no new mechanism.** The Studio has a pattern **"add a discussion to this concept"**: it makes a concept of comment that refers to the concept, with read rules following the concept's own. **Comments then show by themselves as a related list in the detail page** of the generated base (D-266). A discussion of a module in Community OS uses a module of Community OS's own. *Why:* [§1](../../1-scope.md#documents) promises discussion as facts with no new mechanism; the read rules stay ordinary. *Not chosen:* a base module "Discussion" with a reference to any entity — one panel on every detail page, but **an extension of the standard's forms** (no top concept) and read rules over an entity whose concept is unknown.

**Checked against the cases:**

| Case | Result |
|---|---|
| A former customer asks to be erased; three letters were sent to them | ✓ The files' content destroyed, their fingerprints kept |
| That person's tax invoices, kept ten years by law | ✓ Held; the page shows what is held, until when, and why |
| A claims team wants to discuss each claim | ✓ The Studio's pattern on Claim; comments in each claim's detail |
| A discussion of a tax module in Community OS | ✓ Community OS's own module |
| The minutes of a board meeting | ✓ Decisions as facts; the approved minutes a document issued |

**Work and communication beyond v1** — *D-278, decided by Fareza:* communication between people inside — chat, sending documents, notifications, a forum —, a space of work alone or in groups — documents, spreadsheets, reports —, and Uniti's own agent runtime **stay outside v1** ([§1](../../1-scope.md#out-of-scope)); **their shape is sketched at the closing of C13**, so that v1 does not block them. The analysis is kept in the topic [work and communication](../../../explore/work-and-communication.md) — not a decision.

**The consistency check of part G** (8 Dec 2026): every place naming the action "issue", its reader, evidence, a pointer to a place, a document's text, erasure, and discussion read again — §1, §2, §4, §6, C2's base modules, C11, C14, and this folder. **Found and fixed:** the concept's table of the four roles still said the write gate was widened "in part G" — its check is part H's; part H's row lacked the check of a pointer's file. **No conflict found** with D-34, D-55, D-184, D-186, D-228, D-248, or VALUE-16.

**Part G is done** (D-272 – D-278).
