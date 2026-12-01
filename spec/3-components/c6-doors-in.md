# C6 — Doors in (API and MCP)

*Component file, started 1 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — opens the system to outside parties, **the one way in for every message from outside**, answers to our own calls included (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1, 2, and 4, and the answers of path 6. Its place in the order of work, with the graph's part D (agents): D-91, D-170, D-193.*

## Specification

Nothing is decided in this file yet. What is already decided of the doors in and of agents stays where it was decided — [§1 In scope](../1-scope.md#in-scope) (D-07), [§2 Agents](../2-architecture.md#agents) (D-08, D-26), [§2 Main paths](../2-architecture.md#main-paths) (D-110), [the graph's doors](c2-model-store/03-doors.md#doors) (D-90), [agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

*Moved here when this file was created (1 Dec 2026):* Q-06 and Q-13 from [§2 Open](../2-architecture.md#open); Q-03 and Q-26 from [the graph](c2-model-store/README.md#open), whose part D is part G of this plan.

### Q-06 — How the API stays stable when a module moves to a new version

Basis: a frozen version never changes (CHANGE-1), and users are not affected until they choose to move (CHANGE-15). Part B.

### Q-13 — The MCP tools, and how an agent's identity limits them

The exact read and write tools exposed through MCP, and how the identity of an agent limits them (roles: D-08). Shared with C7, whose design is closed (D-178): identity knows which workflow a task or permission belongs to (D-175). Part G.

### Q-03 — Which form of the model is given to agents

Moved from [§2](../2-architecture.md#open) by D-90. Narrowed by D-61: no separate format; a view generated from the stored structure; which view suits a language model best is **tested** in the graph's part D — part G here — not assumed.

### Q-26 — The learning loop of agents

How does an agent understand the organisation's logic as a whole and propose improvements — capability level 6, "Act & Learn": X3 and L1 – L4 in the [catalogue of §1](../1-scope.md#purpose), all as proposals a person approves? None of the main paths (D-30; restated by D-110) traces it, so it must be traced end to end, or it falls between components. Four steps, each in a different component: (1) **understand** — read the graph (C2 doors); (2) **see evidence** — facts, rejections, corrections, traces (C1, C3, C12); (3) **propose and test** — a draft tested in a scenario kernel over real data, with the behaviour-change report (C10, C2's compiler, D-40); (4) **a person decides** — approve, freeze, install (C10, C4). Three kinds of proposal take different paths: a **setting** is an ordinary fact with approval, not through C10; a rule or choice in **the organisation's own module** goes draft → scenario → frozen → installed; a fix to **another owner's module** can only be proposed to its owner or patched in one's own module (ADDRESS-6, D-24).

Where: inputs to the shape now (B2 readable by a language model, B5 doors for agents); reading and building in the graph's part D, with C6 (D-91) — part G here; the draft side in C10; then **one paper test of the whole loop** — *moved by D-170:* with the graph's part D — at the closing of this plan, to show it is assembled from the mechanisms with no special one (D-05).

### Discussion plan

Agreed by Fareza on 1 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard does not govern software or how people interact (`00-principles.md` §2), so the choices here are the system's. **The graph's part D (agents) is part G of this plan** (option agreed by Fareza, 1 Dec 2026): serving the model to agents is C6's (D-20), so the two are discussed once. Part G comes last, since it uses the tools, the reading, and the limits of the parts before it.

**Boundary:** the doors in carry and change shape, and refuse only for a mechanism — no login, a rate limit, a size — never for meaning (D-110). They do not judge writing (C4), decide who may read what or which part of the schema a reader sees (C12), compute (C3), recognise who comes or keep credentials (C7), decide what fires (C5), deliver outside (C11), or change the model (C10). **Touched only at its boundary:** displays and end-user applications — not v1's (D-07); the authenticity of module packages — Q-27, §4 (security); how the outside agent's capability is tested — Q-23, §6; technical logs and watching failed attempts — §4.

**Two of the system's forms** enter the specification with this design (D-152): **the incoming mapping** — the outgoing half and the mapping as a whole with C11 — and **the agent workflow**. Each part answers the holes of the draft that fall in it ([holes of the mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings), [holes of the agent workflow](../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)); holes already answered by a component designed since are marked so when their part starts.

| Part | Main question | Holes of the draft |
|---|---|---|
| **A. Concept, role, and boundaries** | What is generated from the graph and what is not — no door written by hand, since it could pass around the write gate; the boundary with the read gate (the whole schema here, the part per reader there), identity, and the doors out; which components call the kernel's doors ([C1 open](c1-kernel/README.md#open)) | — |
| **B. The shape of the doors, and their stability** | The API and MCP per module set; hints of a module's author — names, grouping, descriptions for agents; named shapes of reading, work lists, searchable properties; **stability across versions (Q-06)**; the language and the MCP library of the doors (the risk accepted with D-151, [§5](../5-technology.md)) | — |
| **C. Writing in** | One tool per kind of action; several actions in one request; request keys; the general door "add facts" for imports and migration; the default valid time from the kernel's clock; files waiting before their action; "check only"; moving a scenario's clock; writing assumptions into a scenario in bulk | — |
| **D. Messages from outside** | The incoming mapping; answers to our own calls — never recorded twice, an answer that is a failure, an answer or a new message; the incoming address per sender; messages that are not JSON; the raw message as evidence | Mappings 6, 7, 8, 12, 14, 16, 22 |
| **E. Reading out** | Every reading through the read gate; the schema per reader; "not found" revealing nothing; the explanation in words; each person's list of things to handle; navigating documents by meaning; pinning kept values | — |
| **F. Limits of mechanism** | Rate limits — attempts in scenarios and attempts rejected again and again counted; sizes; failed attempts of passkeys and signatures | — |
| **G. Agents** — *the graph's part D (D-91)* | **The form of the model given to agents, tested with language models (Q-03)** — its budget decided in this part; the MCP tools per workflow and how an agent's identity limits them (Q-13); building through closed steps and the Studio (D-66); how a woken agent receives a group; rejection records for finding patterns; how an agent states uncertainty; the list of firings on knowledge later corrected; the vocabulary of the meta view; an agent's action only on entities there for it | Agent workflow 1 – 21 |
| **Closing** | **The paper test of the whole learning loop of agents (Q-26)**; a blind paper test, a consistency check, and a comparison with this plan; the incoming mapping and the agent workflow brought into the specification | — |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| v1 gives only an API and MCP generated from the graph; no end-user application or display | [§1](../1-scope.md#in-scope) (D-07) |
| One universal agent on an outside platform, as an MCP client; four roles around its action; one task and a one-time permission per wake-up, the call carrying no business data; approvals and freezing never through an agent's door | [§2 Agents](../2-architecture.md#agents) (D-08, D-26, D-110, D-165) |
| The one way in for every message from outside, answers to our own calls included; carries and changes shape; refuses only for a mechanism; a file uploaded before its action waits, not yet testimony | [§2 Main paths](../2-architecture.md#main-paths) (D-110) |
| The whole schema of the API and MCP per module set; which part each reader sees is the read gate's | [§2 Components](../2-architecture.md#components) (D-110); [C12](c12-read-gate.md) |
| The graph's doors for C6: the schema per concept; one tool and endpoint per kind of action and the tools of a workflow; points of entry and their mappings; hints of requirements from constraints; the settings and "change a setting"; web vocabulary through bridges; for agents, the map, a compact slice, cards, examples, a workflow's letter of assignment, questions about the model | [C2 doors](c2-model-store/03-doors.md#doors), doors 22 – 27, 45, 46 (D-65, D-90) |
| An agent acts only through kinds of action, one MCP tool per kind | [C2 kinds of action](c2-model-store/04-vocabulary.md#kinds-of-action) (D-71) |
| The form of an agent workflow: a fence and a brief, authority as the rights of the party represented ∩ the workflow, five fences, its list of MCP tools | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| Mappings: incoming — card, sender, match, one kind of action, fields to parts through fixed changes; the raw message attached as evidence | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| The write gate checks one action at a time; a request may carry several actions, the unit of all or nothing being the action; the rejection record, five answers to the writer, warnings | [C4](c4-write-gate.md#checking-one-action) (D-93, D-98) |
| The doors in never call the evaluator's answering doors; every reading goes through the read gate; only pinning kept values reaches the evaluator from the doors | [C3 doors](c3-evaluator.md#the-evaluators-doors) (D-107) |
| OAuth as MCP requires, v1 its own authorisation server per organisation; a person's own door and the confirmation page; a chat task as one allowing; one agent entity per client per organisation | [C7](c7-identity.md#who-comes) (D-173 – D-175) |
| A question ranges only over what is there for the asker, every answer stating its scope; an identifier that does not exist answered as an entity not there | [C12](c12-read-gate.md#what-is-released-and-how) (D-183, D-186) |
| The default time of a reading and the default valid time read from the kernel's clock, as the instant | [C5](c5-reactions-and-clock.md#the-clock-and-now) (D-188) |
| Files: actions carry attachments, checked by the write gate; the archive takes the modules' structure of meaning | [C1](c1-kernel/01-concept.md#files) (D-34) |
| Reading needs: work lists, reading one's own writes, a search index over values marked searchable | [C1 open](c1-kernel/README.md#reading-needs-added-after-s2) (D-119, D-155) |

### From the architecture discussion

Moved from §2 when this file was created (1 Dec 2026).

- **From the closing of reactions and clock (D-193):** the door that moves a scenario's clock, for those who may write in it, the move a fact; serving each person's list of things to handle, grouped per reaction and cause with a count (D-190); a group's members with `since`, `learned`, `late` for a woken agent's tools ([C5](c5-reactions-and-clock.md#closing)).
- **From reactions and clock (D-188):** the default *T* of a reading and the default valid time when a caller names none are read from the kernel's clock, as the instant ([C5](c5-reactions-and-clock.md#the-clock-and-now)).
- **From the closing of the read gate (D-186):** an identifier that does not exist is answered exactly as an entity not there for the reader, so that "not found" reveals nothing ([C12](c12-read-gate.md#what-is-released-and-how)).
- **From the closing of identity (D-178):** every outside sender has an incoming address of its own, so its sender is known before its signature is checked; each kernel of an organisation has an address under the organisation's; failed attempts of passkeys and signatures — rate limits and technical logs, watching them with §4.
- **From the closing of the module lifecycle (D-169):** the MCP tools for the draft operations and for offers; telling a person's own door from an agent's door — decided in [C7](c7-identity.md#a-persons-own-door) (D-173).

- **From the write gate (D-93 – D-98):** the form of a request carrying several actions, with "stop" or "continue" and the answer "not tried"; the five answers and errors at the door; rate limits, also for attempts rejected again and again; a request key per action and its fingerprint; the door "check only", only through doors a person uses directly — *D-173:* the second level, a client registered as a person's own application, not an agent platform ([C7](c7-identity.md#a-persons-own-door)).
- **From the evaluator (D-105):** the rate limits of an agent's doors also count its attempts in scenarios, so a scenario is never a cheaper door than the real one.
- **From the evaluator (D-108):** the mechanical explanation in words — a trace with the graph's labels (D-103, point 6) — is produced at the doors; how an outside AI or system writes into a scenario kernel, assumptions in bulk included ("every price +10%"), with the graph's part D.
- **From the evaluator (D-107):** the doors in never call the evaluator's answering doors directly; every reading by people and agents goes through C12 (only pinning kept values reaches the evaluator from the doors in). Limits on the number of questions an agent asks are the doors' rate limits.
- **From paper test B (F10):** agents need the rejection records through MCP, under the read gate, to find patterns (the learning loop, Q-26).
- **From read rules (D-82):** the schema of the API and MCP per reader, so that an agent sees only the tools and fields it may read. *Changed by D-110:* C6 builds the whole schema per module set; which part each reader sees is decided by C12.
- **From the crossings and triggers (D-110):** C6 is **the one way in for every message from outside**, answers to our own calls included; it carries and changes shape, and refuses only for a mechanism (no login, a rate limit, a size), never for meaning. A file uploaded before its action waits as in a waiting room, not yet testimony, with limits of size and rate at the door.
- **From agent workflows (D-83):** the list of MCP tools per workflow.
- **Parked from the joint session (10 Nov 2026), not decided** — Fareza's idea, checked by Claude: the doors for reading and writing come **automatically from the modules** (as D-07 already holds), with no module written by hand to make an API — a hand-made door for writing could pass around the write gate, and its shape could drift from the kinds of action after a change of version. What a module's author may add are **hints**: names of doors, grouping, descriptions for agents. **Named shapes of reading** — for example "stock per warehouse: item, warehouse, stock, value" — are meaning, so they may live in ordinary modules, and give agents one clear door instead of several questions; whether the standard's forms already hold them is to be checked here. *Added by D-119:* the author also names **work lists** and marks properties **searchable** ([C1, reading needs added after S2](c1-kernel/README.md#reading-needs-added-after-s2)).
- **Navigating documents by meaning** (parked from the kernel, D-34): the archive takes the structure of the modules' meaning; people and agents navigate it that way, while files stay flat in the kernel. Shared with C3 and C12.

- The graph is the system's logic, but packaged for what people need: **an API or MCP generated from the graph**. Users can build their own interfaces or connect outside systems. The same doors serve **data input, migration, and projection**.
- The standard does not govern display or how people interact (`00-principles.md` §2).
- **Migration fits the two times:** old data comes in with its original valid time; the recorded time is the moment of import; the action's source names the original system (FACT-19).
- The compiler and generator do not disappear; they move behind the doors. Something still has to run the rules.
- The agent is an MCP client (D-08); the read and write tools it uses are exposed here (Q-13).
- Writing through the API needs access rights (C7). Every write goes through the gate (C4).
- *(D-152)* **The draft of the incoming mapping**, proved, with its holes: [the draft](../../test/Q-15-module-format/format.md#the-mappings), [its holes](../../test/Q-15-module-format/format.md#holes-of-the-mappings) — entering the specification with this design.
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: carry a call to the write gate, which turns it into facts (D-159), and return the identifiers of new entities; **the valid time when a caller names none** — "now" to the second avoids a rejection of two values on one date ([the draft, hole 2 of the system's forms](../../test/Q-15-module-format/format.md#holes-of-the-systems-forms)); hints for the doors (hole 8); at the general door, the source and the request key, a recorded time stated by the caller ignored (FACT-15), targets named by their real identifiers, and who may use it; what keeps an answer from outside from being recorded twice, since an answer has no number of its own; whether a bank's "paid" is an answer or a new message; an answer that is a failure.

### Agents (from the architecture discussion)

Moved from §2 when this file was created (1 Dec 2026).

The agent runs outside v1 (D-08); these notes inform the doors (C6) and identity and access (C7).

- **From the PoC:** a builder agent put together modules from business language; a separate accountant agent worked out the expected numbers without seeing the model; a person approved every step. Realistic sessions were more honest than scripted evals. Prototype 1 had an MCP connector with 11 tools for outside AI (tag `p1-final`), not carried over to P2.
- **To specify:** the read and write tools exposed through MCP (Q-13); how an agent states uncertainty, using results that are not computable with their reasons (CALC-28..30); mechanical checks that the tools and permissions are enforced (D-03). *Who may see and do what, and the limits enforced by the system, were decided by read rules and agent workflows (D-82, D-83).*
- **What MCP allows** (checked on 26 Oct 2026 against the MCP specification, SEP-2260): a server cannot start an agent session on its own; requests from a server to a client (sampling, elicitation) may only be sent inside a request the client started. So v1 cannot wake an outside agent through MCP; it can only call out (for example to a webhook or a scheduled task of the agent platform), after which the agent connects to v1's MCP. Asking a person for input in the middle of a session (elicitation) is possible while the session runs; support in clients is uneven.
- **What a workflow module states** is decided in [C2](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83); the proposal first noted here (purpose, trigger, reading, writing, instructions, approvers, proposal or direct, limits) became that form.
- **Safeguard** (proposal): the independent check (the PoC's accountant) runs as a separate session with narrower read permissions — for example, it may not read the draft it checks.
- **Possibility map — what the standard gives agents:**

| In the standard | What agents can do because of it |
|---|---|
| Facts with two times (`form/01`) | Answer "what did we know at the time" |
| Computed values with a trace (CALC-44) | Explain a number from evidence, instead of making it up |
| Concept cards: definition, includes, excludes (CONCEPT-1) | Understand an organisation's terms, and know when a word does *not* mean what it seems to |
| Results that are not computable, with a reason (CALC-28..30) | Know what they do not know, and say so |
| Constraints and rejection records (CALC-38, CALC-42) | Understand why something was refused |
| Examples as proof (`form/08`) | Test their own proposals before showing them |
| Versions and behaviour-change reports (CHANGE-1, PROOF-22) | Propose changes safely |
| An actor and an approver on every action (FACT-19, FACT-20) | Act only with a valid approver |
