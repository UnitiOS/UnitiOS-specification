# C12 — Read gate

*Component file, started 30 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — the one way out for meaning, to any reader (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 2, steps 3 and 5; path 6, step 2. Its place in the order of work, after identity: D-91, D-170.*

## Specification

What is already decided of the read gate and not yet taken up by a part below stays where it was decided — [§2 Read permissions](../2-architecture.md#read-permissions) (D-25), [§2 Main paths](../2-architecture.md#main-paths) (D-107, D-110), [the graph's read rules](c2-model-store/09-read-rules.md#read-rules) (D-82), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere).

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

**A closed list of what passes it** — gathered from the decisions so far: values and their traces; reasons of rejection and error messages; rejection records; files; the model itself, through the meta view; the schema of the doors per reader; the content of outgoing messages; an export; the confirmation page (D-178); the impact report shown before installing; "does the condition still hold" when a proposal is read; "valid until …"; examples run for the Studio and agents; *D-205, a widening named openly:* the counts of the shapes of free questions, released only to a reader who may read all a shape names ([C6](c6-doors-in.md#the-learning-loop)) — corrections are facts and pass as facts. **A new kind enters only as a widening, named openly.**

**Seven disciplines**

| # | Discipline |
|---|---|
| 1 | **One judge, every way out.** No meaning leaves to a reader outside except through it ([§2 main paths](../2-architecture.md#main-paths), rule 1) |
| 2 | **It changes no result.** It releases or withholds; it never changes a value (D-82, fence 1). *D-186:* what is there for the asker is an input of the question, not a filtering ([closing](#closing), gap 1) |
| 3 | **Closed unless opened.** A rule that cannot tell means closed (D-25, D-104) |
| 4 | **Never silent.** What is withheld is never shown as empty or 0 (D-25, D-102) |
| 5 | **One reader, one judgement.** A result released to one reader is never reused for another (D-25) |
| 6 | **It reads no clock.** It gives the time of reading to the rules (D-82, fence 3) |
| 7 | **Meaning only.** A refusal for a mechanism — no login, a rate limit, a size — stays the doors' ([§2 main paths](../2-architecture.md#main-paths), rule 3) |

**A floor that never depends on content** — code, true whatever modules are installed: **secrets never leave**; **a redacted value never leaves**; **an ended task reads nothing** (D-178); **read rules that cannot be loaded close everything.**

**No hidden reader above the rules.** No role, the administrator included, reads all data by default. Against an organisation locking itself out of its own data: **an administrator can always read the read rules in force and change them through the module lifecycle** — a widening of access is then an installation, recorded as a fact and shown as a change of behaviour before installing (D-82, D-167) — **not the data itself**; and the organisation can always take **an export** of its whole kernel on an approval (D-41, D-110).

**The record of releases.** Every release of a **personal value** (CONCEPT-20) is recorded: the reader, the readable thing, the entity it belongs to, and the time. **Not facts** — an answer to a request is not recorded as testimony ([§2 main paths](../2-architecture.md#main-paths), rule 4); kept by the read gate in the organisation's folder ([C1 physical form](c1-kernel/05-physical-form.md#physical-form)); ~~redacted with the person's erasure~~ — *changed by D-228:* **kept at the person's erasure**, since its entries hold no value, and shown on the page of the erasure as its recipients ([§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)); **read only through the read gate**, under read rules. Not every release is recorded: at the insurer's 3 – 10 million reads a day it would be too heavy (D-114). *D-184:* an export is one entry ([messages out and exports](#messages-out-and-exports)). Its cost per reading is measured in [part G](#discussion-plan) — *D-185:* written before the answer leaves, in groups ([speed](#speed)).

### Who reads

*(D-180)* Root question: **for every release, who is the reader, and whose rights is it judged by?** **The reader is the party that will see the meaning** — always **one entity** in the kernel; **there is no anonymous reader**, as there is no request without an identity ([C7](c7-identity.md#who-comes), D-174, point 8).

| Who receives | The reader | Judged by |
|---|---|---|
| A person, through their own application | That person | Their rights |
| An agent used by a person in a chat | The agent, on behalf of that person | The person's rights ∩ the workflow (D-83); with no workflow, below |
| An agent woken by a reaction | The agent, on behalf of the organisation | Below |
| An outside system that reads (an accounting system) | Its own entity (D-81, D-174) | What read rules open to it |
| The recipient of a message (a customer, the doctor on duty) | That recipient (D-82, point 5) | Their rights; a part closed to them: the message is not sent (D-110) |
| A message to **a system** (Stripe, a bank) | **The entity of the outside system it goes to** — *made precise by D-186:* the recipient the mapping names; a system it only travels through is a channel ([closing](#closing), gap 6) | What read rules open to it: the module that sends must open the content to it, or nothing is sent (D-25, D-161) |
| An export | The organisation itself (D-110) | All its data; the floor still holds — no secrets, redacted values as redacted |
| The confirmation page | The person confirming (D-178) | Their rights |
| An operator | The login the organisation grants (D-176) | As any person |

What the address of a message shows to whoever carries it is [part F](#discussion-plan).

1. **An agent in a chat with no workflow** sees what the person sees, **except the values of personal properties** (CONCEPT-20): those open to an agent only through a workflow whose "may see" names them — as personal data opens only when named (D-25; D-82, fence 5). Sending a salary or a diagnosis to an AI outside is the organisation's deliberate choice, not a side effect. *Changes* "with no workflow, the person's own rights" ([C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows), D-83, point 5).
2. **An agent woken by a reaction** reads by **its workflow alone**, since the organisation it acts for holds rights to all its data (D-83, point 1) — not narrowed by the responsible person's rights, which change when that person changes. **What the workflow may see is shown before installing, its personal properties shown apart** ([C10](c10-module-lifecycle.md#installing)).
3. **An application that shows data to many persons** (a parent portal, a public page) **reads as the person it serves**, who logs in — the application then a person's own application (D-174, point 6). An application reading as itself is an outside system: it receives only what read rules open to it, and a public page is such an application reading what is open to everyone. What it shows again to others is its own responsibility; the record of releases shows the personal values it received (*D-186*). **The read gate never hands its judging to an application.**

### The form of a read rule

*(D-181)* **The form is final and enters the specification** in [the graph's format](c2-model-store/12-module-text-format.md#the-read-rule); its meaning is in [the graph's read rules](c2-model-store/09-read-rules.md#read-rules). Its 23 holes ([the draft](../../test/Q-15-module-format/format.md#holes-of-the-read-rule)), sorted:

| Holes | Where |
|---|---|
| 1 – 5, 7, 18, 20 — the names of the two values; a list of properties; a rule opens what its module knows; a value only where its entity is there; "open to everyone"; concepts below; the time "as known at" given to no rule; the value stated by an example of the kind `compute` | Confirmed as drafted |
| 13 — a vendor keeping an ordinary property narrower than its concept | **A mark "opened only when named"** on the property card, set by its owner; personal properties always opened only when named |
| 19 — an example cannot say why a thing is closed | **A closed answer states its reason**: no opening, closed by a rule, or not there |
| 15 — a dead rule | A health measure, never a refusal ([C10](c10-module-lifecycle.md#quality)) |
| 16 — a computed property passing a personal value | Already decided by D-160: the compiler refuses "not personal" there |
| 9, 10, 11 — the organisation's own modules; the reader of an agent with no person; a reader that is no entity | Already answered: D-39 and [C10](c10-module-lifecycle.md#installing); [who reads](#who-reads) (D-180) |
| 6, 14, 21 — a rule that cannot tell; rules of several concepts together | [Part D](#discussion-plan) |
| 8 (traces), 12, 17 — how a trace shows closed parts; read rules on the model; an open reference to an entity not there | [Part E](#discussion-plan) — *decided by D-183* ([what is released](#what-is-released-and-how)); the vocabulary of the meta view with the graph's part D — *decided by D-203* ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)) |
| 22, 23 — a closed member of a group that repeats; the address of a message | [Part F](#discussion-plan) — *decided by D-184* ([messages out](#messages-out-and-exports)) |

### How it judges

*(D-182)* Root question: **with the rules final, how does the gate decide yes or no — exactly, and the same way every time?**

**Kept:** two layers — before computing, on what a formula may read; after computing, per cell, on what it really read, stopping at a computed property of a module (D-107); readable = some rule opens it and the organisation does not close it (D-82, point 3); an agent judged twice, the person's rights ∩ the workflow ([who reads](#who-reads), D-83); in a scenario, the reader's rights ∩ its creator's (D-25).

1. **Rights are judged now, with the latest knowledge** — whatever the two times the question asks about. **One time of reading for one whole request**, so that a list is never judged under two states of rights. A right taken away holds at once: no one reads the past by asking "as known at" an old date. *For a message out*, the recipient's rights are judged **at the position of the decision to send**, as its content is computed (D-107, D-110), so that it can be produced again exactly. Who owns "now" in a scenario with a simulated clock stays with reactions and clock — *answered by D-188:* **rights in a scenario are judged by the main kernel, at the real now**; a scenario's facts and clock never widen what anyone may see ([C5](c5-reactions-and-clock.md#the-clock-and-now)).
2. **A closing that cannot tell closes** — for every reader, also those it was not written about (D-104; [the format](c2-model-store/12-module-text-format.md#the-read-rule), rule 6). Nothing leaks because data is incomplete. Its side effect is made visible: **a warning of the Studio** where a closing reads a value that may be empty, and **a health measure** "closed because a rule cannot tell" ([C10](c10-module-lifecycle.md#quality)), so that an administrator sees it and fills the data or mends the rule.
3. **Rules of several concepts do not follow one another.** Opening a value never opens the entity it refers to; only what a rule opens is open (D-25). **An advice of the Studio**, found by examples, where a value is visible and the entity it refers to is not. How such a reference is shown is [part E](#discussion-plan).

### What is released, and how

*(D-183)* Root question: **once the gate has decided, what exactly does the reader see — above all where something is closed?**

**Lists and counts range over what is there for the asker.** Two earlier decisions meet here: existence follows the read rule of the concept, so an entity closed to a reader appears in no list (D-82, point 6); and an answer over part of the rows is never shown unmarked (D-102). So:

1. **A question from outside ranges only over the entities that are there for the asker** — as work lists filter before counting and before paging (D-119) — and **every answer states its scope, "as far as you may see", always**: since it is always there, it reveals nothing of what was left out. **A computed property of a module is not narrowed**: it counts as one value under its own read rule (D-101, D-107), so a total the module opened on purpose — the number of all claims — is computed over all.
2. *Sharpens layer 2 of D-107:* **"not answered" per cell is for a value closed on an entity that is there**; an entity not there for the asker is left out of what a question ranges over, never counted as read.

**How what is closed appears:**

| What | Shown |
|---|---|
| A value closed on an entity that is there | **"Closed to you"** — never empty or 0 (D-25, D-102) |
| An entity not there for the reader | **The same answer as "no such entity"**: the reader never learns whether it does not exist or is closed (D-82, point 6) |
| An open reference to an entity not there (a class's teacher) | "Closed", without its identity |
| A trace | A closed part as "closed", without identity or value (D-25, D-103); a formula shown unless the model closes it, such as a private price formula (D-82, point 7) |
| The provenance of a fact | Its recorded time always; its actor only if the actor's entity is there for the reader, else "closed" |
| A file | Released whole if a fact in force that refers to it is readable by the reader (D-34, D-110) |
| The schema of the doors | A field appears for a reader if some rule **may** open it to that reader — as layer 1 judges what a formula may read (D-107, D-110); *D-186:* never a personal field for an agent with no workflow ([who reads](#who-reads), point 1) |
| Search | Matches only on values the reader may read (D-119) |
| A named reading *(D-198)* | **Judged as a free question**: every column and filter readable by its reader; no read rule of its own ([C6](c6-doors-in.md#reading-out)) |
| What refers to an entity *(D-198)* | Only the entities there for the reader ([C6](c6-doors-in.md#reading-out)) |
| Rejection records and error messages | Filtered as decided: entities, times, and values marked "closed to you"; a constraint's address and message stay (D-98) |
| The reason of an action *(D-207)* | Readable only where every fact of the action is: a reason is free text, and may hold a value. In the door "corrections", a correction of a value closed to the reader neither appears nor counts ([C6](c6-doors-in.md#closing)) |
| The handover list (D-176) | A part closed to the administrator marked "closed to you" |
| The model itself | By the defaults of D-82, point 7, through the meta view. *Its vocabulary decided by D-203* ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)): a part follows its whole, and a computed property's formula may be closed apart from the property |

**Inference by subtraction is not prevented** — a total open while nine of ten salaries are open reveals the tenth (D-103). Stated openly, as D-25 decided; module authors design what is readable by whom.

### Messages out and exports

*(D-184)* Root question: **when meaning leaves on the system's own initiative, who judges it, when, and what happens when a part is closed?**

**Kept:** the recipient is a reader, a system such as Stripe or a bank read by its own entity ([who reads](#who-reads), D-180); the content and the recipient's rights are judged **at the position of the decision to send** ([how it judges](#how-it-judges), D-182; D-107); **a part closed to the recipient: nothing is released**, the result recorded as a fact, the responsible person told (D-110); waking an agent carries only the task and its permission — not meaning, not judged (D-110, D-178); between two Unitis the receiving organisation is read as an outside system; an export read by the organisation itself, released whole on the approval recorded, the floor holding ([concept](#concept-and-boundaries), D-179).

1. **A group that repeats with a member closed: the whole message is not sent**, as for any closed part. A member is never left out silently — a supplier receiving four lines of five would take the order as whole. The author chooses the members in the formula of the content — only the items of that supplier — so that meaning stays in content, not in the gate.
2. **The address of a message is not judged as content.** It belongs to delivering: taken from the recipient's entity, given only to the channel the module names (D-27), and stated openly. The recipient knows their own address; whoever carries a message is not a reader, since doors carry (D-110). *D-216:* a property put in the path of a call is not the address — it is judged as a field. *Answers hole 23 of [the draft](../../test/Q-15-module-format/format.md#holes-of-the-read-rule).*
3. **The notice "not sent"** to the responsible person names **which fields were closed, by path, and why** — no opening, closed by a rule, or not there ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)) — **never their values**. It is itself meaning out, judged with the responsible person as reader.
4. **The record of releases** ([concept](#concept-and-boundaries)): a message carrying personal values is recorded with its recipient as reader; **an export is one entry** — who approved it, up to which position, when — not one per value. *D-186:* a release recorded for a message that later fails stays; the failure is a fact of its own (D-22). *D-215:* the content is released **only after** the address, a test kernel's list, and the ceiling are checked, so **nothing is released for a message that will not leave** for a reason known before ([C11 closing](c11-doors-out.md#closing), point 4).

### Speed

*(D-185)* Root question: **judging rights on every read adds work — how are the targets for reading still met?** The targets: a light read p99 ≤ 50 ms; a medium read, a page of a work list, and a search ≤ 300 ms; checking rights adds **at most 50%** to the cost of a read (criterion 6); the targets for reading count as met only after this design is measured (D-134) — [§6](../6-implementation.md#targets-and-failure-criteria).

| # | Principle |
|---|---|
| 1 | **The compiler sorts the rules.** A rule whose condition reads only the reader ("HR staff see every salary") is judged **once per request**; a rule that reads the entity ("a lead sees the salaries of the team") per entity — from what each rule reads, which the graph already gives (D-82, box c) |
| 2 | **The conditions are read from kept values**, through the evaluator's door for frozen rules (D-106, D-107), not computed from the facts |
| 3 | **An access path with the same answer may be used.** For "the claims this reader handles", the evaluator may take the claims that refer to the reader (kernel door 10, D-56) instead of judging 10,000 claims one by one. Choosing a path, **not translating a rule**: the evaluator alone computes, rules never translated (D-148) |
| 4 | **Kept values are shared**, since they are not filtered; **a result filtered for one reader is never reused for another** (D-25) |
| 5 | **Measured in implementation**, in the load test of the whole system ([§6](../6-implementation.md#testing)); the correctness of read rules by the system's conformance suite (D-132, D-135). No new prototype now (D-149) |

1. **Verdicts are kept only within one request in v1** — one time of reading per request ([how it judges](#how-it-judges), point 1). A right taken away holds at once, and no derived store must be kept right. **If criterion 6 fails**, the first step is to keep, per reader, the verdicts of rules that read only the reader, refreshed when what they read changes — the evaluator already knows what changed (D-109).
2. **The record of releases is written before the answer leaves, in groups**, as the journal is ([C1 physical form](c1-kernel/05-physical-form.md#physical-form)): no personal value leaves without its entry. Only reads that carry personal values wait, for a few milliseconds. Not after the answer: a machine failing would lose the entries of the last moments, a gap for the audit of a clinic or an insurer.

### Closing

*(D-186, 30 Nov 2026)* By the plan's closing: a blind paper test, a consistency check, and a comparison with the plan ([CLAUDE.md](../../CLAUDE.md) §8, rules 11 and 14).

**The blind paper test.** Eight cases, their expected results written before the test and hidden: a nurse through an agent with no workflow, and through her own application (clinic); a claims handler counting open claims, the organisation's total, and another handler's claim (insurer); a closing that cannot tell (HR); a purchase order with one line the supplier does not supply (purchasing); a former lead asking the past, then an export (HR); a woken dunning agent reading an e-mail its responsible person may not read; a cost price opened only when named, a selling price computed from it, and another vendor's opening (inventory); a parent portal, a public website, and a request with no identity (school). A fresh agent traced them by a copy of the specification and the standard's normative text. **Every outcome was the expected one**, one of them ambiguous (gap 2 below), and the three gaps expected were found. It reported **33 findings**.

| Sort | Count | What was done |
|---|---|---|
| **Texts unclear or left behind**, the answer following the decisions | 13 | Fixed in their places, marked D-186 — among them: "not every release is recorded"; "shown apart", not "excluded"; the closed list of meaning out in §2 completed; the mark "opened only when named" in the graph's door 35; the schema hiding personal fields from an agent with no workflow; the record shows the personal values an application received; D-180 marked in the graph's read rules; a release recorded for a message that later fails stays, the failure a fact of its own |
| **Gaps decided** | 17, in 9 groups | Below |
| **Promises** of components not designed | 3 | In their notes: C6 (an identifier that does not exist answered exactly as an entity not there), C5 (who is told when a reaction's message is not sent, and by which channel; "now" as the time of reading) |

**The gaps decided:**

1. **Narrowing is an input, not a filtering.** What is there for the asker is **given by the read gate to the evaluator as part of the question** — the asker of door 1 ([C3](c3-evaluator.md#the-evaluators-doors)); the gate still changes no value (discipline 2). **A free question identical to a computed property of a module is that property** (D-107): computed over all, under its own rule. **Every answer states its scope, one of two, always:** "as far as you may see", or "the whole organisation, as the module opens it" — fixed by the kind of question, so neither reveals anything.
2. **A value only shown, or used.** A value a question only **shows** and the asker may not read is "closed to you" per cell; a value it **uses** — to compute, filter, or sort — that is wholly closed refuses the question at layer 1 (D-101, point 5; D-107).
3. **A question at a past *R*:** its values are computed with the rules of then (D-101, point 4); **its rights are judged by the read rules installed now** — rights are a matter of the present ([how it judges](#how-it-judges), point 1).
4. **The organisation's closings hold for every reader**, a woken agent reading by its workflow alone included (D-82, point 3).
5. **Notices to the organisation's own persons** — a workflow's summary to its responsible person (D-83), the notice "not sent" (D-184) — **are released like answers**: closed parts marked "closed to you", never stopped. "Not sent" stays the rule for recipients outside (D-110). *Sharpened by D-193:* a module's message to the organisation's own person follows "not sent" too; "released like an answer" is only for the notices of the system's own mechanisms ([C5 closing](c5-reactions-and-clock.md#closing)).
6. **The reader of a message is the recipient the mapping names** (D-81) — the supplier, for a purchase order sent over HTTP; the outside system it travels through is a channel, as an e-mail service is. For a service that acts for the organisation, such as Stripe, the recipient is that service's entity. *Makes precise* [who reads](#who-reads).
7. **The form of a read rule** ([the format](c2-model-store/12-module-text-format.md#the-read-rule)): (a) a computed property that passes a value **opened only when named** on unchanged must carry the mark too — the compiler refuses it otherwise, as D-160 does for personal values; (b) an example of the kind `sees` may state `on_behalf_of` and `workflow`, and a closed answer the reason `floor`; (c) `question_time` for a history is each row's own valid time, for a range its start, as the standard reads `at` with a range; (d) **`and` and `or` are read from the left** (`form/06` §2.9): a side that cannot tell, written first, decides — the Studio advises writing the reader's side first, and **the gate never reorders a condition** (CF-47).
8. **The record of releases** is read through **a concept of the base module System**, so that read rules apply to it — by default open to administrators only; ~~its entries about a person are removed with that person's erasure~~ — *changed by D-228:* **kept**, holding no value; *D-229:* kept unless the organisation sets a period, a setting ([§4](../4-cross-cutting.md#how-long-things-are-kept)); **it goes with an export**. An export is handed to **the person who approved it**, from their own door, and its entry names that person; who may approve is content (Permissions).
9. **An agent acts only on what it may see** — *a widening, named openly*, since it touches the write gate, closed (D-99): **an agent's action may only touch entities there for the agent**; the check is the write gate's, using the read gate's verdict through a declared door between components (§2 main paths, rule 7); its detail with the graph's part D — *detailed by D-201* ([C4](c4-write-gate.md#agents-and-workflows-at-the-gate), [C6](c6-doors-in.md#agents-at-work)). Answers the promise of D-161, "beyond only the subject of the task" (D-159).

**Accepted and stated openly:** an open reference to an entity not there shows "closed", so it reveals that such an entity exists — the reference itself was opened by a rule (D-183); an outside carrier of a message — an e-mail service — sees its content and address, as the channel the module chose.

**Compared with the plan:** every decision falls within parts A – G, except gap 9, named as widening when proposed. Added to the configuration layer, which may only grow (D-84): the concept of the record of releases, and a default rule opening the organisation's own entity to its members — without it a total of the organisation opened to all staff opens nothing (fmt rule 4). **The read gate is closed.**

**Widened by C13** ([part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279): nothing judged differently — a signal "changed" carries no content; search over clauses read through the meta view's rules; a refusal names a part, never a closed value.

## Open

No open question is held here yet.

### Discussion plan

Agreed by Fareza on 30 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard leaves access rights out of its scope (`00-principles.md` §2) and its language has no reader, so the choices here are the system's; the form of a read rule is proposed to the standard once proven (CF-06). **Boundary:** the read gate decides every release of meaning out; it does not compute (C3), recognise who comes (C7), build the whole schema of the doors (C6), deliver (C11), decide what fires (C5), or judge writing (C4). **Touched only at its boundary:** the MCP tools and how an agent's identity limits them — Q-13, with C6 and C7 (*answered by D-200*, [C6](c6-doors-in.md#mcp-tools)); which form of the model is given to agents — Q-03, the graph's part D (*answered by D-202*, [C6](c6-doors-in.md#the-form-of-the-model-for-agents)); who owns "now" — C5.

Part C was placed right after parts A and B at Fareza's agreement: the parts after it rest on the form of a read rule being final.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-179)**; see [Specification](#concept-and-boundaries) |
| **B. Who reads** | **Decided (D-180)**; see [Specification](#who-reads) |
| **C. The form of a read rule, made final** | **Decided (D-181)**; see [Specification](#the-form-of-a-read-rule) |
| **D. How it judges** | **Decided (D-182)**; see [Specification](#how-it-judges) |
| **E. What is released, and how** | **Decided (D-183)**; see [Specification](#what-is-released-and-how) |
| **F. Messages out and exports** | **Decided (D-184)**; see [Specification](#messages-out-and-exports) |
| **G. Speed** | **Decided (D-185)**; see [Specification](#speed) |
| **Closing** | **Done (D-186)**; see [Closing](#closing) |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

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

### From the architecture discussion

The notes moved from §2 when this file was created were all taken up by parts A – G and the closing (D-179 – D-186) and are removed. What the read gate's design leaves to others is in their notes: C5 in [its file](c5-reactions-and-clock.md#notes), C6 in [its file](c6-doors-in.md#notes), and C11 in [its file](c11-doors-out.md#notes); the graph's part D in [C6's discussion plan](c6-doors-in.md#discussion-plan), as its part G; §4 below.

- **For §4 (cross-cutting):** protecting the record of releases, and a person writing directly telling "not there" from "closed" (D-207) — *moved to §4 when its file was created (5 Dec 2026), and decided there:* the record of releases guarded with the backups ([D-219](../4-cross-cutting.md#backups-at-rest-and-raw-access)); "not there" and "closed" stated openly, with a Studio warning ([D-221](../4-cross-cutting.md#not-there-and-closed)).
