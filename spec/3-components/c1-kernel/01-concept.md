# C1 — Kernel: Concept

*In short:* what the kernel is — the record of an organisation's testimony, mechanism and not policy — what may enter it, how files, conversations with agents, and machine data stand to it, and the test that keeps it small.

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Definition and purpose

*(D-32)* **The kernel is the record of an organisation's testimony.** It keeps every claim about the world that someone has stated — a person, an agent, or an outside system — with who stated it, from when it holds, when it became known, and on what basis. A claim is never changed or deleted, so it can serve as evidence. **The kernel provides mechanism, not policy:** it knows the form of a claim, not its meaning.

Purpose:

1. **Keep evidence, not only outcomes** — the context and reasons that ordinary systems throw away. This is what sets Uniti apart.
2. **Separate truth from calculation** — definitions can change without rewriting data.
3. **One form for every module** — modules from many authors combine.
4. **Safe ground for AI** — AI may help manage meaning, but never owns a number or the history; every number can be computed again without AI.

From the first kernel design (`../../../../archived/06-SPEK-KERNEL.md` §1–2), confirmed against the standard and the system design on 28 Oct 2026.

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

- A file uploaded but never named by an action has never been testimony. The kernel removes such **orphan files** after a waiting time, so that an action on its way is not hit. *D-196:* the waiting time is **24 hours**; the waiting room records **who uploaded** each file, and a file is attached only by an actor who uploaded it within that time ([C6](../c6-doors-in.md#writing-in)).
- Reading a file follows the read rules of the facts that refer to it (D-25).
- The physical store never follows the model. The archive takes **the structure of the modules' meaning**, and people and agents navigate it that way; when a module changes its structure, no file moves. Navigating by meaning belongs to C6, C3, and C12.
- Redacting the contents of files attached to personal data is in v1 (D-55). File contents have no period of their own; they follow the facts that refer to them (D-229; [§4](../../4-cross-cutting.md#how-long-things-are-kept)).
- Candidate for the standard: attachments as evidence on an action (CF-09).

### Conversations with agents

*(D-35)* The outcome of a conversation — the facts recorded and their **reason** — must be in the kernel. The conversation itself may be attached as evidence to the action it led to (D-34); it is not required. The kernel keeps only what an agent sends; it cannot make an agent hand over its conversation. Conversations while building a module belong to the module lifecycle (C10), not the kernel.

### Machine data

*(D-36)* Not in v1. Machine data is testimony at machine pace (the standard allows a device as source, `form/01` §2.4). When it is needed, an **observation store** is added as part of the kernel's family, with lighter guarantees and the same entity identifiers as its link, as in the first design (`../../../../archived/07-LAPISAN-DAN-BI.md` §3). I-B1 (content only in the graph and the kernel) stays true, because that store is part of the kernel.

### A small kernel

*(D-37)* The kernel holds only mechanism that is the same for every organisation and free of meaning.

| Inside the kernel | Outside the kernel |
|---|---|
| The log: actions and facts, only ever added | The current state and every projection → C3 |
| The attachment store (D-34) | Judging business rules, proof of approval, checking attachments → C4 |
| Reading at two times by the standard's steps: **which facts hold** | What a change affects → C3 (D-109) |
| Order numbers, and the stream of changes by order number | Who may read what → C12 |
| Rejection records, kept apart from the facts; the kind of the kernel (D-40) | Definitions and meaning → graph |

- The kernel answers *which facts hold* for a property of an entity at *T* as known at *R*. The evaluator answers *what it means and what the result is*.
- The kernel checks only the general shape of a fact (an entity, a property, a value of one of the standard's value types, a fact kind, an action). The write gate checks it against the model.
- **Test for every future addition:** is it mechanism that is the same for every organisation and free of meaning? Yes → it may be in the kernel. No → it belongs elsewhere. An index on valid time passes; a status column or a column for one customer never does.
