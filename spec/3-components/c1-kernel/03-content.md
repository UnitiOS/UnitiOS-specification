# C1 — Kernel: Content

*In short:* the parts of an action and of a fact and who fills each in, the six fact kinds and seven value types checked twice, entities, the one question the kernel answers — which facts hold at two times — and how the kernel names the model without reading it.

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Action and fact

*(D-43)* **The writer states only *what* is claimed.** Everything about *when it was recorded, by whom, with which version, and at which place in the order* is filled in by the system. This keeps FACT-15 (the actor never fills in the recorded time) and I-S3 (the actor comes from the login).

**An action**

| Part | From | Filled in by |
|---|---|---|
| Action identifier | System | C4 write gate |
| **Order number** | System | C4, when the action takes its place in the order |
| **Recorded time** | Standard, required (FACT-15, FACT-19) | C4; never earlier than the action before it |
| **Actor** | Standard, required | C7 identity, from the login |
| On behalf of | System (D-26) | C7 |
| **Approver** | Standard, required when the actor is not responsible alone (FACT-20) | The writer names it; C4 checks it |
| Reference to the proof of approval | System (D-21) | C4 |
| **Source** | Standard, required | The writer or the door |
| Action name | Standard, should (FACT-22) | The writer |
| **Reason** | Standard, required for correction, retraction, redaction (FACT-21) | The writer |
| Confidence level, basis of authority | Standard, may | The writer |
| Agent task | System (D-26) | The door, from the one-time permission |
| Request key | System (D-28) | The writer or the door |
| Kind of action | System (D-71) — the address of its declaration in the graph, an opaque label to the kernel | The writer or the door; C4 checks the action fits it |
| Attachments | System (D-34) | The writer; C4 checks them |

**A fact**

| Part | Filled in by |
|---|---|
| Fact identifier | C4 |
| Subject (entity) | The writer |
| Property (address) | The writer |
| Value — **kept apart from the frame of the fact** (D-42) | The writer |
| Valid time — a date or an instant (VALUE-9) | The writer |
| Fact kind — one of six (FACT-8) | The writer |
| Target — the old fact it touches (FACT-9) | The writer |
| Pointer to a place — optional; the system's (D-274, D-290): a document and a place on it | The writer; C4 checks it ([C13](../c13-presentation/07-documents-issued.md#evidence)) |
| Version used | C4, from the installation in force at the action's place in the order (D-46) |
| Action | C4 |

- **The system's additions are parts of the action, not facts about it.** On behalf of, the reference to the proof of approval, the agent task, the request key, and the attachments are provenance, not claims about the world, and C4 needs them while checking. *Cost:* a system that follows only the standard may not read them after an export. The standard has no form for facts about facts yet (`form/01` §8, question 3). Candidate for the standard: CF-10.
- **New entity identifiers** may be made by the writer (random, so that sending again gives the same identifier and a writer may work offline) or by the door, which turns temporary names such as "c1" into identifiers. C4 checks that the identifier of a new entity has never been used (FACT-5).
- **Order number and recorded time are both kept, both given by C4.** The standard allows actions with the same recorded time but needs a definite order; the order number gives it. A higher number never has an earlier time. *D-364:* the first action of a kernel takes order number 1.
- **An example kernel accepts recorded times stated by its module's examples**, as the conformance examples do; main and test kernels never do (D-40, FACT-15). It also accepts the **actor** and the **approver** as an example states them, with no proof of approval, so that the standard's examples pass (D-88). Its starting facts are loaded unchecked (PROOF-30), and FACT-19 – FACT-21 are checked only for examples in the system's structured form (D-99). They are loaded at its birth as **one action per recorded time, in the order of their recorded times**, so that the order never goes back (D-108). The actor is only a name there — no approver is required by kind of actor, and no fence of agents applies (D-95; conformance 13).
- **The organisation's default time zone** (VALUE-10) is recorded in the birth action (D-41) — *D-364:* and written into the kernel's register, so that the kernel reads it without the model ([relation to the model](#relation-to-the-model)).

### Fact kinds, values, and entities

*(D-44)*

**Fact kinds.** The six kinds of the standard (`form/01` §2.3): statement, replacement (the world changed), ending, correction (the record was wrong), retraction, and redaction (minimal in v1, D-55). Checking their rules is split, as a **double guard**:

| | C4 write gate | C1 kernel |
|---|---|---|
| Checks | **Every** rule of form, including those that need the model (FACT-14 on properties with one value, FACT-23 on personal data) | Again, only the rules that keep the record whole and need no model: only ever added (FACT-3); the target exists, was recorded earlier, and has the same subject and property (FACT-9); a value is present exactly when the kind needs one (FACT-2) |
| On failure | The action is **rejected and recorded** with the rule that rejected it | An **error**: the gate has a bug. Never recorded as a rejection |

**Values.** The seven value types of the standard (`form/03` §2.1): text (with an optional language code), number (exact, with an optional unit), yes/no, date, instant (always with a time zone), choice (the address of a choice), reference (the identifier of an entity).

- C1 checks that a value is **well formed**: a number is an exact decimal, an instant has a time zone, a reference has the form of an identifier, a choice has the form of an address.
- C4 checks that a value **fits its property**, which needs the model: the value type (VALUE-2), the quantity and unit (VALUE-5), the direction (VALUE-18), the choice list (VALUE-14), the concept referred to (VALUE-16; checked with the structure, at the write gate's stage 4, D-99).
- **Numbers are kept as exact decimals** (VALUE-4). C3 also computes with exact decimals.

**Entities.**

- An identifier is random, unique in the whole world, permanent, and meaningless (FACT-5). Codes such as a customer number are properties (FACT-6).
- *D-369:* **Identifiers are written as UUID version 4** — 128 random bits. Version 4, since an identifier carries no time (FACT-5: meaningless). **A file's fingerprint is SHA-256**, as a module's fingerprint is ([the format](../c2-model-store/12-module-text-format.md#one-writing-and-the-fingerprint)). Both are seen from outside; both may change until the format of the data is frozen (D-317).
- **An entity exists from its type fact on** (FACT-7). C4 makes sure the first action of every new entity carries its type fact.
- **The kernel enforces no uniqueness except its own identifiers** — *D-370:* those of actions, facts, and entities (FACT-5), and the order numbers; a request key is unique per actor, through the kernel's index (D-97). "An invoice number may not repeat" is a rule of a module, checked by C4; otherwise the kernel would start to understand the business.
- **A hole: correcting a type.** A type is a fact and can be corrected, but the standard does not say what happens to facts whose properties apply only to the old type. Safe rule for v1: a correction of a type is accepted only if it leaves no fact whose property does not apply to the new type; such facts must be retracted in the same action. Checked by C4. Candidate for the standard: CF-11. The check also covers **references from other entities** (D-56) — a correction is accepted only if no fact of another entity refers to this one through a property that requires the old type, unless that fact is retracted or corrected in the same action. C4 finds them through door 10. **Retracting a type** (D-96) is accepted only if no reference to the entity and no other fact of it stays in force ([C4](../c4-write-gate.md#special-actions)).

### Reading at two times

*(D-45)* The kernel answers one question by the standard's steps (FACT-17, `form/01` §2.5): **which facts hold for property *P* of entity *S*, at valid time *T*, as known at *R*?** It returns the facts in force **with their provenance**, so that C3 can build the trace of a computed value (CALC-44). It never computes.

| Choice | Rule |
|---|---|
| "The one recorded last" (step 3, same valid time) | Decided by the **order number**, never by the recorded time, which two actions may share |
| *R* | A time (for people and auditors) or an **order number** (exact, for projections and for following changes, C3, D-109) |
| *T* | A date or an instant. A date read at an instant starts at the beginning of that day in the organisation's default time zone (VALUE-10) — *D-364:* read from the kernel's register |
| One value or many | From the kernel's register (D-46) |
| Redaction | Minimal redaction is in v1 (D-55): a redacted value is returned as "redacted" while its fact stays in force (step 4) — *D-231:* **at every *R***, also one before the redaction (FACT-25 first; [§4](../../4-cross-cutting.md#closing-of-part-c)) |

- **A hole: retracting a correction.** By the steps as written, if a correction is retracted, both the correction and its target are discarded, and no value is left; there is no conformance example for it. v1 follows the text; C4 **warns** a writer who retracts a correction and points to the right way (a new correction with the right value, or a new statement, as FACT-13 does for retractions). Candidate for the standard: CF-12. *(D-76)* A correction carries two claims — "the target was wrong" and "the value is this" — and the text withdraws only the second. Three readings were weighed: (A) the text as it is, no value left; (B) the target comes back to life — rejected: no one states the value again, which weakens testimony, makes reading recursive, and changes a defined result; (C) forbidding it, as FACT-13 does for retractions — rejected for now: a rejection the standard does not have. Value stores (Datomic, XTDB, event sourcing) also require an explicit restatement; accounting seems to revive, but its entries are differences, not values. **Kept: reading A** (D-74, keep). **The right way made the easy way:** a kind of action in the base modules, **"restore the previous value"**, records a correction of the correction with the earlier value filled in and a reason required (D-71); since agents act only through kinds of action, they take the right way. C4's **warning** on a raw retraction stays. Risk stated openly: for a **required** property the check per action rejects the retraction (the time of its target is touched, `form/04` §2.7); for an optional one the value disappears, with the warning. **Not a blocker:** no wrong result is silently accepted, and a clear right way exists; the issue is the clarity of the text.
- **A hole: the time zone.** The standard does not say how old facts are read if the default time zone changes, and one zone per organisation is coarse for organisations across zones (Indonesia has three). In v1 **the time zone is set at birth and may be corrected only while no fact has a date as its valid time** (D-54); after that it cannot change; organisations that need exact hours across zones use instants with their own zone. Candidate for the standard: CF-13.
- **Tests beyond the standard.** The kernel must pass every conformance example on reading facts (`conformance/19-reading-facts.md`, `22-fact-form.md`) **and our own cases** for what they do not cover: a correction of a correction; a retraction of a correction; a replacement of a fact that was corrected; two actions with the same recorded time; reading at a date a fact valid from an instant, and the reverse. Where our result differs from the reference calculator, it is not taken for granted to be our mistake: it may be a hole in the standard, recorded as a finding.

### Relation to the model

*(D-46)*

- **The kernel names the model but never reads it.** Property addresses, versions used, choice addresses, and the concept address of a type fact are **opaque labels** to the kernel: stored and compared as they are, never opened. Checking against the model is C4's.
- **A register of the number of values** (one or many) per property address is kept inside the kernel. It is **written by the installation path** (C10) when a module version is installed, for every property address it brings, and never changes, because changing the number of values requires a new address (`form/04` §2.9). The asker of reading at two times (D-45) does not bring it, so it cannot bring it wrongly. It passes the test of D-37: the same for every organisation, and structure, not business meaning.
- *D-364:* **The default time zone is kept in the same register**, by the same pattern, so that "a date read at an instant" (D-45) needs no model. It is written through door 9: **at birth, by C10** — for a main kernel the zone given at founding (D-41), for an example kernel the example's `zone` ([C2](../c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)) — and **at its correction, by C4**, when it records the correction action of System, allowed only while no fact has a date as its valid time (D-41, D-54). Door 13 answers it.
- **Version used** is filled in by C4 from the installation in force at the action's place in the order (D-23), so actions before a cut get the old version and those after it the new one.
- **Installations are ordinary facts** in the main kernel: about the organisation itself, with a property such as "application installed", read at two times like any other fact. *D-364:* in an example kernel, which has no organisation (D-99), they are about **an entity standing for the kernel**, made by the bare birth for that alone and holding nothing else.
- **Base modules.** The mechanisms rest on a small set of base modules, owned in Community OS (by an owner account of their own, D-84). The configuration layer also holds mandatory quality rules, the meta vocabulary, and two modules of the standard (units and parties), and System holds the organisation's own concept, agents, outside systems, tasks, and four generic kinds of action, "correct a value" and "retract a value" among them (D-85, D-159); beside them "merge entities" (D-96) — see [C2](../c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package):

| Base module | Holds | Used by |
|---|---|---|
| System | The organisation, its founder, its time zone, the system entity (D-94), installations | Birth (D-54), C10 |
| Permissions | Roles, who may install, who may draft, freeze, and publish the organisation's own modules (D-164, D-168), who may add facts directly (D-196), recovery contacts; the constraint **"there is always at least one administrator"** (D-54) | C4, birth |
| Approvals and proposals | Approval at once, later, and in advance (D-21) | C4 |
| Documents | The meaning of files and attachments (D-34) | C4, navigating the archive |

  These form the **configuration layer of the birth package** (D-54), the layer the mechanisms depend on; it cannot be uninstalled and may only grow (D-84). The **birth action installs the birth package**, with the founder as actor — planned by C10 as every installation, recorded by C4 (D-163) — so the properties for the founder and the time zone exist from the first action. Later versions follow the module lifecycle. Mechanism code depends on the **addresses** of these modules, which never disappear and never change meaning (CHANGE-6, CHANGE-7).
- **Which module set computes a question about a past time** is not the kernel's: it belongs to C3 and C10 — the set installed as known at *R* (D-101; [C3](../c3-evaluator.md#the-questions-that-can-be-asked); CF-05, CF-08).

### Example: one day in Nusantara

**29 Oct, 09:00.** Rina records receiving 50 bottles of liquid soap in Surabaya. C4 asks the kernel to add one action:

| Action | Order no. | Recorded | Actor | Source | Name |
|---|---|---|---|---|---|
| A1 | 1201 | 29 Oct 09:00:03 | Rina | typed in | receive goods |

| Fact | Subject | Property | Value | Valid | Kind | Target | Version |
|---|---|---|---|---|---|---|---|
| f1 | receipt G1 | type | Receipt | 29 Oct | statement | — | receiving v3 |
| f2 | G1 | item | → liquid soap 1L | 29 Oct | statement | — | receiving v3 |
| f3 | G1 | warehouse | → Surabaya | 29 Oct | statement | — | receiving v3 |
| f4 | G1 | quantity | 50 bottles | 29 Oct | statement | — | receiving v3 |

**09:05.** A manager asks for the stock. C3 asks the kernel which facts hold; the kernel returns them, f4 among them; C3 adds them up. The kernel does not know what stock is.

**30 Oct, 08:15.** Only 40 bottles came. Action A2 (order no. 1307, reason "miscount") adds f5: G1, quantity, 40 bottles, valid 29 Oct, **correction** of f4.

| Question | Holds | Answer |
|---|---|---|
| Received on 29 Oct, as known on 29 Oct at 10:00 | f4 | 50 |
| Received on 29 Oct, as known now | f5 | 40, with who corrected it, when, and why |
