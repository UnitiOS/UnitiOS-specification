# C1 — Kernel

*Component file, started 28 Oct 2026. The kernel's place in the system: [§2 Components](../2-architecture.md#components) (D-20). Its paths: [§2 Main paths](../2-architecture.md#main-paths) (D-30).*

## Specification

### Definition and purpose

*(D-32)* **The kernel is the record of an organisation's testimony.** It keeps every claim about the world that someone has stated — a person, an agent, or an outside system — with who stated it, from when it holds, when it became known, and on what basis. A claim is never changed or deleted, so it can serve as evidence. **The kernel provides mechanism, not policy:** it knows the form of a claim, not its meaning.

Purpose:

1. **Keep evidence, not only outcomes** — the context and reasons that ordinary systems throw away. This is what sets Uniti apart.
2. **Separate truth from calculation** — definitions can change without rewriting data.
3. **One form for every module** — modules from many authors combine.
4. **Safe ground for AI** — AI may help manage meaning, but never owns a number or the history; every number can be computed again without AI.

From the first kernel design (`../../../archived/06-SPEK-KERNEL.md` §1–2), confirmed against the standard and the system design on 28 Oct 2026.

### What may enter

*(D-33)* Three test questions, each with its own job:

| Question | Decides |
|---|---|
| 1. Can someone say "that is not true", so that a correction must be recorded? | Whether it is **testimony** |
| 2. Does it matter **who** stated it? | Whether it is **testimony** |
| 3. Is it a continuous stream of automatic measurements, where one value alone rarely means anything? | **Where** it is kept: the kernel's log (no), or a future observation store (yes) |

Only when questions 1 and 2 are both yes is something testimony. Question 1 alone would let in computed values ("the stock is wrong" — but who said 120 does not matter); question 2 alone would let in machine traces (a click by Budi cannot be disputed). Question 3 is not about speed: 1,000 marketplace orders per hour are each meaningful and belong in the log.

| Case | Place |
|---|---|
| Orders, receipts, payments; a temperature written down by a person | Log |
| Proposals, approvals, installations of versions, decisions to send and their results | Log (D-21 – D-23) |
| Stock, balances, statuses | Computed (C3) |
| Clicks, successful logins | Technical logs, not the kernel |
| A rejected action | Rejection records, kept apart from the facts (CALC-43; D-40) |
| A request key | A technical detail attached to its action, not a claim |
| A sensor reading every 10 seconds | A future observation store |

### Files

*(D-34)* A file is not a claim; it is evidence. The claim is about the file ("this scan is invoice 123 from supplier X").

| Layer | What | Where |
|---|---|---|
| Mechanism | An action may carry a **list of attachments**, each named by its fingerprint (hash), as evidence. The **write gate** checks that every attachment exists. The kernel keeps the files' contents in its **attachment store**, flat and labelled only by fingerprint, so a file can never change: a changed file is a new file | C4, C1 |
| Meaning | The document entity: its kind (invoice scan, contract, photo), what it belongs to, its date, its issuer, how long it is kept, who may read it. Ordinary facts in a **shared base module for documents**; no new value type is needed (the standard's list of value types is closed, `form/03` §2.1) | Graph |

- A file uploaded but never named by an action has never been testimony. The kernel removes such **orphan files** after a waiting time, so that an action on its way is not hit.
- Reading a file follows the read rules of the facts that refer to it (D-25).
- The physical store never follows the model. The archive takes **the structure of the modules' meaning**, and people and agents navigate it that way; when a module changes its structure, no file moves. Navigating by meaning belongs to C6, C3, and C12.
- Redacting the contents of files attached to personal data is in v1 (D-55, which answered Q-24); how long file contents are kept comes later as modules and procedures.
- Candidate for the standard: attachments as evidence on an action (CF-09).

### Conversations with agents

*(D-35)* The outcome of a conversation — the facts recorded and their **reason** — must be in the kernel. The conversation itself may be attached as evidence to the action it led to (D-34); it is not required. The kernel keeps only what an agent sends; it cannot make an agent hand over its conversation. Conversations while building a module belong to the module lifecycle (C10), not the kernel.

### Machine data

*(D-36)* Not in v1. Machine data is testimony at machine pace (the standard allows a device as source, `form/01` §2.4). When it is needed, an **observation store** is added as part of the kernel's family, with lighter guarantees and the same entity identifiers as its link, as in the first design (`../../../archived/07-LAPISAN-DAN-BI.md` §3). I-B1 (content only in the graph and the kernel) stays true, because that store is part of the kernel.

### A small kernel

*(D-37)* The kernel holds only mechanism that is the same for every organisation and free of meaning.

| Inside the kernel | Outside the kernel |
|---|---|
| The log: actions and facts, only ever added | The current state and every projection → C3 |
| The attachment store (D-34) | Judging business rules, proof of approval, checking attachments → C4 |
| Reading at two times by the standard's steps: **which facts hold** | What a change affects → C9 |
| Order numbers, and the stream of changes by order number | Who may read what → C12 |
| Rejection records, kept apart from the facts; the kind of the kernel (D-40, which replaced the areas first listed here) | Definitions and meaning → graph |

- The kernel answers *which facts hold* for a property of an entity at *T* as known at *R*. The evaluator answers *what it means and what the result is*.
- The kernel checks only the general shape of a fact (an entity, a property, a value of one of the standard's value types, a fact kind, an action). The write gate checks it against the model.
- **Test for every future addition:** is it mechanism that is the same for every organisation and free of meaning? Yes → it may be in the kernel. No → it belongs elsewhere. An index on valid time passes; a status column or a column for one customer never does.

### What one organisation is

*(D-38)*

- **An organisation is defined by Community OS, not by law.** One organisation is **one organisation account** registered on the MVP and Community OS, and **one account has one main kernel**. Legal entities, branches, and subsidiaries inside it are ordinary data in modules.
- **How many accounts a group opens** follows one criterion: a kernel is **one area of shared testimony** — parties that share master data, run the same processes (the same module versions, CHANGE-16), and stand under one data owner. A group run as one → one account; companies run apart → separate accounts, linked through doors.
- **Community OS sees only the organisation account** — never the people, logins, or entities inside the organisation. Two levels of identity stay apart (D-17).
- **The kernel never depends on Community OS while it runs.** The account is needed for birth, for the name, and for working with the community (downloading modules, contributing); everyday recording and reading never wait for Community OS. This holds for kernels run on an organisation's own servers too: one registration, then no connection needed.
- **Consolidation across kernels goes only through doors**: each kernel is read through its API at the same *T* and *R*. The kernel offers no direct reading across kernels (answers Q-18).
- **Splitting a kernel is not in v1**; this is explained when an organisation joins. Merging uses the migration procedure (D-29).

### Kinds of kernel

*(D-40)* Agreed by Fareza as mature enough to go on; it may be refined.

- **One mechanism, four kinds of kernel.** Every kernel has the same log, the same reading at two times, the same order numbers, and **its own rejection records**, kept apart from its facts (CALC-43). The "areas" of D-37 are replaced by kinds of kernel.

| Kind | Content | Based on | Outgoing effects | May be discarded |
|---|---|---|---|---|
| **Main** | Real testimony | — | Real | **Never** (see Life cycle for the end of a whole organisation) |
| **Test** | Test data | Empty, or example data. No copy of real data in v1 | Only to test destinations | Yes |
| **Scenario** | Assumptions | A **layer on the main kernel** at one *R*; the base stays at that *R* | None | Yes |
| **Example** | A module's example data | Empty | None | Yes — rebuilt from the module, like a projection |

- **The kind is mechanism:** set by the system when a kernel is born and **never changed**, because the difference between real and not real is a safety guarantee (PROOF-8). **Modules decide the use:** which application is installed in which kernel, how scenarios are made, what is computed from them.
- **Only the main kernel holds testimony;** the rule of what may enter (D-33) is about it. The other kinds are not evidence, so a whole test, scenario, or example kernel may be thrown away. Inside them the mechanism is the same (only ever added), so they behave like the real thing.
- **Each kernel has its own installations.** A test kernel can run application version 5 while the main kernel runs version 4 (staging); a scenario can use a draft module on real data (a preview before freezing; CHANGE-4 is read as being about testimony, D-59, so facts with a draft are allowed only in scenario and example kernels, D-57 — see Drafts below).
- **Scenarios** are saved, shared according to read rules, and inherit their creator's read permissions (D-25). Applying a scenario means recording its actions again through the write gate, with approval. A long-lived scenario can serve as a **training space** on real data, since no effect leaves it (answers Q-17).
- **Examples** run wherever the module lifecycle runs (D-24): in Community OS or in an organisation's environment.
- **Drafts:** facts using a draft are allowed **only in scenario and example kernels**, which are not testimony and may be discarded; a scenario holding such facts cannot be applied to the main kernel before the draft is frozen. A test kernel may not, since it must behave exactly like the main kernel (D-57; CF-14).
- **Secrets per kind:** the vault (C7) keeps secrets **per kind of kernel under the same name** — "Stripe key" holds the real key in the main kernel and the test key in a test kernel — so the same modules and mappings run in both, and a test kernel cannot reach a real key by structure. C11 refuses a secret not registered for its kernel's kind (D-57).
- Community OS sees only the main kernel as the organisation (D-38).

### Life cycle

*(D-41)*

| Stage | Rule |
|---|---|
| **Birth** | A main kernel is born when its organisation account is made; a test or example kernel when it is created; **a scenario has no birth action of its own** — it is a layer on the main kernel (D-88). A test kernel installs, by default, the main kernel's current application; an example kernel installs exactly its module's own set (D-88). The **birth action** of a main kernel installs **one frozen version of the birth package** (D-54) — and records the defaults of the settings of the modules installed (D-79, D-88) — and records the organisation itself, its **founder** (the person named when the account was made) **as administrator**, and its default time zone (D-43). From the first action, the normal permission rules apply. Two exceptions hold only for a birth action: its actor may be an entity created in that same action, and its facts use the versions that same action installs. **The time zone may be corrected as long as no fact has a date as its valid time** |
| **Relocation** | Moving a kernel (for example from the cloud to the organisation's own servers) moves **the same log unchanged**; recorded times stay as they were, since the recorder is the same kernel. Not the same as migration (D-29), where facts are recorded again. Relocation is complete only when **the vault of secrets and the map of logins to entities** (C7) move too, or the secrets are entered again knowingly (D-58). Relocation must be **verifiable** (D-58) |
| **Export** | An organisation may take its whole kernel at any time: the log, the attachments, the rejection records, and **copies of every module version used**, without which the facts cannot be read. Needs a person's approval and is itself recorded as a fact. Until the standard has a machine format for exchange, the system's own documented format; *risk:* a conversion later. The approval is recorded first; the export is a **snapshot up to an order number** that includes that approval, while everyday writing goes on. Redacted values go out as redacted; **secrets never leave**; by default only the main kernel, test and scenario kernels on request. An export is data leaving the system, so it is a recorded business act (D-22). Export must be **verifiable** (D-58) |
| **Destruction** | The owner may end the whole kernel (end of contract, or required by law). Export is offered first; a person approves; a **waiting time** passes before it runs, since it cannot be undone. Everything goes: the main kernel, its test and scenario kernels, its attachments, and after a set time its backups. The record that it happened is kept by **Community OS** in its own kernel. Keeping documents for as long as law requires is the organisation's responsibility in v1. During the waiting time the kernel is **read-only**: no new action except cancelling the destruction, and reactions and outgoing effects stop. **Every administrator and recovery contact is told, and any of them can cancel**, since the request may come from someone using a stolen account. Destruction also removes the secrets and the login map in C7 (D-58) |
| **Recovery** | If no administrator can be reached: first, **recovery contacts** named inside the kernel by the administrators (for example two of three) record a recovery; as a last resort, the organisation account in Community OS, after official verification. Both are recorded as facts with a reason. The steps themselves are content in the permission module (D-53, D-54) |
| **Operator access** | Data belongs to the organisation; access by whoever runs the servers is an exception and must be visible to the organisation. Detail in part E4 |

### Personal data and redaction

*(D-42)* Law and regulation are left for later as content and procedures; only the **seams in storage** are prepared now, so that the law can be met later without rebuilding the system. Indonesia's personal data law (UU 27/2022) has been in full force since October 2024 and gives a right to erasure with exceptions for other legal duties; GDPR is similar. The standard already allows redaction by emptying a value or by locking it and destroying the key (`form/01` §2.6).

| Seam | Rule |
|---|---|
| **1. Values apart from the frame of a fact** | The frame of a fact (entity, property, times, action, order number) and its **value** are kept so that one value can later be made unreadable without touching the frame, the order, or any other fact. Touching a value is allowed only for redaction, never to change what a fact says |
| **2. No leaks into places that cannot be cleaned** | No value of personal data in technical logs. Any fingerprint that proves the log was not altered is never computed over a plain personal value. Already safe by earlier decisions: projections are rebuilt (D-28), message bodies are not stored (D-22), file contents can be removed from the attachment store (D-34) |
| **3. The personal data mark enforced** | Freezing refuses a module whose properties do not each state whether their value is personal data (CONCEPT-20; C10) |

- **Minimal for v1:** no encryption per person. Redaction stays possible by working on the value store alone. *Cost:* when moving to encryption per person later, old backups keep plain values until they expire.
- **A minimal redaction action is in v1** (D-55, which changed this point of D-42): for properties marked as personal data, their attached file contents, and the same values in rejection records (seam 1 holds there too); through the write gate, with a reason and the approval of a person present; following the standard's provisional rules exactly (FACT-23 – FACT-25, `form/01` §2.6), as a provisional feature. Backups keep old values until they expire, a period stated openly. Answers Q-24. Retention of rejection records and of file contents, requests from data subjects, consent, and rules per country come later as modules and procedures.
- A limit stated openly: data that has already left the system (exported, sent by e-mail, taken into an agent's memory outside v1) cannot be called back.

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
| Version used | C4, from the installation in force at the action's place in the order (D-46) |
| Action | C4 |

- **The system's additions are parts of the action, not facts about it.** On behalf of, the reference to the proof of approval, the agent task, the request key, and the attachments are provenance, not claims about the world, and C4 needs them while checking. *Cost:* a system that follows only the standard may not read them after an export. The standard has no form for facts about facts yet (`form/01` §8, question 3). Candidate for the standard: CF-10.
- **New entity identifiers** may be made by the writer (random, so that sending again gives the same identifier and a writer may work offline) or by the door, which turns temporary names such as "c1" into identifiers. C4 checks that the identifier of a new entity has never been used (FACT-5).
- **Order number and recorded time are both kept, both given by C4.** The standard allows actions with the same recorded time but needs a definite order; the order number gives it. A higher number never has an earlier time.
- **An example kernel accepts recorded times stated by its module's examples**, as the conformance examples do; main and test kernels never do (D-40, FACT-15). **Widened by D-88:** it also accepts the **actor** and the **approver** as an example states them, with no proof of approval, so that the standard's examples pass.
- **The organisation's default time zone** (VALUE-10) is recorded in the birth action (D-41).

### Fact kinds, values, and entities

*(D-44)*

**Fact kinds.** The six kinds of the standard (`form/01` §2.3): statement, replacement (the world changed), ending, correction (the record was wrong), retraction, and redaction (minimal in v1, D-55, which changed D-42). Checking their rules is split, as a **double guard** like the PoC's (triggers plus revoked rights):

| | C4 write gate | C1 kernel |
|---|---|---|
| Checks | **Every** rule of form, including those that need the model (FACT-14 on properties with one value, FACT-23 on personal data) | Again, only the rules that keep the record whole and need no model: only ever added (FACT-3); the target exists, was recorded earlier, and has the same subject and property (FACT-9); a value is present exactly when the kind needs one (FACT-2) |
| On failure | The action is **rejected and recorded** with the rule that rejected it | An **error**: the gate has a bug. Never recorded as a rejection |

**Values.** The seven value types of the standard (`form/03` §2.1): text (with an optional language code), number (exact, with an optional unit), yes/no, date, instant (always with a time zone), choice (the address of a choice), reference (the identifier of an entity).

- C1 checks that a value is **well formed**: a number is an exact decimal, an instant has a time zone, a reference has the form of an identifier, a choice has the form of an address.
- C4 checks that a value **fits its property**, which needs the model: the value type (VALUE-2), the quantity and unit (VALUE-5), the direction (VALUE-18), the choice list (VALUE-14), the concept referred to (VALUE-16).
- **Numbers are kept as exact decimals** (VALUE-4), unlike the PoC, which kept every value as text. C3 also computes with exact decimals.

**Entities.**

- An identifier is random, unique in the whole world, permanent, and meaningless (FACT-5). Codes such as a customer number are properties (FACT-6).
- **An entity exists from its type fact on** (FACT-7). C4 makes sure the first action of every new entity carries its type fact.
- **The kernel enforces no uniqueness except its own identifiers.** "An invoice number may not repeat" is a rule of a module, checked by C4; otherwise the kernel would start to understand the business.
- **A hole: correcting a type.** A type is a fact and can be corrected, but the standard does not say what happens to facts whose properties apply only to the old type. Safe rule for v1: a correction of a type is accepted only if it leaves no fact whose property does not apply to the new type; such facts must be retracted in the same action. Checked by C4. Candidate for the standard: CF-11. **Extended by D-56:** the check also covers **references from other entities** — a correction is accepted only if no fact of another entity refers to this one through a property that requires the old type, unless that fact is retracted or corrected in the same action. C4 finds them through door 10.

### Reading at two times

*(D-45)* The kernel answers one question by the standard's steps (FACT-17, `form/01` §2.5): **which facts hold for property *P* of entity *S*, at valid time *T*, as known at *R*?** It returns the facts in force **with their provenance**, so that C3 can build the trace of a computed value (CALC-44). It never computes.

| Choice | Rule |
|---|---|
| "The one recorded last" (step 3, same valid time) | Decided by the **order number**, never by the recorded time, which two actions may share |
| *R* | A time (for people and auditors) or an **order number** (exact, for projections and C9) |
| *T* | A date or an instant. A date read at an instant starts at the beginning of that day in the organisation's default time zone (VALUE-10) |
| One value or many | From the kernel's register (D-46) |
| Redaction | Minimal redaction is in v1 (D-55): a redacted value is returned as "redacted" while its fact stays in force (step 4) |

- **A hole: retracting a correction.** By the steps as written, if a correction is retracted, both the correction and its target are discarded, and no value is left; there is no conformance example for it. v1 follows the text; C4 **warns** a writer who retracts a correction and points to the right way (a new correction with the right value, or a new statement, as FACT-13 does for retractions). Candidate for the standard: CF-12. **Decided after a deeper analysis (D-76):** a correction carries two claims — "the target was wrong" and "the value is this" — and the text withdraws only the second. Three readings were weighed: (A) the text as it is, no value left; (B) the target comes back to life — rejected: no one states the value again, which weakens testimony, makes reading recursive, and changes a defined result; (C) forbidding it, as FACT-13 does for retractions — rejected for now: a rejection the standard does not have. Value stores (Datomic, XTDB, event sourcing) also require an explicit restatement; accounting seems to revive, but its entries are differences, not values. **Kept: reading A** (D-74, keep). **The right way made the easy way:** a kind of action in the base modules, **"restore the previous value"**, records a correction of the correction with the earlier value filled in and a reason required (D-71); since agents act only through kinds of action, they take the right way. C4's **warning** on a raw retraction stays. Risk stated openly: for a **required** property the check per action rejects the retraction (the time of its target is touched, `form/04` §2.7); for an optional one the value disappears, with the warning. **Not a blocker:** no wrong result is silently accepted, and a clear right way exists; the issue is the clarity of the text.
- **A hole: the time zone.** The standard does not say how old facts are read if the default time zone changes, and one zone per organisation is coarse for organisations across zones (Indonesia has three). In v1 **the time zone is set at birth and may be corrected only while no fact has a date as its valid time** (D-54); after that it cannot change; organisations that need exact hours across zones use instants with their own zone. Candidate for the standard: CF-13.
- **Tests beyond the standard.** The kernel must pass every conformance example on reading facts (`conformance/19-reading-facts.md`, `22-fact-form.md`) **and our own cases** for what they do not cover: a correction of a correction; a retraction of a correction; a replacement of a fact that was corrected; two actions with the same recorded time; reading at a date a fact valid from an instant, and the reverse. Where our result differs from the reference calculator, it is not taken for granted to be our mistake: it may be a hole in the standard, recorded as a finding.

### Relation to the model

*(D-46)*

- **The kernel names the model but never reads it.** Property addresses, versions used, choice addresses, and the concept address of a type fact are **opaque labels** to the kernel: stored and compared as they are, never opened. Checking against the model is C4's.
- **A register of the number of values** (one or many) per property address is kept inside the kernel. It is **written by the installation path** (C10) when a module version is installed, for every property address it brings, and never changes, because changing the number of values requires a new address (`form/04` §2.9). This refines D-45: the asker does not bring it, so it cannot bring it wrongly. It passes the test of D-37: the same for every organisation, and structure, not business meaning.
- **Version used** is filled in by C4 from the installation in force at the action's place in the order (D-23), so actions before a cut get the old version and those after it the new one.
- **Installations are ordinary facts** in the main kernel: about the organisation itself, with a property such as "application installed", read at two times like any other fact.
- **Base modules.** The mechanisms rest on a small set of base modules, owned in Community OS (by an owner account of their own, D-84). *Widened by D-85:* the configuration layer also holds mandatory quality rules, the meta vocabulary, and two modules of the standard (units and parties), and System holds the organisation's own concept, agents, outside systems, tasks, and two generic kinds of action — see [C2](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package):

| Base module | Holds | Used by |
|---|---|---|
| System | The organisation, its founder, its time zone, installations | Birth (D-54), C10 |
| Permissions | Roles, who may install, recovery contacts; the constraint **"there is always at least one administrator"** (D-54) | C4, birth |
| Approvals and proposals | Approval at once, later, and in advance (D-21) | C4 |
| Documents | The meaning of files and attachments (D-34) | C4, navigating the archive |

  These form the **configuration layer of the birth package** (D-54), the layer the mechanisms depend on; it cannot be uninstalled and may only grow (D-84). The **birth action installs the birth package**, with the founder as actor, so the properties for the founder and the time zone exist from the first action. Later versions follow the module lifecycle. Mechanism code depends on the **addresses** of these modules, which never disappear and never change meaning (CHANGE-6, CHANGE-7).
- **Which module set computes a question about a past time** is not the kernel's: it belongs to C3 and C10 (parked; see CF-05, CF-08).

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

### Doors

*(D-48)* What the kernel offers to other components. Only C4, C3, and C9 call it for facts, and C10 for installation facts when resolving a module set (D-65); doors, identity, the read gate, reactions, and the rest never touch it directly (D-30). Each door also states its **load**, as the first entry of the load map (D-49). The numbers are **assumptions** for Nusantara (about 6,000 actions and 150,000 facts a day).

| # | Door | Callers | In → out | Load (assumed) |
|---|---|---|---|---|
| 1 | **Add an action** | C4 | An action with its facts, and the order number it follows → its order number, or an error | About 6,000 a day; peaks perhaps ten times that; migration 40 a second (Q-25); about 25 facts per action on average |
| 2 | **Facts that hold** | C4, C3; C10 for installation facts (D-65) | Entity, property, *T*, *R* → the facts in force with their provenance (D-45). Also **in batches**: many questions at once | **The most frequent.** Every check of a rule reads several; a report reads thousands |
| 3 | **Scan one property** | C3 | Property, *T*, *R*, optionally a filter on the value → every entity with its facts in force | **The heaviest.** Example: every receipt in the Surabaya warehouse. Mostly served through projections |
| 4 | **History** | C3 | Entity, property, a range of valid time, *R* → the values in order across the range | Medium; for computations over a period, such as a price across a month |
| 5 | **Whole entity** | C4, C3 | Entity, *T*, *R* → all its properties in force | Frequent; for example checking required properties, or showing one customer |
| 6 | **Stream of changes** | C9, projections (C3), C5, export | From order number *N* → actions and facts in order | Continuous but light: each action is read once by each follower |
| 7 | **Attachments** | C6, C4, the read path | Store a file → its fingerprint; fetch a file; does it exist (D-34) | Rare, but large data |
| 8 | **Rejections** | C4; audit | Record a rejection; read rejections (CALC-42, CALC-43) | Rare, except when migrating dirty data |
| 9 | **Managing kernels** | C10, C7, operator procedures | Give birth to a kernel of a kind; discard a test or scenario kernel; export; relocate; destroy (D-40, D-41); write the register of the number of values (D-46) | Very rare |
| 10 | **Who refers to this entity** | C4, C3, C12, redaction, migration | Entity *E*, *T*, *R*, optionally properties → every fact in force that refers to *E*, with its provenance; also in batches (D-56) | Medium; an index on reference values, updated with every reference fact; read often by agents |

- **A scenario kernel answers through the same doors.** The asker does not need to know that a scenario is a layer over the main kernel; the kernel joins them (D-40).
- **Door 3 is the largest risk.** "Every receipt of liquid soap in Surabaya" needs two properties at once (item and warehouse). Joining them is the most expensive work in storage by fact, as the evaluation of the PoC showed. Whether the kernel or the evaluator joins is decided in the joint session on storage and speed (D-47).
- **The order guard.** C4 checks an action against the state up to the action before it; if another action slipped in between, its check would be stale. So C4 adds an action saying **"this follows order number *N*"**, and the kernel accepts it only if its last action is *N*; otherwise it returns an error and C4 checks again. The order is then **guaranteed by the kernel**, not only hoped for, and C4 may check several actions in parallel for speed, since the standard allows any method that gives the same result as checking one at a time (`form/06` §2.12; CALC-19).
- **Finding an action by its request key**, so that C4 can return the first result to a request sent again (D-28).
- **Door 10 makes references readable both ways.** Reading forward (from an order to its customer) is reading the value; door 10 reads backward, at any two times, by the same reading steps, and stays free of meaning. Chaining steps (customer → orders → items) is C3's work. Its results, **their existence included**, always pass the read gate. The standard relies on this: it leaves out the relation "inverse of" because the question from the opposite direction can be answered by reading references (`form/05` §2.6).
- **The doors are logical**: "which facts hold", not "run this SQL". If the joint session decides that part of the evaluator's work must run inside the database for speed, the kernel **adds one door for it** without changing the others, so a large decision about the evaluator does not force the kernel to be rebuilt.

## Open

### Discussion plan

Agreed by Fareza on 28 Oct 2026 as the order of the kernel discussion. It may change as the discussion goes; topics may be answered early or added.

The order runs from the abstract to the concrete — concept → boundaries → content → doors → physical form → closing — so that every later decision is checked against the earlier ones, other components depend only on the kernel's doors and not on its storage, and technology serves the requirements instead of shaping them.

**A. Concept** — decided on 28 Oct 2026 (D-32 – D-37); see Specification.

**B. Boundaries and life cycle** — decided on 28–29 Oct 2026 (D-38, D-40 – D-42; D-39 in §2); see Specification.

**C. Content** — decided on 29 Oct 2026 (D-43 – D-46); see Specification.

**D. Doors** — decided on 29 Oct 2026 (D-48); see Specification.

**E. Physical form and scale** — postponed by D-47: discussed after the graph and the evaluator, as one session on storage and speed for the kernel and the evaluator. Before the physical design is locked, a **thin slice** (the kernel, the write gate, and a little of the evaluator) is measured with data of Nusantara's size and then of a large insurer (D-49).

| Topic | Main question |
|---|---|
| E1. Measurable targets | Reference numbers for speed and size: Nusantara, then many organisations on one infrastructure (with Q-05, Q-25 in [§2](../2-architecture.md#open)) |
| E2. Technology | PostgreSQL behind a replaceable interface, or XTDB; the first design's reason ("versioned per statement, not per document") checked again |
| E3. Physical structure | Tables, indexes, partitions (per organisation, per area, per time), archive of old history |
| E4. Enterprise reliability | Backup, recovery to a point in time, replication, upgrades without stopping, encryption |

**F. Closing** — after part E (D-47).

| Topic | Main question |
|---|---|
| F1. What the PoC leaves | Which frame is reused, which parts are rewritten |
| F2. Minimal mechanical tests | Conformance examples, guard tests, a replay that gives identical results |
| F3. Recording | This file complete; questions moved here answered |

**Not kernel topics** — parked when they come up, and noted for their owner: the current state, projections, and the speed of computing reports (C3 evaluator); what a change affects (C9 change tracker); judging business rules and proof of approval (C4 write gate); who may read what (C12 read gate); login and secrets (C7 identity).

**Rules of the discussion:** one part at a time, each closed with a clear list of decisions; every proposal checked against the standard and against the reasons of the first kernel design, with facts and assumptions marked; recorded at the end of each part when Fareza asks.

## Notes

### From the architecture discussion

- **The PoC kernel** (`PoC/README.md` §1.1): three PostgreSQL tables (`intent`, `entity`, `assertion`), with triggers and permissions that refuse `UPDATE`, `DELETE`, and `TRUNCATE`. `perform()` is the only write path. Derived tables are built from the log by the calculator, and can be dropped and rebuilt. It is the most stable component of the PoC.
- **Room the standard gives:** any method of calculation if the result is exactly the same (CALC-19); a rule's result depends only on the facts, the module set, parameters, *T*, and *R* (CALC-14); computed results may be stored as projections, but recalculation from the facts always wins (CALC-45..47); the scale test and the measurement of constraint cost are done in the first system (decision 0052 item 5; [ROADMAP](../../../uniti-standard/ROADMAP.md) §3).
- **Where the load comes from:** see [log](../../log.md#settled--do-not-revisit). The solution space lies in incremental evaluation, snapshots, and time indexes.
- **From the paper test:** the dependency index plus incremental evaluation needed for performance is the same mechanism the reaction engine needs (C5). One investment, two benefits.
- Standard: `form/01-facts.md` (FACT-1..25; the parts of a fact in FACT-1).

### Sources for the kernel

- **The first kernel design** (Aug 2026, the basis of PoC 1): `../../../archived/06-SPEK-KERNEL.md`, `01-ARSITEKTUR.md`, `07-LAPISAN-DAN-BI.md`. History, not a source of truth ([CLAUDE.md](../../CLAUDE.md#2-sources-of-truth)); read for the reasons behind the design.
- **What P2 carried over from P1:** `PoC/P2.md` §2.

### From the kernel–graph paper test

- **Storing is always one at a time; only checking runs in parallel.** Every store changes the last order number, so the order guard (D-48) serialises appends. For unrelated actions C4 need not re-check fully: it asks C9 whether the action before touched what it read. Hot items (a flash sale) are the real risk. For the design of C4 and the thin slice ([paper test](../../appendix/kernel-graph-paper-test.md) X1).
- **Load notes:** a backdated change of a setting re-checks many actions only through constraints on state that read it; approval rules read the action and are checked only for the entities it touches (D-79); long histories per entity (insurance policies living for years) matter for indexes; reading through a long-lived scenario layer has a cost.
- **Testing needs synthetic data**, since a test kernel never copies real data.

### From closing the graph's part C (2 Nov 2026)

Found by the consistency check of D-90; for the kernel and C5, not decided:

- The text of [Doors](#doors) says only C4, C3, C9, and C10 call the kernel, and that doors, identity, the read gate, and reactions never touch it directly. The table of doors names more callers: C5 and export (door 6, stream of changes; §2's main path 3 also starts from "C9 or C5"); C6 and "the read path" (door 7, attachments); C7 and operator procedures (door 9, managing kernels); C12, redaction, and migration (door 10, who refers to this entity); audit (door 8). Some are procedures, not components. To align when C5, C6, C7, C12 and the joint session on storage and speed are discussed: either the text widens, or those callers go through C3 or C4. *(Widened on 3 Nov 2026 by a consistency check; first noted for C5 only.)*
- Q-05 and Q-25 (speed of the kernel and the write gate) are still under Open in [§2](../2-architecture.md#open), though this file exists; they move here, or to C4, when part E starts.

### How sure we are (29 Oct 2026)

| Confidence | Part | Why |
|---|---|---|
| Strong | The form of facts and reading at two times | Set almost entirely by the standard, tested by hundreds of conformance examples and a reference calculator — yet not trusted fully (D-45) |
| Strong | The concept of the kernel and a small kernel | Ran in the PoC; the reasons of the first design are documented |
| Fairly strong | The split of work between components | Tested in two paper tests, still on paper |
| Unknown | **Speed**: one order of writing, reading two times over millions of facts | No numbers yet; measured in the thin slice (D-49) |
| Unknown | **The split of work between kernel and evaluator** for heavy reports | Only the principle (D-48); detail in part E with C3 |

### Inputs for part E (storage and speed)

Material from the discussion of 28 Oct 2026, kept for the joint session with the evaluator (D-47). Not decisions.

**From mappings (D-81):** C4 must find an entity by an outside identifier (a Stripe customer number) — an index on such properties, or door 3 with a filter on the value, which today lists only C3 as caller.

**How databases work, in short.** Data sits on disk in pages; an index is the table of contents, and most of speed is "which index answers this question". Two families of storage: B-trees change data in place and favour reading (PostgreSQL, MySQL); LSM-trees always append and tidy up in the background, and favour writing (RocksDB, Cassandra) — an append-only kernel resembles the second. Every serious database keeps a **write-ahead log that is only appended to** and recovers from it after a crash: the heart of a database is the same idea as the kernel, hidden instead of readable. Row storage suits transactions, column storage suits reports; an ERP needs both. Databases keep versions internally so readers do not block writers.

**What makes a database fit for enterprises.** Techniques: replication (copies for safety and for readers), partitioning (by a key — **a kernel per organisation is already a natural partition**), separating writing from reading (the write gate and projections), a log at the centre with followers (as Kafka), storage apart from compute (Snowflake, BigQuery, Databricks). Common choices: PostgreSQL, MySQL, Oracle, SQL Server at the core; Spanner, CockroachDB, YugabyteDB when spread over many machines; Kafka for streams; Snowflake, BigQuery, Databricks, ClickHouse for analytics; Redis for caches. "Enterprise" is less about speed than about never losing data (recovery to a point in time), staying up when a machine fails, security (encryption, access trails), upgrades without stopping, **predictable** speed, and an ecosystem with people who know it. Scale: Nusantara's about 55 million facts a year is medium for PostgreSQL, not "big data".

**Databases with two times (as of Oct 2026).** SQL:2011 defines system time and application time. PostgreSQL 18 added temporal keys (WITHOUT OVERLAPS, PERIOD); PostgreSQL 19 (beta 1, 4 June 2026) adds UPDATE/DELETE … FOR PORTION OF; PostgreSQL still has no system-versioned tables nor FOR SYSTEM_TIME AS OF. These features are built for data that is **changed**, so they help an append-only kernel little; PostgreSQL stays strong as the storage engine. XTDB v2 (stable since June 2025) keeps two times on every table by SQL:2011, speaks a PostgreSQL-compatible protocol, runs on immutable columnar data and object storage, with a log at the centre; 2.2 (release candidate) can mirror an existing PostgreSQL as two-time history. Closest in idea, but young, with a small ecosystem and a dependency on one small vendor. MariaDB and SQL Server have system-versioned tables; Datomic is immutable with one time only.

**The first design's reason for building its own kernel** rather than using XTDB: XTDB versions per document, the kernel per statement (`../../../archived/06-SPEK-KERNEL.md`). To be weighed again in E2.

**The PoC's kernel** (`PoC/components/kernel/`): three PostgreSQL tables (intent, entity, assertion), one write function, one read function.

| Strong — worth keeping | Weak — against our decisions or scale |
|---|---|
| A double guard for "only appended": triggers refuse changes, and change rights are revoked in the database | **Every value stored as text** ("10" sorts before "9"; every sum casts every row) — fixed by D-44 |
| A correction is a new fact pointing at the old one, so the belief before it stays readable | **Reads one entity and one property per query** — a report of 18,000 items becomes tens of thousands of queries |
| One well-chosen index for reading one value at two times | The "already corrected?" check per candidate slows down as corrections grow |
| Facts with no table per concept, fitting "capability is content" | **The caller may pass the recorded time** — against FACT-15 and D-43 |
| | Source kinds and confidence levels planted in the schema — against "mechanism, not policy" |
| | No approver, task, rejection area, scenarios, or examples; its reading rule is not the standard's |

**How hard the queries get** in storage by fact (entity–attribute–value):

| Level | Question | Difficulty |
|---|---|---|
| 1 | Maju Jaya's credit limit at *T* as known at *R* | Easy, fast with one index |
| 2 | The credit limit of **every** customer at *T*, *R* | Medium: the winning fact per customer |
| 3 | Stock per item per warehouse at *T*, *R* | Heavy: one movement has about five properties, each needs a join that resolves two times, then a sum over hundreds of thousands of movements. Assumed seconds to minutes from raw facts, milliseconds from a projection |
| 4 | Remaining credit with a module's exceptions | Not realistic by hand: the rule language must be translated by a machine |

So the kernel is not asked complex questions; it offers a few basic access patterns (D-48), and the evaluator either runs rules in memory or translates them into SQL — the open choice of D3 and part E.

**Principles proposed for the kernel's inside**, and where each went: the log is the only truth and the rest is derived (D-37); writing and reading forms kept apart (D-37); a shortcut for "now" (moved to C3 as a projection, D-37); a few basic doors (D-48); the order number first-class (D-43, D-45, D-48); typed values (D-44); partitions per organisation and per kind (D-38, D-40); **a replaceable storage engine behind the kernel's own interface — to decide in E2**.

### Relation to the first kernel design

Checked on 28 Oct 2026 against the first design (`../../../archived/`) and the standard.

- **The reason for the kernel:** ordinary enterprise systems keep the outcome of a decision and throw away its meaning (context, reasons); storage is now cheap and AI is good at using what was thrown away. Generating tables and forms from metadata is not new (ERPNext has done it for over ten years), so **what sets Uniti apart is being a substrate of evidence**: storage as claims with provenance in every field, not data overwritten.
- **Strengthened** by the standard and this design: only appended, corrections as new facts; no derived values stored; a type is a fact; meaningful codes are not identity; valid time by point; intent on every write (made stricter: approver, proof of approval, task, reason); violations are not facts; the kernel does not judge; AI never owns numbers; machine inferences need a person before they become facts. The standard's **six fact kinds** sharpen "testimony": the world changed (replacement, ending) versus the record was wrong (correction, retraction).
- **Corrected** by the standard — the PoC's implementation, not the concept: recorded time from the caller, the reading rule, source kinds in the schema, values as text, confidence per fact instead of per action. The PoC's code cannot be reused as is; its frame can.
- **Shifted on purpose:** in PoC 1 the definitions lived in the same log as the data. They moved to the graph as frozen modules because **modules are used across organisations, while a kernel belongs to one**; the kernel records only their installation, at two times.
- **A warning kept from the first design:** keeping the kernel small **does not remove complexity, it moves it** to projections and the translator of rules. The kernel is the easiest part to build; its value is not that it is hard but that it **cannot be fixed later**.
- **A tension resolved:** the first design had a separate observation store for machine data, which I-B1 left no room for; resolved by D-36.

