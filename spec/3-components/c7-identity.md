# C7 — Identity

*Component file, started 28 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — recognises who comes (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1 and 2, step 2. Its place in the order of work, before the read gate: D-91, D-170.*

## Specification

Nothing is decided in this file yet. What is already decided of identity stays where it was decided — [§1 Users](../1-scope.md#users) (D-12), [§2](../2-architecture.md#identity-across-organisations) (D-17, D-26, D-27), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

| ID | Question |
|---|---|
| Q-07 | Which authentication mechanism, and how is a session mapped to an acting entity? *Moved from [§2](../2-architecture.md#open) when this file was created* |

### Discussion plan

Agreed by Fareza on 28 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard leaves security, access rights, and how to enter the system out of its scope (`00-principles.md` §2), so the choices here are the system's. **Boundary:** identity recognises who comes; it does not decide what they may do (content in the Permissions base module, judged by C4, D-21, D-94) or what they may read (C12, D-25, D-110); doors carry and never judge (C6, C11, D-110). **Touched only at its boundary:** the MCP tools and how an agent's identity limits them — Q-13, with C6; whether an ended task still reads — Q-35, C12; the authenticity of module packages — Q-27, §4 (security).

Part B was placed right after part A at Fareza's agreement: the safety of every approval, freezing, and installing rests on it.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | What identity owns and what it does not; whether the vault belongs here |
| **B. A person's own door** | The proof that a person is present for approving, freezing, installing, and confirming an expected result — while people reach v1 only through agents and applications built by others (D-11) |
| **C. Who comes** | Kinds of client and of person; the authentication mechanism, built in or from outside (Q-07); the map of logins to entities per kernel; routing to the organisation; where a login across organisations lives, since Community OS sees no logins (D-38) |
| **D. Agents and outside systems** | Client credentials; the one-time permission of a woken agent; chat tasks; proving that a message comes from its sender |
| **E. The life of an identity** | Joining; leaving — the handover list, and whether a fact recorded in the kernel ends a login; recovery and lock-out; relocation and destruction; operator access |
| **F. The vault** | Secrets per kind of kernel, used by doors out |
| **Closing** | A blind paper test, a consistency check, and a comparison with this plan |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| Identity recognises the client and the person on whose behalf it acts; the users and their doors; people never interact with v1 directly | [§1 Users](../1-scope.md#users) (D-11, D-12) |
| Identity kept outside the kernel; it maps a session to the acting entity | [§2 Places of content and mechanisms](../2-architecture.md#places-of-content-and-mechanisms) (D-06) |
| The actor always taken from the login, never from the content of a request; the only exception an example kernel | [§2 Principles](../2-architecture.md#principles-and-invariants), I-S3 (D-21, D-88) |
| Its role and what it also owns: the list of organisations and routing to the right kernel, the vault, secrets per kind of kernel, the vault and the login map moving with a relocation and going with a destruction | [§2 Components](../2-architecture.md#components) (D-20, D-27, D-57, D-58, D-110) |
| Every organisation keeps its own record of a person; one login may be a different entity in each kernel; linking across organisations out of v1 | [§2 Identity across organisations](../2-architecture.md#identity-across-organisations) (D-17, D-75) |
| Agents: an entity of their own; four roles; one task and a one-time permission per wake-up, the call carrying no business data; **approvals and freezing never through an agent's door** | [§2 Agents](../2-architecture.md#agents) (D-26, D-110, D-165) |
| Approval recorded by the approver from their own login; the proof of approval a closed list, through a door a person uses directly; four kinds of actor | [§2 Approval](../2-architecture.md#approval) (D-21); [C4 who acts](c4-write-gate.md#who-acts-and-approval) (D-94) |
| One organisation = one account = one main kernel; Community OS sees only the account, never people or logins | [C1 boundaries](c1-kernel/02-boundaries-and-life-cycle.md#what-one-organisation-is) (D-38) |
| Secrets per kind of kernel under the same name; the birth of the founder as administrator; recovery contacts, Community OS as last resort; relocation, destruction, operator access | [C1 boundaries and life cycle](c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) (D-41, D-54, D-57, D-58) |
| *Person*, *Agent*, outside system, and the system entity; *Task*; the administrator role and "always at least one administrator"; the founder's login mapped by identity at birth | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-85, D-88) |
| Every chat session within a workflow opens a task; the one-time permission names its workflow and task | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| An outside system as the actor of its incoming messages | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| Freezing, installing, and confirming an expected result only from a person's own door | [C10](c10-module-lifecycle.md#freezing) (D-165, D-167, D-169) |
| Authentication follows common practice; the graph states who someone is and what they may do | [log, settled](../../log.md#settled--do-not-revisit) |

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created.*

- **From agent workflows (D-83):** the one-time permission names its workflow and task; every chat session within a workflow opens a task.
- **From mappings (D-81):** an outside system is an entity of its own and the actor of its incoming messages; making sure a message really comes from its sender (for example a signature) belongs here and to §4.
- **From the boundary review (7 Nov 2026), not decided — the vault:** at first sight it lies outside "recognising who comes", since only C11 uses the keys for outside systems. *Claude's reading:* C7 holds **all credentials, both ways** — proving who comes to us, and proving us to outside parties — and both move with a relocation and go with a destruction (D-58); so the vault stays in C7, with its sentence of role sharpened.
- **From the write gate (D-94, case 5):** when a person leaves, a **handover list** — the approvals they gave, the work they are the responsible person for, the versions they installed, *and their drafts* (D-169) — so that advance approvals do not lapse unseen and someone is told.
- **From the closing of the module lifecycle (D-169), shared with C6:** telling a person's own door from an agent's door for freezing, installing, and confirming an expected result (Q-07).

| Part | Where | Note |
|---|---|---|
| Authentication (identities, passwords, tokens) | A common authentication system, as in standard practice; the session reads it *(concept stated by Fareza)* | Its result: this session belongs to entity *X* |
| Who someone is, which role they have, what they may access, what they may do | Content in the graph and the kernel; every access is checked against the session and its role *(concept stated by Fareza, not yet discussed in detail)* | The standard separates type from role (`form/04` §2.5, CONCEPT-13) |
| Write authorisation | Constraints in the graph, run by the gate (C4) | Example in the standard: a purchase above 10 million must be approved by someone else who is a manager (`form/06` §2.12) |
| Read authorisation | Decided in [Read permissions](../2-architecture.md#read-permissions) (D-25); enforced by C12 | The form of a read rule: [C2](c2-model-store/09-read-rules.md#read-rules) (D-82) |

Every action has an actor, a recorded time, and a source (FACT-19); an AI or a machine acting for someone else must name an approver (FACT-20).

Decided in [§1](../1-scope.md#users) (D-12): identity recognises both the **client** and the **person** on whose behalf it acts. How it does so is Q-07. One login may be mapped to a different entity in each kernel it enters (see [Identity across organisations](../2-architecture.md#identity-across-organisations), D-17).

**Suggestion by Claude, not decided:** a person's record in each kernel can keep **identifiers from outside** — an e-mail address, an account ID, a tax number for an organisation — as ordinary properties. This needs no new mechanism or form, only a content convention, as ordinary systems do. It lets two organisations recognise each other when they exchange data, without sharing internal identifiers; and if v0.2 of the standard, or a digital identity across organisations, comes later, old records can be linked without being changed — which matters because a defined result may never change ([decision 0059](../../../uniti-standard/decisions/0059-compatibility-promise.md)).

- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: a login → the acting entity and its kind of actor; an outside sender recognised by the setting that names it; a login → the reader for the read gate; who may approve a proposal, and from which door; the secrets mappings name; the one-time permission of a woken agent; who may use a workflow in a chat.
