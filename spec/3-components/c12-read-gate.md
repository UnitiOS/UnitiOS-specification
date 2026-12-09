# C12 — Read gate

*In short:* the read gate **decides every release of meaning out, for one reader at one time** — values and traces, files, rejection records, the schema of the doors, the content of messages, an export, the confirmation page; it computes nothing and changes no result. **Every reader is one entity**: an agent in a chat with no workflow never sees personal values, a woken agent reads by its workflow alone, and the reader of a message is the recipient the mapping names. Rights are judged **now, one time of reading per request**, closed unless opened; what is withheld is never shown as empty or 0, every answer states its scope, and a message with a part closed to its recipient is not sent. It keeps **the record of releases** of personal values, written before the answer leaves. Its place: [§2 Components](../2-architecture.md#components) (D-20) — the one way out for meaning, to any reader (D-110); its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 2, steps 3 and 5; path 6, step 2.

## Specification

Duties of the read gate decided in other files: [§2 Read permissions](../2-architecture.md#read-permissions) (D-25), [§2 Main paths](../2-architecture.md#main-paths) (D-107, D-110), [the graph's read rules](c2-model-store/09-read-rules.md#read-rules) (D-82), and [Duties already decided elsewhere](#duties-already-decided-elsewhere).

### Concept and boundaries

*(D-179)* Root question: **what may leave the system as meaning, and to whom?** Its role in one sentence: **the read gate decides every release of meaning out, for one reader at one time.**

| The read gate does | It does not (whose it is) |
|---|---|
| Judges every release of meaning to a reader outside, by the read rules in the graph and the floor below | Compute: the evaluator computes everything and reads everything (D-25, D-100) |
| Alone calls the evaluator for meaning out (D-107, D-110) | Recognise who comes: identity gives the reader (D-172) |
| Fetches from the kernel what it releases whole — files, rejection records, an export (D-110) | Build the whole schema of the doors (C6), or deliver (C6, C11) (D-110) |
| Keeps **the record of releases** of personal values (below) | Judge writing (C4, D-21); hold read rules — they are content in the graph (D-25, D-82) |
| | Prevent inference from what is open — not promised (D-25) |

**No judging of reading inside.** Components inside read everything they need — the write gate checking a constraint, the evaluator following the stream, reactions reading conditions. The read gate stands only at the boundary; what an inside component then sends out passes it (an answer to a writer, D-98; the impact report, D-107).

**A closed list of what passes it:** values and their traces; reasons of rejection and error messages; rejection records; files; the model itself, through the meta view; the schema of the doors per reader; the content of outgoing messages; an export; the confirmation page (D-178); the impact report shown before installing; "does the condition still hold" when a proposal is read; "valid until …"; examples run for the Studio and agents; the counts of the shapes of free questions, released only to a reader who may read all a shape names (D-205, [C6](c6-doors-in.md#the-learning-loop)) — corrections are facts and pass as facts. **A new kind enters only as a widening, named openly.** Presentation ([C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279) is judged no differently: a signal "changed" carries no content; search over clauses is read through the meta view's rules; a refusal names a part, never a closed value.

**Seven disciplines**

| # | Discipline |
|---|---|
| 1 | **One judge, every way out.** No meaning leaves to a reader outside except through it ([§2 main paths](../2-architecture.md#main-paths), rule 1) |
| 2 | **It changes no result.** It releases or withholds; it never changes a value (D-82, fence 1). What is there for the asker is an input of the question, not a filtering (D-186; [what is released](#what-is-released-and-how), point 1) |
| 3 | **Closed unless opened.** A rule that cannot tell means closed (D-25, D-104) |
| 4 | **Never silent.** What is withheld is never shown as empty or 0 (D-25, D-102) |
| 5 | **One reader, one judgement.** A result released to one reader is never reused for another (D-25) |
| 6 | **Its rules read no clock.** It reads the time of reading once per request from the kernel's one clock, held by C5 (D-188; [C5](c5-reactions-and-clock.md#its-doors), door 1) — for a message out, at the position of the decision (D-182) — and gives it to the rules (D-82, fence 3) |
| 7 | **Meaning only.** A refusal for a mechanism — no login, a rate limit, a size — stays the doors' ([§2 main paths](../2-architecture.md#main-paths), rule 3) |

**A floor that never depends on content** — code, true whatever modules are installed: **secrets never leave**; **a redacted value never leaves**; **an ended task reads nothing** (D-178); **read rules that cannot be loaded close everything.**

**No hidden reader above the rules.** No role, the administrator included, reads all data by default. Against an organisation locking itself out of its own data: **an administrator can always read the read rules in force and change them through the module lifecycle** — a widening of access is then an installation, recorded as a fact and shown as a change of behaviour before installing (D-82, D-167) — **not the data itself**; and the organisation can always take **an export** of its whole kernel on an approval (D-41, D-110).

**The record of releases.** Every release of a **personal value** (CONCEPT-20) is recorded: the reader, the readable thing, the entity it belongs to, and the time. **Not facts** — an answer to a request is not recorded as testimony ([§2 main paths](../2-architecture.md#main-paths), rule 4); kept by the read gate in the organisation's folder ([C1 physical form](c1-kernel/05-physical-form.md#physical-form)), guarded with the backups ([§4](../4-cross-cutting.md#backups-at-rest-and-raw-access), D-219). **Kept at the person's erasure**, since its entries hold no value, and shown on the page of the erasure as its recipients (D-228, [§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)); kept unless the organisation sets a period, a setting (D-229, [§4](../4-cross-cutting.md#how-long-things-are-kept)); **it goes with an export** (D-186). **Read only through the read gate**, under read rules: through **a concept of the base module System**, so that read rules apply to it — by default open to administrators only (D-186). Not every release is recorded: at the insurer's 3 – 10 million reads a day it would be too heavy (D-114). An export is one entry (D-184, [messages out and exports](#messages-out-and-exports)). It is written before the answer leaves, in groups (D-185, [speed](#speed)).

### Who reads

*(D-180)* Root question: **for every release, who is the reader, and whose rights is it judged by?** **The reader is the party that will see the meaning** — always **one entity** in the kernel; **there is no anonymous reader**, as there is no request without an identity ([C7](c7-identity.md#who-comes), D-174, point 8).

| Who receives | The reader | Judged by |
|---|---|---|
| A person, through their own application | That person | Their rights |
| An agent used by a person in a chat | The agent, on behalf of that person | The person's rights ∩ the workflow (D-83); with no workflow, below |
| An agent woken by a reaction | The agent, on behalf of the organisation | Below |
| An outside system that reads (an accounting system) | Its own entity (D-81, D-174) | What read rules open to it |
| The recipient of a message (a customer, the doctor on duty) | That recipient (D-82, point 5) | Their rights; a part closed to them: the message is not sent (D-110) |
| A message to **a system** (Stripe, a bank) | **The entity of the outside system it goes to**: the recipient the mapping names; a system it only travels through is a channel (D-186, point 4) | What read rules open to it: the module that sends must open the content to it, or nothing is sent (D-25, D-161) |
| An export | The organisation itself (D-110) | All its data; the floor still holds — no secrets, redacted values as redacted |
| The confirmation page | The person confirming (D-178) | Their rights |
| An operator | The login the organisation grants (D-176) | As any person |

What the address of a message shows to whoever carries it: [messages out and exports](#messages-out-and-exports), point 2.

1. **An agent in a chat with no workflow** sees what the person sees, **except the values of personal properties** (CONCEPT-20): those open to an agent only through a workflow whose "may see" names them — as personal data opens only when named (D-25; D-82, fence 5). Sending a salary or a diagnosis to an AI outside is the organisation's deliberate choice, not a side effect.
2. **An agent woken by a reaction** reads by **its workflow alone**, since the organisation it acts for holds rights to all its data (D-83, point 1) — not narrowed by the responsible person's rights, which change when that person changes. **The organisation's closings still hold for it**, as for every reader (D-186; D-82, point 3). **What the workflow may see is shown before installing, its personal properties shown apart** ([C10](c10-module-lifecycle.md#installing)).
3. **An application that shows data to many persons** (a parent portal, a public page) **reads as the person it serves**, who logs in — the application then a person's own application (D-174, point 6). An application reading as itself is an outside system: it receives only what read rules open to it, and a public page is such an application reading what is open to everyone. What it shows again to others is its own responsibility; the record of releases shows the personal values it received (D-186). **The read gate never hands its judging to an application.**
4. **The reader of a message is the recipient the mapping names** (D-81, D-186) — the supplier, for a purchase order sent over HTTP; the outside system it travels through is a channel, as an e-mail service is. For a service that acts for the organisation, such as Stripe, the recipient is that service's entity.
5. **An agent acts only on what it may see** (D-186): **an agent's action may only touch entities there for the agent**; the check is the write gate's, using the read gate's verdict through a declared door between components ([§2 main paths](../2-architecture.md#main-paths), rule 7); its detail (D-201): [C4](c4-write-gate.md#agents-and-workflows-at-the-gate), [C6](c6-doors-in.md#agents-at-work).

### The form of a read rule

*(D-181)* **The form is final and enters the specification** in [the graph's format](c2-model-store/12-module-text-format.md#the-read-rule); its meaning is in [the graph's read rules](c2-model-store/09-read-rules.md#read-rules). The standard leaves access rights out of its scope (`00-principles.md` §2) and its language has no reader, so the form is the system's; it is proposed to the standard once proven (CF-06). Its 23 holes ([the draft](../../test/Q-15-module-format/format.md#holes-of-the-read-rule)), sorted:

| Holes | Where |
|---|---|
| 1 – 5, 7, 18, 20 — the names of the two values; a list of properties; a rule opens what its module knows; a value only where its entity is there; "open to everyone"; concepts below; the time "as known at" given to no rule; the value stated by an example of the kind `compute` | Confirmed as drafted |
| 13 — a vendor keeping an ordinary property narrower than its concept | **A mark "opened only when named"** on the property card, set by its owner; personal properties always opened only when named |
| 19 — an example cannot say why a thing is closed | **A closed answer states its reason**: no opening, closed by a rule, or not there |
| 15 — a dead rule | A health measure, never a refusal ([C10](c10-module-lifecycle.md#quality)) |
| 16 — a computed property passing a personal value | D-160: the compiler refuses "not personal" there |
| 9, 10, 11 — the organisation's own modules; the reader of an agent with no person; a reader that is no entity | D-39 and [C10](c10-module-lifecycle.md#installing); [who reads](#who-reads) (D-180) |
| 6, 14, 21 — a rule that cannot tell; rules of several concepts together | [How it judges](#how-it-judges) (D-182) |
| 8 (traces), 12, 17 — how a trace shows closed parts; read rules on the model; an open reference to an entity not there | [What is released](#what-is-released-and-how) (D-183); the vocabulary of the meta view: [C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints) (D-203) |
| 22, 23 — a closed member of a group that repeats; the address of a message | [Messages out](#messages-out-and-exports) (D-184) |

**Details of the form** (D-186, [the format](c2-model-store/12-module-text-format.md#the-read-rule)):

1. A computed property that passes a value **opened only when named** on unchanged must carry the mark too — the compiler refuses it otherwise, as D-160 does for personal values.
2. An example of the kind `sees` may state `on_behalf_of` and `workflow`, and a closed answer the reason `floor`.
3. `question_time` for a history is each row's own valid time, for a range its start, as the standard reads `at` with a range.
4. **`and` and `or` are read from the left** (`form/06` §2.9): a side that cannot tell, written first, decides — the Studio advises writing the reader's side first, and **the gate never reorders a condition** (CF-47).
5. **A default rule opens the organisation's own entity to its members**, in the configuration layer, which may only grow (D-84) — without it a total of the organisation opened to all staff opens nothing ([the format](c2-model-store/12-module-text-format.md#the-read-rule), rule 4).

### How it judges

*(D-182)* Root question: **with the rules final, how does the gate decide yes or no — exactly, and the same way every time?**

**Kept:** two layers — before computing, on what a formula may read; after computing, per cell, on what it really read, stopping at a computed property of a module (D-107); readable = some rule opens it and the organisation does not close it (D-82, point 3); an agent judged twice, the person's rights ∩ the workflow ([who reads](#who-reads), D-83); in a scenario, the reader's rights ∩ its creator's (D-25).

1. **Rights are judged now, with the latest knowledge** — whatever the two times the question asks about. **One time of reading for one whole request**, so that a list is never judged under two states of rights. A right taken away holds at once: no one reads the past by asking "as known at" an old date. **A question at a past *R*:** its values are computed with the rules of then (D-101, point 4); **its rights are judged by the read rules installed now** (D-186). *For a message out*, the recipient's rights are judged **at the position of the decision to send**, as its content is computed (D-107, D-110), so that it can be produced again exactly. **Rights in a scenario are judged by the main kernel, at the real now**; a scenario's facts and clock never widen what anyone may see (D-188, [C5](c5-reactions-and-clock.md#the-clock-and-now)).
2. **A closing that cannot tell closes** — for every reader, also those it was not written about (D-104; [the format](c2-model-store/12-module-text-format.md#the-read-rule), rule 6). Nothing leaks because data is incomplete. Its side effect is made visible: **a warning of the Studio** where a closing reads a value that may be empty, and **a health measure** "closed because a rule cannot tell" ([C10](c10-module-lifecycle.md#quality)), so that an administrator sees it and fills the data or mends the rule.
3. **Rules of several concepts do not follow one another.** Opening a value never opens the entity it refers to; only what a rule opens is open (D-25). **An advice of the Studio**, found by examples, where a value is visible and the entity it refers to is not. How such a reference is shown: [what is released](#what-is-released-and-how) (D-183).

### What is released, and how

*(D-183)* Root question: **once the gate has decided, what exactly does the reader see — above all where something is closed?**

**Lists and counts range over what is there for the asker.** Two decisions meet here: existence follows the read rule of the concept, so an entity closed to a reader appears in no list (D-82, point 6); and an answer over part of the rows is never shown unmarked (D-102). So:

1. **A question from outside ranges only over the entities that are there for the asker** — as work lists filter before counting and before paging (D-119). What is there for the asker is **given by the read gate to the evaluator as part of the question** — the asker of door 1 ([C3](c3-evaluator.md#the-evaluators-doors)); the gate still changes no value (discipline 2) (D-186). **A computed property of a module is not narrowed**: it counts as one value under its own read rule (D-101, D-107), so a total the module opened on purpose — the number of all claims — is computed over all; **a free question identical to a computed property of a module is that property** (D-107, D-186). **Every answer states its scope, one of two, always:** "as far as you may see", or "the whole organisation, as the module opens it" — fixed by the kind of question, so neither reveals anything of what was left out (D-186).
2. In layer 2 of D-107, **"not answered" per cell is for a value closed on an entity that is there**; an entity not there for the asker is left out of what a question ranges over, never counted as read.
3. **A value only shown, or used** (D-186). A value a question only **shows** and the asker may not read is "closed to you" per cell; a value it **uses** — to compute, filter, or sort — that is wholly closed refuses the question at layer 1 (D-101, point 5; D-107).

**How what is closed appears:**

| What | Shown |
|---|---|
| A value closed on an entity that is there | **"Closed to you"** — never empty or 0 (D-25, D-102) |
| An entity not there for the reader | **The same answer as "no such entity"**: the reader never learns whether it does not exist or is closed (D-82, point 6) |
| An open reference to an entity not there (a class's teacher) | "Closed", without its identity |
| A trace | A closed part as "closed", without identity or value (D-25, D-103); a formula shown unless the model closes it, such as a private price formula (D-82, point 7) |
| The provenance of a fact | Its recorded time always; its actor only if the actor's entity is there for the reader, else "closed" |
| A file | Released whole if a fact in force that refers to it is readable by the reader (D-34, D-110) |
| The schema of the doors | A field appears for a reader if some rule **may** open it to that reader — as layer 1 judges what a formula may read (D-107, D-110); never a personal field for an agent with no workflow (D-186, [who reads](#who-reads), point 1) |
| Search | Matches only on values the reader may read (D-119) |
| A named reading *(D-198)* | **Judged as a free question**: every column and filter readable by its reader; no read rule of its own ([C6](c6-doors-in.md#reading-out)) |
| What refers to an entity *(D-198)* | Only the entities there for the reader ([C6](c6-doors-in.md#reading-out)) |
| Rejection records and error messages | Filtered as decided: entities, times, and values marked "closed to you"; a constraint's address and message stay (D-98) |
| The reason of an action *(D-207)* | Readable only where every fact of the action is: a reason is free text, and may hold a value. In the door "corrections", a correction of a value closed to the reader neither appears nor counts ([C6](c6-doors-in.md#closing)) |
| The handover list (D-176) | A part closed to the administrator marked "closed to you" — *D-354:* the list is shown, not confirmed; the confirmation is of ending the login |
| The model itself | By the defaults of D-82, point 7, through the meta view. Its vocabulary ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints), D-203): a part follows its whole, and a computed property's formula may be closed apart from the property |

**Inference by subtraction is not prevented** — a total open while nine of ten salaries are open reveals the tenth (D-103). Stated openly, as D-25 decided; module authors design what is readable by whom.

**Accepted and stated openly:** an open reference to an entity not there shows "closed", so it reveals that such an entity exists — the reference itself was opened by a rule (D-183, D-186). A person writing directly may tell "not there" from "closed" by a rejection (D-207) — stated openly, with a Studio warning ([§4](../4-cross-cutting.md#not-there-and-closed), D-221).

### Messages out and exports

*(D-184)* Root question: **when meaning leaves on the system's own initiative, who judges it, when, and what happens when a part is closed?**

**Kept:** the recipient is a reader, a system such as Stripe or a bank read by its own entity ([who reads](#who-reads), D-180); the content and the recipient's rights are judged **at the position of the decision to send** ([how it judges](#how-it-judges), D-182; D-107); **a part closed to the recipient: nothing is released**, the result recorded as a fact, the responsible person told (D-110); waking an agent carries only the task and its permission — not meaning, not judged (D-110, D-178); between two Unitis the receiving organisation is read as an outside system; an export read by the organisation itself, released whole on the approval recorded, the floor holding ([concept](#concept-and-boundaries), D-179).

1. **A group that repeats with a member closed: the whole message is not sent**, as for any closed part. A member is never left out silently — a supplier receiving four lines of five would take the order as whole. The author chooses the members in the formula of the content — only the items of that supplier — so that meaning stays in content, not in the gate.
2. **The address of a message is not judged as content.** It belongs to delivering: taken from the recipient's entity, given only to the channel the module names (D-27), and stated openly. The recipient knows their own address; whoever carries a message is not a reader, since doors carry (D-110). A property put in the path of a call is not the address — it is judged as a field (D-216). *Accepted and stated openly:* an outside carrier of a message — an e-mail service — sees its content and address, as the channel the module chose (D-186).
3. **The notice "not sent"** to the responsible person names **which fields were closed, by path, and why** — no opening, closed by a rule, or not there ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)) — **never their values**. It is itself meaning out, judged with the responsible person as reader.
4. **Notices of the system's own mechanisms to the organisation's own persons** — a workflow's summary to its responsible person (D-83, D-214), the notice "not sent", the list of things to handle (D-193) — **are released like answers**: closed parts marked "closed to you", never stopped (D-186). "Not sent" stays the rule for recipients outside (D-110), and a module's message to the organisation's own person follows "not sent" too: "released like an answer" is only for the notices of the system's own mechanisms (D-193, [C5 closing](c5-reactions-and-clock.md#closing)).
5. **The record of releases** ([concept](#concept-and-boundaries)): a message carrying personal values is recorded with its recipient as reader; **an export is one entry** — who approved it, up to which position, when — not one per value. A release recorded for a message that later fails stays; the failure is a fact of its own (D-22, D-186). The content is released **only after** the address, a test kernel's list, and the ceiling are checked, so **nothing is released for a message that will not leave** for a reason known before (D-215, [C11, the outgoing mapping](c11-doors-out.md#the-outgoing-mapping-and-its-content)).
6. **An export is handed to the person who approved it**, from their own door, and its entry names that person; who may approve is content (Permissions) (D-186).

### Speed

*(D-185)* Root question: **judging rights on every read adds work — how are the targets for reading still met?** The targets: a light read p99 ≤ 50 ms; a medium read, a page of a work list, and a search ≤ 300 ms; checking rights adds **at most 50%** to the cost of a read (criterion 6); the targets for reading count as met only after this design is measured (D-134) — [§6](../6-implementation.md#targets-and-failure-criteria).

| # | Principle |
|---|---|
| 1 | **The compiler sorts the rules.** A rule whose condition reads only the reader ("HR staff see every salary") is judged **once per request**; a rule that reads the entity ("a lead sees the salaries of the team") per entity — from what each rule reads, which the graph already gives (D-82, box c) |
| 2 | **The conditions are read from kept values**, through the evaluator's door for frozen rules (D-106, D-107), not computed from the facts |
| 3 | **An access path with the same answer may be used.** For "the claims this reader handles", the evaluator may take the claims that refer to the reader (kernel door 10, D-56) instead of judging 10,000 claims one by one. Choosing a path, **not translating a rule**: the evaluator alone computes, rules never translated (D-148) |
| 4 | **Kept values are shared**, since they are not filtered; **a result filtered for one reader is never reused for another** (D-25) |
| 5 | **Measured in implementation**, in the load test of the whole system ([§6](../6-implementation.md#testing)); the correctness of read rules by the system's conformance suite (D-132, D-135). No new prototype (D-149) |

1. **Verdicts are kept only within one request in v1** — one time of reading per request ([how it judges](#how-it-judges), point 1). A right taken away holds at once, and no derived store must be kept right. **If criterion 6 fails**, the first step is to keep, per reader, the verdicts of rules that read only the reader, refreshed when what they read changes — the evaluator already knows what changed (D-109).
2. **The record of releases is written before the answer leaves, in groups**, as the journal is ([C1 physical form](c1-kernel/05-physical-form.md#physical-form)): no personal value leaves without its entry. Only reads that carry personal values wait, for a few milliseconds. Not after the answer: a machine failing would lose the entries of the last moments, a gap for the audit of a clinic or an insurer.

### Closing

*(D-186)* Closed by a blind paper test of eight cases, their expected results written before and hidden, traced by a fresh agent from the specification and the standard's normative text — a nurse through an agent with no workflow, and through her own application (clinic); a claims handler counting open claims, the organisation's total, and another handler's claim (insurer); a closing that cannot tell (HR); a purchase order with one line the supplier does not supply (purchasing); a former lead asking the past, then an export (HR); a woken dunning agent reading an e-mail its responsible person may not read; a cost price opened only when named, a selling price computed from it, and another vendor's opening (inventory); a parent portal, a public website, and a request with no identity (school) — every outcome as expected, one of them ambiguous until a value only shown was told from one used ([what is released](#what-is-released-and-how), point 3). The gaps it found are decided in the sections above, marked D-186.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | Fourteen doors — to the doors in, presentation, identity, the write gate, the doors out, the module lifecycle, and the person who approves an export: [its doors](#its-doors) (D-352) |
| **Doors it uses** | **The evaluator (C3)**, doors 1, 2, 4, 5, 6 — ask, trace and explanation, compute a frozen rule (the content of a message, "does the condition still hold", the content of a document issued, D-354), when may this change ("valid until …"), run examples ([C3 doors](c3-evaluator.md#the-evaluators-doors)); C12 alone calls door 1 and 2. **The graph (C2)**, doors 21, 31, 33, 34, 35, 44 — the condition behind a proposal, outgoing mappings, the effective read rules per readable thing, a workflow's read limits, personal marks and "opened only when named" and file properties, what a free question may read ([C2 doors](c2-model-store/03-doors.md)). **The kernel (C1)**, doors 6, 7, 8, 10 — the stream of changes for an export, attachments, rejections, who refers to this entity ([C1 doors](c1-kernel/04-doors.md#doors)). **Identity (C7):** the reader — the answer of its door 1, carried by the doors in (D-172; [C7](c7-identity.md#its-doors)). **Reactions and clock (C5)**, door 1: the time of reading ([C5](c5-reactions-and-clock.md#its-doors)) |
| **What it keeps** | **The record of releases** of personal values, per organisation, in its folder ([C1 physical form](c1-kernel/05-physical-form.md#physical-form)) — not facts; read through a concept of the base module System; kept at erasure and unless a period is set (D-228, D-229); goes with an export. **Verdicts only within one request** (D-185). Read rules are not its own: content in the graph |
| **Kinds of action or forms it owns** | Kinds of action: none stated. **The form of a read rule** and its example of the kind `sees`, written in [the graph's format](c2-model-store/12-module-text-format.md#the-read-rule) (D-181, D-186). In the configuration layer (D-84, D-186): the concept of the record of releases, in the base module System, and the default rule opening the organisation's own entity to its members |
| **Codes of refusal** | `closed`; `closed_while_computing`, with C3 ([§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes)). The reasons of a closed answer in an example: `no_opening`, `closed_by`, `not_there`, `floor` ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)) |
| **Stages** ([§6](../6-implementation.md#stages)) | **1** — the parts of the read gate that the birth package's permissions need (D-322); **2** — read rules in full, both layers (D-322); **8** — the load test, in which its speed is measured (D-185), and export verified. Messages out, **4**; documents issued, **7**; the record of releases written from **1**, read in **8** (D-354); per door: [its doors](#its-doors) |
| **Tests** | The eight cases of the [closing](#closing); the correctness of read rules by the system's conformance suite (D-132, D-135) — the six documents of its conformance suite, with their examples of the kind `sees` ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)); its speed in the load test of the whole system ([§6](../6-implementation.md#testing)) |

#### Its doors

*(D-352)* Derived from the sections above, the texts of the components that call it, [§2 Main paths](../2-architecture.md#main-paths), and [§6 Stages](../6-implementation.md#stages) with [what stage 1 takes from later stages](../6-implementation.md#what-stage-1-takes-from-later-stages) (D-350); no new decision. Every door is given **the reader**, an entity from identity's door 1 ([C7](c7-identity.md#its-doors)), carried by the doors in, and reads **the time of reading** — C5's door 1 ([C5](c5-reactions-and-clock.md#its-doors)) — once per request ([how it judges](#how-it-judges), point 1); every release of a personal value is entered in the record of releases before it leaves ([speed](#speed), point 2).

| # | Door | Callers | Given → answered | First built in stage | From |
|---|---|---|---|---|---|
| | ***Readings*** | | | | |
| 1 | **Release a reading** | C6, for every door for reading — one entity and "what refers to it", a list of a concept, a named reading, a free question, search, explain, "valid until …", "does the condition still hold" on a proposal, the model through the meta view, examples run for the Studio and agents, "my task", "my list", "corrections", "repeated questions" ([C6](c6-doors-in.md#reading-out)); C13, every value, label, and row of a page, asked as the reader the page is for, a condition for showing judged as a free question ([§2](../2-architecture.md#main-paths), path 7) | The reading, its points of asking (*T*, *R*, "at least as of position *N*", the kernel), the reader → refused at layer 1 (`closed`) if what it uses is wholly closed; else the answer from C3 (doors 1, 2, 5, 6), ranging only over the entities there for the reader, a value only shown and closed "closed to you", a cell that read something closed "not answered" (`closed_while_computing`), its scope stated | **1** — rules over recorded values, the floor, the record of releases (D-350); **2** — read rules in full, both layers (D-322); the other kinds of reading in the stage of their capability ([§6 Stages](../6-implementation.md#stages), D-354) | D-107, D-110, D-183, D-186, D-198, D-252; [what is released](#what-is-released-and-how) |
| 2 | **The schema of the doors per reader** | C6, per request — the list of MCP tools and the OpenAPI document | The whole schema of a module set (C2 door 22), the reader → the part the reader sees: a field if some rule **may** open it to that reader; never a personal field for an agent with no workflow | **1** — the API and MCP generated, an agent reading through MCP (D-322) | D-110, D-183, D-186; [§2](../2-architecture.md#main-paths), path 2 |
| 3 | **Release a file** | C6, fetching a file; C13, a file in a page | A fingerprint, the reader → the file whole, fetched from the kernel (door 7), if a fact in force that refers to it is readable by the reader | **1** (D-354) | D-34, D-110, D-183, D-354 |
| 4 | **Filter an answer to a writer, or a rejection record** | C6 — the answer to a writer ([§2](../2-architecture.md#main-paths), path 1, step 10); the door "rejections" ([C6](c6-doors-in.md#agents-at-work)) | The answer the write gate gave, or a rejection record read from the kernel (door 8), the reader → entities, times, and values the reader may not read marked "closed to you"; a constraint's address and message stay, a value in its message judged as any meaning out | **1** — the answer to a writer, with the write gate's stages (D-322); the door "rejections", **3** (D-354) | D-98, D-160, D-201, D-354; [C4](c4-write-gate.md#rejections-answers-and-doors), points 4 and 6 |
| | ***To the components inside*** | | | | |
| 5 | **The impact report** | C10, before installing | The numbers of the impact (C3 door 7), the person installing → the report filtered for that person | **5** — installing with its reports (D-322) | D-105 – D-107; [C10](c10-module-lifecycle.md#installing) |
| 6 | **The confirmation page** | C7 | What is confirmed — one act, or a list of acts (D-280) — the person confirming as reader → the content shown, released whole; a part closed to them: the verdict `closed`, and identity refuses the confirmation. On the page of "erase a person", its recipients (door 14) | **1** — one act (D-341); **3** — a list (D-280) | D-173, D-178; [C7](c7-identity.md#a-persons-own-door), point 3 |
| 7 | **The handover list** | C7, on the page that ends a login | The person whose login ends, the administrator as reader → the approvals the person gave, the work they answer for, the versions they installed, their drafts — computed from facts; a part closed to the administrator "closed to you". *D-354:* shown, not confirmed — the confirmation is of ending the login | **3** — ending a login (D-343); it grows with the stages | D-94, D-169, D-176, D-354; [C7](c7-identity.md#the-life-of-an-identity), point 4 |
| 8 | **A passkey's name** | C7, when a passkey is registered | The person, as reader → the name the person's device shows, never kept by identity. *D-354:* a property in System, base-module content (D-343) | **1** — passkeys (D-343) | D-343, D-354; [C7](c7-identity.md#the-life-of-an-identity), point 2 |
| 9 | **Is this entity there for this agent** | C4, at stage 3 of its checks, for an agent's action or proposal | An entity — the subject of every fact, every entity referred to; not one the action creates — and the agent, its task, on whose behalf → there, or not there; an entity that does not exist counts as not there. C4 then refuses `not_there` | **3** — agents and workflows at the gate (D-322) | D-186, D-201, D-207; [§2](../2-architecture.md#main-paths), rule 7; [C4](c4-write-gate.md#agents-and-workflows-at-the-gate), point 9 |
| | ***Messages and documents out*** | | | | |
| 10 | **The recipient and address of a decision to send** | C11, first of its checks ([C11](c11-doors-out.md#the-outgoing-mapping-and-its-content), the order of the checks, check 1); *D-354:* C11's door 6, the organisation's administrators as recipients of the system's own e-mail ([C11](c11-doors-out.md#its-doors)) | A decision to send — its mapping or workflow, the entity it is about, its position (from C3 door 13) → the recipient's entity and the address, computed at the position of the decision (C3 door 4, from C2 door 31); **the address not judged as content**, given only for the channel the module names; or none, or not computable — C11 records "not sent" | **4** — the doors out (D-322) | D-184, D-209, D-215; [messages out](#messages-out-and-exports), point 2 |
| 11 | **The content of a decision to send** | C11, after its checks of a test kernel's list and the ceiling (checks 2, 3) | The decision and its recipient → each field computed as a frozen rule at the position of the decision, never cut, and judged with the recipient as reader (a property in the path of a call judged as a field): the content released; or `closed` — nothing released, the fields closed named by path and why, never their values; or "not sent", a field not computable. A workflow's `summary` to its responsible person: closed fields "closed to you", never stopped | **4** — the doors out (D-322) | D-110, D-184, D-186, D-216, D-226; [§2](../2-architecture.md#main-paths), path 6, step 2 |
| 12 | **The content of a document issued** | C13, for the action "issue", read through the evaluator's door 13 (D-354; [C13](c13-presentation/01-concept.md#its-doors), door 2) | The action — the view and its version, parameters, the position, the fields of prose — and its reader: the recipient; with none, the issuer; for a reaction with none, its responsible person → the content computed as a frozen rule at the position of the decision, never cut, released; a part closed: "not issued", naming the parts, never their values | **7** — documents issued (D-322) | D-252, D-273, D-298; [§2](../2-architecture.md#main-paths), path 8, step 2; [C13](c13-presentation/07-documents-issued.md#the-action-issue-and-its-reader) |
| | ***Whole items and the record*** | | | | |
| 13 | **Hand over an export** | The person who approved it, from their own door ([C7](c7-identity.md#a-persons-own-door)); which component carries it: not stated | The approval recorded, up to which position → the organisation's whole kernel, read through the kernel's stream of changes (door 6), the organisation as reader, the floor holding: no secret, a redacted value as redacted; the record of releases goes with it; **one entry** in the record — who approved, up to which position, when. "Give a person their data" handed over in the same way, one entry (D-228) | **8** — export verified (D-322); "give a person their data", **8** (D-354) | D-41, D-110, D-184, D-186, D-228, D-354; [C1 life cycle](c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| 14 | **Read the record of releases** | C6, a reader — by default the administrators; C7, the recipients on the page of "erase a person"; C13, the recipients of a document | A reading of its concept in the base module System, the reader → the entries the read rules open: the reader, the readable thing, the entity, the time | Written from **1** (D-350); read, **8** (D-354) | D-179, D-186, D-228, D-354; [concept](#concept-and-boundaries); [§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about), point 4 |

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of the read gate were decided outside this file. Not new decisions.

| Duty | Where decided |
|---|---|
| A read rule for everything readable; a summary open while its details are closed; traces filtered with "exists, but closed to you"; history, rejections, and scenarios follow the facts inside; a scenario inherits its creator's rights; inference not prevented; closed unless opened; personal data closed unless opened explicitly; agents with the narrowest rights; a result filtered for one reader never reused for another; the model read under the same rules | [§2 Read permissions](../2-architecture.md#read-permissions) (D-25) |
| Meaning goes out only through the read gate, to any reader; three crossings, each with one judge; doors carry and never judge meaning | [§2 Principles](../2-architecture.md#principles-and-invariants), I-B4 (D-107, D-110) |
| Its role and what it also owns: filtering traces, the narrowest rights for agents, alone calling the evaluator for meaning out, the content of outgoing messages, the schema per reader, files and rejection records, an export | [§2 Components](../2-architecture.md#components) (D-20, D-25, D-107, D-110) |
| The read path: "may this be asked at all", then filtering the result and the trace; free questions judged before computing; the schema of the doors per reader; files and rejection records fetched and released by it | [§2 Main paths](../2-architecture.md#main-paths), path 2 (D-100, D-107, D-110) |
| The content of a message computed at the position of the decision, as a frozen rule, judged with the recipient as reader; a closed part: nothing released | [§2 Main paths](../2-architecture.md#main-paths), path 6 (D-107, D-110) |
| "Does the condition still hold", when a proposal is read, asked of the evaluator by the read gate | [§2 Main paths](../2-architecture.md#main-paths), path 4 (D-85, D-110) |
| The form of a read rule: the reader and the time of the question; one rule per concept, personal properties named; three layers, only the organisation closes; rights judged when reading; a recipient is a reader; existence follows the concept; the model through the meta view; five fences | [C2 read rules](c2-model-store/09-read-rules.md#read-rules) (D-82) |
| An agent's "may see", enforced by the read gate | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| Files follow the read rules of the facts that refer to them; the Documents base module tells which property refers to a file | [C1 concept](c1-kernel/01-concept.md) (D-34); [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-85) |
| What the graph gives the read gate: the condition behind a proposal, the rules of messages, the effective read rules per readable thing, a workflow's read limits, personal marks and file properties, what a free question may read | [C2 doors](c2-model-store/03-doors.md) (doors 21, 31, 33, 34, 35, 44; D-90, D-110) |
| What a question may read; a refusal never empty or 0; a trace tagged per node with its readable thing; reading rights in two layers, per cell, stopping at a computed property of a module; a free question identical to a computed property judged by its rule; the impact report filtered for the person installing; doors 1, 2, 4, 5, and 6 | [C3](c3-evaluator.md#the-evaluators-doors) (D-101, D-102, D-103, D-107) |
| The answer to a writer and every reading of a rejection record filtered; a constraint's address and message stay | [C4 rejections](c4-write-gate.md#rejections-answers-and-doors) (D-98) |
| The kernel's doors it calls: the stream of changes for an export, attachments, rejections, who refers to this entity | [C1 doors](c1-kernel/04-doors.md#doors) (D-48, D-56, D-110) |
| An export: its reader the organisation itself; released on the approval recorded; passes whole; secrets never leave | [C1 life cycle](c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) (D-41, D-58, D-110) |
| The confirmation page released by the read gate with the person as reader; a part closed to them refuses the confirmation; an ended task reads nothing | [C7](c7-identity.md#a-persons-own-door) (D-173, D-178) |
| The speed of read rules measured when the read gate is designed; the targets for reading count as met only after that | [§6 Targets](../6-implementation.md#targets-and-failure-criteria) (D-134) |
