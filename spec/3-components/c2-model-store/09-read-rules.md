# C2 — Model store (the graph): Read rules

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Read rules

*(D-82)* Root question: **who may know what?** The graph states what is true; a read rule states who may know it. Three axes: **who** — a person, an agent acting for a person, an outside system, the recipient of a message; **what** — a property, a computed value, part of a trace, a file, the existence of an entity, the model itself; **when** — a reader's rights are judged when reading, while the data may be of another time (an auditor reading last year's salaries). **Not read rules:** permission to write (constraints), logging in (C7), preventing inference from open data (not promised, D-25).

Read rules are used far beyond a reading screen — the main read path (§2, main path 2: C7 recognises the reader, C12 asks "may this be asked", C3 computes everything, C12 filters the result and its trace); agents with the narrowest rights (D-26); outgoing messages to their recipients (D-80, D-81); rejection messages to their writer (values in messages, D-78); scenarios, which inherit their creator's rights; files, which follow the facts that refer to them (D-34); the existence of entities in kernel door 10 (D-56); the stream of changes; and the model itself. The components that enforce them (C12, C7, C3, C6, C11, C5, C10; *since D-110*, C12 alone judges meaning out, to every reader) are not designed yet, so this decides **the form, and what they need from the graph** (CLAUDE.md §8.12).

**Kept:** D-25 in full — a read rule for everything readable; a summary may be open while its details are closed; traces filtered with a mark "exists, but closed to you"; history, rejections, and scenarios follow the facts inside; closed unless opened, with defaults in every module; personal data closed unless opened explicitly; agents with the narrowest rights; C3 reads everything and C12 filters the output, error messages included; a result filtered for one reader is never reused for another; the form proven in v1 first (CF-06).

**Holes:** the standard governs no access rights (`00-principles.md` §2) and its language has no "reader"; one rule per property would multiply rules; modules of many authors can conflict; the time at which a reader's rights are judged; recipients who are not users; the existence of an entity; the model itself (Q-28).

**The form**

| Part | Content | Example |
|---|---|---|
| **Card** | Address, label, definition | "A manager sees the salaries of their team" |
| **Applies to** | A **concept** (all its properties at once), or one **property** or computed value | `Employee.salary` |
| **Opens or closes** | Most rules open; closing only in the organisation's own modules | opens |
| **Condition** | A yes/no rule in the ordinary language, with two new values usable **only in read rules**: **the reader** and **the time of the question** | the employee's department is led by the reader |

1. **The reader** is an entity — a person, an agent, an outside system, or a message's recipient; its roles are read from ordinary facts, as constraints read the actor's position. For an agent acting for a person, C12 judges twice: the rule must hold **for the person**, and the agent's workflow must allow it — the narrowest rights (D-26). *Made precise by D-180:* with no workflow, never personal values; a woken agent by its workflow alone ([C12](../c12-read-gate.md#who-reads)).
2. **One rule per concept covers all its properties**; a rule per property only where it must differ. **Exception:** properties marked as personal data are **not opened** by a rule for their concept; each must be named (D-25).
3. **Combining rules from many modules, in three layers:** (1) the owner of a concept or property opens, as its default; (2) other modules **add openings** — openings on another owner's content are **shown apart at installing**; (3) **the organisation's own modules** (its application and private modules) add openings **and may close**, and a closing wins over every opening. **Readable = some rule opens it, and the organisation does not close it.** Vendors cannot close each other, so they never conflict; the organisation keeps the last word on its own data.
4. **Rights are judged at the time of reading** — the reader's current position. An author who wants otherwise uses the time of the question: "the current manager sees the whole history of their team" reads the department now; "a former manager still sees the salaries of their own period" reads it at the time of the question. C12 gives the time of reading, so a rule never reads the clock.
5. **A recipient is a reader**, with no special case: "a customer may see their own invoices" — the invoice's customer is the reader. The same rule is ready for customer and parent portals later.
6. **Existence follows the read rule of the concept.** An entity whose concept is closed to a reader appears in no list, door 10 included; inside the trace of a value the reader may read, its part shows only as "closed", without its identity.
7. **The model itself** (answers Q-28): no new form — the content of modules is already entities in the **meta view** (D-73), so the same read rules apply to it. Defaults: community modules are open to everyone; private modules are open to the organisation's members and closed to outside parties and their agents; the organisation may close parts, such as a price formula. A result can still be computed for a reader without showing the rule.

**Five fences:** (1) **changes no result** — C3 computes everything; read rules only filter the output (*D-186:* for a question from outside, what is there for the asker is an input of the question, [C12](../c12-read-gate.md#closing)); (2) **filters every way out** — values, traces, error messages, rejection messages, outgoing messages, and lists of entities; (3) **does not read the clock** — the time of reading is given by C12; (4) **no code** — the ordinary language plus two values; (5) **personal data opens only when named**.

**Four boxes.** (a) **Text:** the card, what it applies to, opens or closes, and the condition as a formula tree. (b) **Check:** by the compiler — the condition is yes/no; the reader and the time of the question appear only in read rules; what is named exists; **closing rules only in the organisation's own modules**; an opening for a concept does not open its personal properties. Studio warning: a concept of the module that no rule opens to anyone. Per set, at installing: openings on another owner's content and openings of personal data shown apart. Against the previous version: changed openings or closings reported as behaviour changes — who may see what changes too. (c) **Structure, per set:** for every readable thing (concept, property, computed value, part of the model), its **effective rules** — the openings of all installed modules plus the organisation's closings; the personal properties; and **what each rule reads**, so that a change of position changes rights at once. (d) **Doors:** C12 — the effective rules per thing, ready to judge; C3 — which part of a trace belongs to which thing; C6 — **a schema per reader**, so an agent sees only the tools and fields it may read (*changed by D-110:* C6 builds the whole schema, C12 decides which part each reader sees); C11 and C5 — rules for recipients (*changed by D-110:* C12, since a recipient is a reader); C10 — openings shown at installing; C9 — what rules read, for changes of position (C3 since D-109); agents and people — "who may see this?" and "what may I see?".

**The kind of example "sees or not"** (D-77, gap 1): starting facts, a reader, and a question (entity, property, the two times, the time of reading) → **visible** or **closed**, and for a trace, which parts are closed; a variant for recipients: which parts a message to recipient *Y* holds.

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | HR and payroll | The HR module opens salaries to HR staff; the payroll module opens them to finance; the organisation closes directors' salaries to finance | ✓ All three layers; salary is personal, so both openings name it |
| 2 | Clinic | An e-mail with a critical lab result to the doctor on duty | ✓ *Found:* a message holding a part closed to its recipient makes no sense with "closed" inside it → **such a message is not sent**; the failure is recorded as a fact and the responsible person told → C11 (decided by D-110: C12 releases nothing; the result recorded) |
| 3 | Purchasing | The purchasing agent acting for Budi, who works in HR | ✓ Budi may see salaries, but the agent's workflow covers purchasing only, so the agent cannot, and its MCP tools hold no salary fields |
| 4 | School | Parents see their child's grades; teachers see their classes | ✓ Other pupils do not even appear; a current teacher sees the class's whole history, a former teacher their own period, through the time of the question |
| 5 | Sales | Nusantara's price formula in a private module | ✓ Sales staff do not see the formula but get the computed price, the formula shown as "closed" in the trace; an outside party's agent cannot read the private model; community modules stay open |

Three goal questions: **held?** employees, managers, agents, outside systems, recipients, parents and customers (portals), auditors reading the past, and the model itself; preventing inference is deliberately not promised; **easy?** one rule per concept; modules arrive with sensible defaults; the organisation writes only its exceptions, closing included; anyone can ask "who may see this?"; **impact?** access to data and to logic is governed by one form — readable, proved by examples, its changes seen before installing; an agent never sees more than its person; portals need no new mechanism. Answers Q-08 for the form (C12 keeps its enforcement) and Q-28.

**The form made final** *(D-181)*, with the design of the read gate: [the format](12-module-text-format.md#the-read-rule). Point 2 sharpened: a rule for a concept opens only the properties its module knows, and not those **opened only when named** — a mark the owner of a property may set, personal properties always among them; a closed answer in an example states its reason.

**Deferred:** a message holding a closed part is not sent → C11 (decided by D-110: C12 releases nothing, the result is recorded; [§2, main path 6](../../2-architecture.md#main-paths)); the speed of filtering large reports → C12 (D-25's assumption); the schema per reader → C6 (decided by D-110: C6 builds the whole, C12 decides which part each reader sees).
