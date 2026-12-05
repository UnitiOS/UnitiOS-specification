# C1 — Kernel: Boundaries and life cycle

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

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
| **Test** | Test data | Empty, or example data. No copy of real data in v1; *D-193:* reactions run as in the main kernel ([C5](../c5-reactions-and-clock.md#closing)) | Only to test destinations — *D-213:* HTTP only with the secrets of its kind; e-mail only to the addresses on its list, empty by default ([C11](../c11-doors-out.md#limits-and-kinds-of-kernel)) | Yes |
| **Scenario** | Assumptions | A **layer on the main kernel** at one *R*; the base stays at that *R*; *D-188:* its clock the real clock plus a shift that only grows ([C5](../c5-reactions-and-clock.md#the-clock-and-now)) | None | Yes |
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
| **Birth** | A main kernel is born when its organisation account is made; a test or example kernel when it is created; **a scenario has no birth action of its own** — it is a layer on the main kernel (D-88). A test kernel installs, by default, the main kernel's current application; an example kernel installs exactly its module's own set (D-88). The **birth action** of a main kernel installs **one frozen version of the birth package** (D-54), planned by C10 as every installation (D-163) — and records the defaults of the settings of the modules installed (D-79, D-88) — and records the organisation itself, its **founder** (the person named when the account was made) **as administrator**, its default time zone (D-43), and **the system entity**, the actor of reactions' own actions (D-94). From the first action, the normal permission rules apply. Two exceptions hold only for a birth action: its actor may be an entity created in that same action, and its facts use the versions that same action installs. **The time zone may be corrected as long as no fact has a date as its valid time** |
| **Relocation** | Moving a kernel (for example from the cloud to the organisation's own servers) moves **the same log unchanged**; recorded times stay as they were, since the recorder is the same kernel. Not the same as migration (D-29), where facts are recorded again. Relocation is complete only when **the vault of secrets and the map of logins to entities** (C7) move too, or the secrets are entered again knowingly (D-58). Relocation must be **verifiable** (D-58). *D-178:* a relocation is a confirmation of will; the vault is opened with the old installation's key and closed with the new one's, beside the export, never in it; under a new domain the relocation act makes the invitations to register passkeys again ([C7](../c7-identity.md#closing)) |
| **Export** | An organisation may take its whole kernel at any time: the log, the attachments, the rejection records, and **copies of every module version used** — *D-218:* with their homes' signatures —, without which the facts cannot be read. Needs a person's approval and is itself recorded as a fact. Until the standard has a machine format for exchange, the system's own documented format; *risk:* a conversion later. The approval is recorded first; the export is a **snapshot up to an order number** that includes that approval, while everyday writing goes on. Redacted values go out as redacted; **secrets never leave**; by default only the main kernel, test and scenario kernels on request. An export is data leaving the system, so it is a recorded business act (D-22). *Sharpened by D-110:* it is meaning out, and **its reader is the organisation itself**, which may read all its data; C12 releases it on the approval recorded, and it passes whole. *D-186:* it holds the record of releases, and is handed to the person who approved it ([C12](../c12-read-gate.md#closing)). Export must be **verifiable** (D-58) |
| **Destruction** | The owner may end the whole kernel (end of contract, or required by law). Export is offered first; a person approves; a **waiting time** passes before it runs, since it cannot be undone. Everything goes: the main kernel, its test and scenario kernels, its attachments, and after a set time its backups — *D-219:* **its backups unreadable at once**, since its key is destroyed ([§4](../../4-cross-cutting.md#backups-at-rest-and-raw-access)), and expiring as before. The record that it happened is kept by **Community OS** in its own kernel. Keeping documents for as long as law requires is the organisation's responsibility in v1. During the waiting time the kernel is **read-only**: no new action except cancelling the destruction, and reactions and outgoing effects stop. **Every administrator and recovery contact is told, and any of them can cancel**, since the request may come from someone using a stolen account. Destruction also removes the secrets and the login map in C7 (D-58) |
| **Recovery** | If no administrator can be reached: first, **recovery contacts** named inside the kernel by the administrators (for example two of three) record a recovery; as a last resort, the organisation account in Community OS, after official verification. Both are recorded as facts with a reason. The steps themselves are content in the permission module (D-53, D-54). *D-176:* a recovery results in an invitation to register a passkey ([C7](../c7-identity.md#the-life-of-an-identity)) |
| **Operator access** | Data belongs to the organisation; access by whoever runs the servers is an exception and must be visible to the organisation. *Decided by D-176* ([C7](../c7-identity.md#the-life-of-an-identity)): operators have no login in any organisation; to read meaning they need a login the organisation grants, short-lived and recorded; raw access to disks and backups is §4 — *D-219:* backups encrypted per organisation; raw access on a running machine stated openly, every operator's procedure on the folder told to the administrators ([§4](../../4-cross-cutting.md#backups-at-rest-and-raw-access)) |

### Personal data and redaction

*(D-42)* Law and regulation are left for later as content and procedures; only the **seams in storage** are prepared now, so that the law can be met later without rebuilding the system. Indonesia's personal data law (UU 27/2022) has been in full force since October 2024 and gives a right to erasure with exceptions for other legal duties; GDPR is similar. The standard already allows redaction by emptying a value or by locking it and destroying the key (`form/01` §2.6).

| Seam | Rule |
|---|---|
| **1. Values apart from the frame of a fact** | The frame of a fact (entity, property, times, action, order number) and its **value** are kept so that one value can later be made unreadable without touching the frame, the order, or any other fact. Touching a value is allowed only for redaction, never to change what a fact says |
| **2. No leaks into places that cannot be cleaned** | No value of personal data in technical logs. Any fingerprint that proves the log was not altered is never computed over a plain personal value. Already safe by earlier decisions: projections are rebuilt (D-28), message bodies are not stored (D-22), file contents can be removed from the attachment store (D-34) |
| **3. The personal data mark enforced** | Freezing refuses a module whose properties do not each state whether their value is personal data (CONCEPT-20; C10); in a package frozen at another home, a property with no mark is treated as personal (D-165) |

- **Minimal for v1:** no encryption per person. Redaction stays possible by working on the value store alone. *Cost:* when moving to encryption per person later, old backups keep plain values until they expire.
- **A minimal redaction action is in v1** (D-55, which changed this point of D-42): for properties marked as personal data, their attached file contents, and the same values in rejection records (seam 1 holds there too); through the write gate, with a reason and the approval of a person present; following the standard's provisional rules exactly (FACT-23 – FACT-25, `form/01` §2.6), as a provisional feature. Backups keep old values until they expire, a period stated openly — *D-153:* **at most 30 days** ([physical form](05-physical-form.md#physical-form), row 4). Answers Q-24. Retention of rejection records and of file contents, requests from data subjects, consent, and rules per country come later as modules and procedures.
- *(D-172)* **Identity keeps only what authentication needs**; a person's name and contacts live in the kernel as properties marked personal, and **erasing a person's personal data also ends their login**, its passkeys removed — *D-178:* by one kind of action, "erase a person" ([C7](../c7-identity.md#concept-and-boundaries)).
- A limit stated openly: data that has already left the system (exported, sent by e-mail, taken into an agent's memory outside v1) cannot be called back.
