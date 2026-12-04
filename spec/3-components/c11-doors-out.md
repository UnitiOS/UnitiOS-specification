# C11 — Doors out

*Component file, started 4 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — **delivers decisions outside, exactly once**, and **only delivers** content released by the read gate (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 6 (effect out), steps 2 – 4, and waking an agent (path 4). Its place in the order of work: D-91, the last component.*

## Specification

Nothing is decided in this file yet. What is already decided of the doors out stays where it was decided — [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-22, D-27), [§2 Main paths](../2-architecture.md#main-paths) (D-110), [the graph's mappings](c2-model-store/08-mappings.md#mappings) (D-81), [the read gate's messages out](c12-read-gate.md#messages-out-and-exports) (D-184), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

## Open

No open question with an ID waits for this component.

### Discussion plan

Agreed by Fareza on 4 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard knows no outside systems (`00-principles.md` §2), so the choices here are the system's. Part E comes after B and D, since waking an agent uses the channels and the delivery of the parts before it.

**Boundary:** the doors out deliver what the read gate released, and refuse only for a mechanism — never for meaning (D-110). They do not decide what fires or when (C5), compute the content or the recipient (C3), judge what may be released (C12), record facts (C4 records the decision and the result), keep or check credentials (C7), or receive answers (C6). **Touched only at its boundary:** connections by OAuth outward — with the showcase modules (D-177); encryption and security in general — §4; the content of a message — the read gate and the evaluator; when something is sent — reactions and clock.

**One of the system's forms** enters the specification with this design (D-152, D-206): **the outgoing mapping**, with the examples of the kinds `message_out` and `answer`, and the `summary` of an agent workflow. Each part answers the holes of [the draft](../../test/Q-15-module-format/format.md#the-outgoing-mapping) that fall in it ([holes of the mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings)); holes already answered by a component designed since are marked so when their part starts.

| Part | Main question | Holes of the draft |
|---|---|---|
| **A. Concept, role, and boundaries** | What the doors out do and do not do; **what "exactly once" honestly means** over a network — a call that times out may or may not have arrived; what state they may keep — *to examine:* what is still to deliver read from the facts, as decisions to send with no result | — |
| **B. Channels and the shape of a call** | HTTP — the method, the format of the body, headers, the ways of proving who calls, from a closed list, with secrets from the vault; e-mail — through an outside service that sends it, and what "sent" then means; **destinations refused as a mechanism** — an address computed from content that points into the server's own network | Mappings 13 |
| **C. The outgoing mapping and its content** | The form enters the specification; one property per field; who receives; a group that repeats; an empty or not computable field; the order of texts; the text of an instant; a property of another concept named as a field; a pair of mappings between two Unitis; the examples `message_out` and `answer`; the summary of a workflow | Mappings 1, 2, 3, 18, 21, 23, 24, 25, 26; 9 (gathering — *answered by D-191*) |
| **D. Delivering once** | Keys per channel; trying again, and when to give up; a passing fault against a refusal; the order of messages to one recipient; linking an answer to the decision it answers; **the result as a fact a formula can read** (D-205); sending again by a person; going on after a crash; **the crack in D-22** — a body produced again could differ from what was sent | Mappings 5, 17 |
| **E. Waking agents** | The shape of the call to an agent platform; handing over the task and its token; a platform that cannot be reached; **a short check of real agent platforms** against the assumption that a platform can carry the token into the agent's session (D-26, D-175) | — |
| **F. Limits of mechanism, and kinds of kernel** | Limits of volume per organisation; respecting the limits of the outside — "too many requests"; **what may leave a test kernel** — secrets per kind protect API keys, not an e-mail to a real customer's address; example kernels; the load map, and the target of at most 5 seconds behind (D-115) | — |
| **Closing** | A blind paper test, a consistency check, and a comparison with this plan; the outgoing mapping brought into the specification | — |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| Delivers only what the read gate releases; never calls the evaluator and reads no read rule; fills the fields of the mapping; retries; never sends twice; refuses every effect from a scenario; uses only secrets registered for its kernel's kind | [§2 Components](../2-architecture.md#components), [main path 6](../2-architecture.md#main-paths) (D-20, D-57, D-110) |
| Every outgoing effect is two facts — the decision to send, recorded with the reaction that fired, and the final result: sent, failed after giving up, or the answer from outside; retries are not facts, they stay in a technical log; **the identity of the decision fact is the key for sending**; the body is not stored, it is produced again | [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-22) |
| Channels are mechanism — HTTP both ways and e-mail; mappings are content; first uses: waking an agent, and Uniti to Uniti; showcase modules (Stripe, Google Sheets, Slack) after the core is stable | [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-27) |
| Messages that need judgement are drafted by an agent as a proposal, and after approval still sent through the doors out | [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-27) |
| The outgoing mapping: card, channel, destination, content, answer; five fences — no code, judges nothing, one direction, never holds a secret, content always computed; three kinds of example, run without sending | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| The content and the recipient computed **at the position of the decision**, as a frozen rule, never cut | [§2 main path 6](../2-architecture.md#main-paths) (D-102, D-107) |
| A part closed to the recipient: nothing released, the result recorded, the responsible person told; a member of a group closed — the whole message not sent; **the address not judged as content**, given only to the channel the module names; the notice "not sent" names fields, never values; a message with personal values in the record of releases | [C12 messages out](c12-read-gate.md#messages-out-and-exports) (D-110, D-184) |
| The reader of a message is the recipient the mapping names; the outside carrier — an e-mail service — is a channel; notices of the system's own mechanisms released like answers; a module's message to the organisation's own person follows "not sent" | [C12 closing](c12-read-gate.md#closing) (D-186); [C5 closing](c5-reactions-and-clock.md#closing) (D-193) |
| "Told" means on the person's list of things to handle; no message is sent about a failure in v1 | [C5](c5-reactions-and-clock.md#a-reactions-own-action) (D-190) |
| In a scenario: the decision recorded, no result, no one told | [C5 closing](c5-reactions-and-clock.md#closing) (D-193) |
| The vault is identity's; secrets per kind of kernel under one name; a secret missing or wrong — the sending recorded as failed, the responsible person told; only secrets that are entered in v1 | [C1](c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) (D-57); [C7](c7-identity.md#the-vault) (D-172, D-177) |
| A woken agent's token for its one task, issued by identity, delivered by the doors out with the task through a declared door between components, kept only as a fingerprint | [C7](c7-identity.md#agents-and-outside-systems) (D-175, D-178) |
| An answer is only the reply on the same call, carried to the doors in, its request key derived from the decision to send; **a refusal by the recipient is not mapped** — recorded as the result of sending, "refused by the recipient", with its code and text, the responsible person told; a passing fault tried again by the doors out | [C6 messages from outside](c6-doors-in.md#messages-from-outside) (D-197) |
| The doors out at most 5 seconds behind in normal work, at most 1 minute during a batch; caught up within 10 minutes after a burst | [§6 targets](../6-implementation.md#targets-and-failure-criteria) (D-115) |
| The mapping "e-mail a person", a base module of the capability layer, with the reaction sending summaries | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-86, D-89) |
| The summary of a workflow: an outgoing mapping about the task, computed from the actions really recorded | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83); [the format](c2-model-store/12-module-text-format.md#the-agent-workflow) (D-206) |
| A reaction's consequence `{"mapping": …}`; a mapping so named is about the concept the reaction watches | [The format, the reaction](c2-model-store/12-module-text-format.md#the-reaction) (D-193) |

### From the architecture discussion

Moved from §2 when this file was created (4 Dec 2026).

- **From the closing of the doors in (D-205):** learning from outcomes needs **a message sent to leave a fact a formula can read** — "the reminder of day 7 was sent" — under read rules as any fact, so that a free question can compare outcomes ([C6](c6-doors-in.md#the-learning-loop)).
- **From the doors in (D-197):** an answer is only the reply on the same call, carried to the doors in, its request key derived from the decision to send; **a refusal by the recipient is not mapped** — recorded as the result of sending, "refused by the recipient", with its code and text, the responsible person told; a passing fault is tried again ([C6](c6-doors-in.md#messages-from-outside)).
- **From the closing of reactions and clock (D-193):** send once, keyed by the decision fact, also when C5 resumes after a crash; refuse an effect from a scenario, recording no result and telling no one; a module's message to the organisation's own person not sent when a part is closed ([C5](c5-reactions-and-clock.md#closing)).
- **From the read gate (D-184):** the address of a message is not judged as content; it is taken from the recipient's entity and given only to the channel the module names. A message with a member of a group closed is not sent; the notice to the responsible person names the closed fields and why, never their values ([C12](c12-read-gate.md#messages-out-and-exports)).
- **From the closing of identity (D-178):** C11 receives the token of a woken agent's task from C7 through a declared door between components (§2 main paths, rule 7) — a credential, not meaning released by C12.
- **Decided by D-110** ([main path 6](../2-architecture.md#main-paths)): C11 only delivers. The content of a message follows the read rules of its recipient (D-80, D-82) and is released by C12, computed at the position of the decision to send it (D-107); **a message holding a part closed to its recipient is not sent** — the result is recorded as a fact and the responsible person told. C11 never calls the evaluator and reads no read rules. Waking an agent carries only the task and the one-time permission. An answer to our call comes back through C6.
- **A crack in D-22:** a message body is produced again from the facts, the module version, and the times. If the compiler or the evaluator changed meaning, a body produced again could differ from what was really sent. Closed for now by D-64 (meaning never changes silently); to be checked when C11 is discussed — *placed in part D.*
- *(D-152)* **The draft of the outgoing mapping**, proved, with its holes: [the draft](../../test/Q-15-module-format/format.md#the-mappings), [its holes](../../test/Q-15-module-format/format.md#holes-of-the-mappings) — entering the specification with this design. *D-206:* the incoming half entered with the doors in; the outgoing mapping, `summary` of a workflow, and the examples `message_out` and `answer` enter here ([the format](c2-model-store/12-module-text-format.md#the-incoming-mapping)).
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — what this component must deliver for the paths to hold; not decided here: send once, keyed by the decision fact, and have C4 record sent, failed, or not sent; link an answer to the decision it answers; a field taken from a property of another concept (the account number of a policy's holder) is read as empty today; waking an agent hands over only the task and the one-time permission, the task as an entity of the base module System (D-85), which the samples of the draft do not use yet ([hole 12 of the agent workflow](../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)).
