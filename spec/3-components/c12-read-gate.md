# C12 — Read gate

*Component file, started 30 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — the one way out for meaning, to any reader (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 2, steps 3 and 5; path 6, step 2. Its place in the order of work, after identity: D-91, D-170.*

## Specification

Nothing is decided in this file yet. What is already decided of the read gate stays where it was decided — [§2 Read permissions](../2-architecture.md#read-permissions) (D-25), [§2 Main paths](../2-architecture.md#main-paths) (D-107, D-110), [the graph's read rules](c2-model-store/09-read-rules.md#read-rules) (D-82), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

No open question is held here yet.

### Discussion plan

Agreed by Fareza on 30 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard leaves access rights out of its scope (`00-principles.md` §2) and its language has no reader, so the choices here are the system's; the form of a read rule is proposed to the standard once proven (CF-06). **Boundary:** the read gate decides every release of meaning out; it does not compute (C3), recognise who comes (C7), build the whole schema of the doors (C6), deliver (C11), decide what fires (C5), or judge writing (C4). **Touched only at its boundary:** the MCP tools and how an agent's identity limits them — Q-13, with C6 and C7; which form of the model is given to agents — Q-03, the graph's part D; who owns "now" — C5.

Part C was placed right after parts A and B at Fareza's agreement: the parts after it rest on the form of a read rule being final.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | What the read gate judges and what it does not; how it wraps the evaluator; its place between the doors, identity, and the evaluator |
| **B. Who reads** | Kinds of reader — a person, an agent with the narrowest rights, an outside system, the recipient of a message, the organisation itself for an export, a reader that is no entity (a public page); who is the reader when a message goes to a system such as a bank |
| **C. The form of a read rule, made final** | The holes of the draft ([its holes](../../test/Q-15-module-format/format.md#holes-of-the-read-rule)), so that the form enters the specification with this design (D-152) |
| **D. How it judges** | The two layers; the effective rules per readable thing; the time of reading; a rule that cannot tell; rules of several concepts together |
| **E. What is released, and how** | Marks of closed parts; "not there" apart from "closed"; lists, counts, paging, and search; traces, rejection records, error messages, files, the schema per reader, the model itself; inference by subtraction |
| **F. Messages out and exports** | The recipient as reader; a message with a closed part not sent; calls to outside systems; an export with the organisation as reader |
| **G. Speed** | The cost of the second layer on large reports; a result filtered for one reader never reused for another; what may be kept ready; the targets for reading, met only after this design (D-134) |
| **Closing** | A blind paper test, a consistency check, and a comparison with this plan |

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

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created.*

- **From the closing of identity (D-178):** how closed parts appear on the confirmation page — where a part closed to the person refuses the confirmation — and in the handover list.
- **From the evaluator (D-101):** every value a question reads must be readable by the asker, values used to filter included; a computed property of a module counts as one value, under its own read rule; judged before computing (D-100) — *sharpened by D-107:* and on what was really read, per cell, before release.
- **From the evaluator (D-102):** a refusal is never shown as empty or 0; whether an unreadable row is marked or left out of a list is for C12 to decide.
- **From the evaluator (D-103):** inference by subtraction — a total open while some of its details are open reveals the rest, with or without a trace (payroll: the total of ten salaries and nine of them).
- **From the evaluator (D-104):** a read rule whose condition is not computable or empty means closed.
- **From the evaluator (D-107):** C12 alone calls the evaluator for outside askers ([C3 doors](c3-evaluator.md#the-evaluators-doors), doors 1 and 2) — the one path for meaning out; it judges in two layers, the second on the readable things the evaluator reports it really read per cell, stopping at a computed property of a module; a free question identical to a computed property, by fingerprint, is judged by that property's read rule; the impact report shown to the person installing is filtered by that person's read rules; the cost of the second layer for a large report is measured in the joint session on storage and speed.
- **From the crossings and triggers (D-110):** C12 is **the judge of meaning out to any reader**, and its duty widens accordingly: the content of outgoing messages, with the recipient as reader, asked of C3 at the position of the decision as a frozen rule, never cut; calls to outside systems; which part of the schema of the doors each reader sees; files and rejection records, fetched from the kernel; "does the condition still hold" when a proposal is read; an export, with **the organisation itself as reader**, released on the approval recorded. A whole item — a file, an export — is decided and passes whole; meaning that may be partly closed is filtered. How C12 calls C3 for a message, and its doors, are decided when C12 is designed.
- **From the joint session (D-119):** for work lists, a count ("143 claims waiting") can reveal rows closed to the asker, and rows removed after a page is cut leave pages uneven — so filtering comes before counting and before paging; searching is reading, so a match on a closed property never appears; who may read the actions of an agent is a read rule ([C1, reading needs added after S2](c1-kernel/README.md#reading-needs-added-after-s2)).
- **From the write gate (D-98):** the answer to a writer and every reading of a rejection record are filtered — entities, times, and values the reader may not read marked "closed to you"; a constraint's address and message stay.
- *(D-152)* **The draft of the read rule form**, proved, with its holes: [the draft](../../test/Q-15-module-format/format.md#the-read-rule), [its holes](../../test/Q-15-module-format/format.md#holes-of-the-read-rule) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: whether a read rule for a concept opens its computed properties; telling "not there" from "closed"; **who is the reader when a message goes to a system**, not a recipient (Stripe, a bank); "now" as the time of reading; how a trace shows its closed parts, and whether formulas and provenance are shown; whether an ended task still reads (Q-35, *answered by D-178:* it reads nothing, [C7](c7-identity.md#closing)); **an agent acts only on what it may see** — beyond "only the subject of the task" (D-159). Found on the way: a module that sends messages must open their fields to the recipient, or nothing is sent — closed unless opened (D-25).
