# C11 — Doors out

*Component file, started 4 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — **delivers decisions outside, exactly once** — *made precise by D-208:* never twice where the recipient cannot tell — and **only delivers** content released by the read gate (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 6 (effect out), steps 2 – 4, and waking an agent (path 4). Its place in the order of work: D-91, the last component.*

## Specification

What is decided here is below. What was already decided of the doors out stays where it was decided — [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-22, D-27), [§2 Main paths](../2-architecture.md#main-paths) (D-110), [the graph's mappings](c2-model-store/08-mappings.md#mappings) (D-81), [the read gate's messages out](c12-read-gate.md#messages-out-and-exports) (D-184), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts of the [discussion plan](#discussion-plan) take it up.

### Concept and boundaries

*(D-208)* Root question: **how does a decision of the system reach the outside world — once, and only what the read gate released?** Its role in one sentence (D-110): **the doors out deliver decisions outside** — they carry and change shape, and never judge meaning.

| The doors out do | They do not (whose it is) |
|---|---|
| Make every call the system makes to the outside | Receive anything from outside, answers to our own calls included (C6) |
| Ask the read gate for the content and the recipient of a decision, and fill the fields of the mapping | Compute the content (C3), judge what may be released (C12) |
| Deliver, try again where it is safe, and hand the result to the write gate | Record facts (C4), decide what fires or when (C5) |
| Use a secret for one call, and hand a woken agent its token | Keep or check credentials (C7) |
| Refuse for a mechanism, from a closed list | Judge content; change the model (C10) |

**Five points**

1. **The one edge outward.** **Every call the system makes to the outside goes through the doors out** — the effects of decisions (a mapping), waking an agent, and the calls of the module lifecycle: sending a package, a draft, or an offer to a home or to Community OS, and fetching versions that are missing (D-168, D-169). So the rules of destinations, the limits of volume, and the security of connections are kept in one place, as the doors in keep them for what comes in (D-194). *Not chosen:* only the effects of decisions — the calls of the module lifecycle would go out by a second way, with their own rules to keep. **Outside the principle, named openly:** a backup sent to object storage by an operator's procedure (D-153) is not a call of the system's and carries no released meaning.
2. **Their work is read from the facts, through the evaluator.** The doors out never touch the kernel (D-48). **What is still to deliver** is asked of the evaluator, as reactions and clock ask it for the changes of conditions (§2 main paths, rule 7): the decisions to send with no result, from the position the doors out have reached — **a new door of the evaluator, for the doors out only** ([C3](c3-evaluator.md#the-evaluators-doors), door 13), *a widening of the evaluator, named openly.* **How far they have run moves only past decisions whose result is recorded**, as for reactions (D-187). So there is no queue of their own to lose: what waits is the decisions minus their results.
3. **"Once", stated honestly.** Over a network, a call that times out may or may not have arrived. After every attempt the doors out are in one of three states:

| State | For example | Sent again? |
|---|---|---|
| **Certainly not arrived** | The connection refused; the server down before it took the call | **Always** — it is safe |
| **Certainly arrived** | The recipient answered | No |
| **Not known** | The time ran out after the message left | **Only if the mapping is marked "safe to send again"**; otherwise the result is recorded as **"outcome unknown"**, and the responsible person is told |

   **"Safe to send again"** means the recipient recognises the key of the sending — the identity of the decision fact (D-22), as Stripe does, and another Uniti (D-197, D-207) — **or** a message received twice does no harm, as a reminder. **The author of the module marks it; with no mark, a mapping is not safe** — a transfer instruction to a bank that knows no key must never go twice in silence. The mapping "e-mail a person" of the base modules (D-86) is marked safe. Where the mark is written: the outgoing mapping, part C; how often and how long the doors out try: part D. **"Outcome unknown" is a fifth result of sending** — beside sent, failed after giving up, refused by the recipient (D-197), and not sent since a part is closed (D-110) — *a widening of D-22, named openly.* *Makes precise* "never sends twice" ([§2 Components](../2-architecture.md#components)): **the same decision is never delivered twice where its recipient cannot tell.** *Not chosen:* with no mark, safe — a duplicate would pass unseen.
4. **No meaning kept.** The doors out keep only the state of a mechanism — how far they have run, and their attempts — never the content of a message or a personal value; a secret is used for one call and not kept (D-172). **Losing that state may turn an attempt into "outcome unknown", never into a second delivery of what is not safe to send again**; how it is kept is decided in part D.
5. **A closed list of refusals for a mechanism:** an effect from a scenario kernel — the decision recorded, no result, no one told (D-57, D-193); nothing at all from an example kernel, whose examples run without sending (D-81); a secret not registered for the kernel's kind (D-57); a destination refused (part B); a limit of volume (part F). **A message not sent since a part is closed to its recipient is not a refusal of the doors out**: it is the read gate's verdict, recorded as the result (D-110, D-184).

**Tested on seven cases** (4 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Creating a Stripe invoice times out after Stripe took it | ✓ Sent again with the same key; Stripe answers with the first result |
| 2 | Banking | A transfer instruction to a bank's API with no key times out | ✓ Not sent again; "outcome unknown"; the responsible person checks with the bank. ✗ Without point 3, a double transfer |
| 3 | E-mail | The server fails after the e-mail service took a reminder, before its result is recorded | ✓ The mapping is marked safe: sent again; a reminder received twice is accepted openly |
| 4 | Between organisations | A purchase order to a supplier also on Uniti | ✓ The receiving side keys it by the number derived from the decision: safe by structure |
| 5 | Training | A scenario jumps to the end of the month; 500 decisions to remind | ✓ Nothing leaves |
| 6 | Reliability | The machine fails with 40 messages being sent; the standby takes over | ✓ What waits is read again from the facts; those safe to send again are sent, the others "outcome unknown" |
| 7 | Modules | Nusantara publishes its module to Community OS | ✓ Through the doors out (point 1), under the same rules of destinations and limits |

### Channels and the shape of a call

*(D-209)* Root question: **through which channels does a message leave, in what shape, how does the system prove who calls, and to which destinations may it never go?** **Kept:** channels are mechanism, HTTP and e-mail, the mapping content (D-27); a secret named, never held (D-81); the address of a message not judged as content (D-184); only secrets that are entered in v1, OAuth outward with the showcase modules (D-177). What the doors out need of a call is **written on the outgoing mapping**; the names of its parts are decided with the form, in part C. *Answers hole 13 of [the draft](../../test/Q-15-module-format/format.md#holes-of-the-mappings)*, which left the shape of a call to mechanism.

1. **The shape of an HTTP call.**

| What | Rule |
|---|---|
| Method | `GET`, `POST`, `PUT`, `PATCH`, `DELETE`. With `GET` the fields become parameters of the address, and the answer is read by an incoming mapping as usual — a daily exchange rate becomes facts (D-197) |
| Body | **JSON**, the default, or **a web form** — Stripe takes a form |
| Writing values | Text in NFC, as on the way in (D-197); a number from its exact digits, never through a machine fraction; yes or no as `true` or `false`; **a date or an instant in one of the four formats of the way in** — `iso_date`, `iso_instant`, `unix_seconds`, `unix_milliseconds` ([the incoming mapping](c2-model-store/12-module-text-format.md#the-incoming-mapping)) — named per field |
| Headers | **Fixed headers** written on the mapping — a version of an API — never a secret. **The key of the sending travels in a header the mapping names**, such as `Idempotency-Key` for Stripe, where the recipient recognises one (D-208, point 3) |
| Address | A base address from a setting (D-81), with the path from the mapping or a property |
| A redirect | **Not followed**: recorded as "refused by the recipient", with its code (D-197) |

2. **Proving who calls: a closed list of ways**, as mechanism — the mirror of the closed list of the way in ([C7](c7-identity.md#agents-and-outside-systems), D-175). The way a mapping uses is named on it; the secret comes from the vault per kind of kernel (D-57), used for one call and not kept (D-208, point 4).

| Way | For example |
|---|---|
| A key in a header — as a bearer or under a header named | Most APIs, Stripe among them |
| A name and a password | Older APIs |
| A signature over the body | Another Uniti, whose doors in check it (D-175); systems that receive webhooks |
| **The address itself is the secret** | Slack's incoming webhooks, whose address holds the token. *Found in the test of this part* |
| A Google service account | Its key exchanged for a short-lived token, kept in memory only |

   OAuth on a person's behalf stays out of v1 (D-177).

3. **E-mail through SMTP, to a sending service the organisation chooses** — its host and account a setting, its password a secret. A common standard: it runs in the cloud and on an organisation's own servers, and binds no one vendor (D-120). **v1 runs no mail server of its own**: the reputation of a sender cannot be built by it. *Not chosen:* e-mail only through a provider's API as an ordinary HTTP mapping — the base mapping "e-mail a person" (D-86) would then rest on one vendor; such a mapping stays possible for any module.

| What | Rule |
|---|---|
| Recipients | **One recipient per message**, since the recipient is the reader the read gate judges (D-184, D-186); a message to many is many decisions |
| Content | A subject and **plain text**; the sender's address from a setting |
| Message-ID | **Derived from the decision to send**, so that a recipient's mail system can recognise a message received twice (D-208, point 3) |
| "Sent" | The sending service accepted it. **An address refused by it at once** is "refused by the recipient" (D-197); a refusal that comes later reaches v1 only if the service sends it to an incoming mapping |

4. **Destinations refused, as a mechanism.**
   - **Only connections encrypted with a valid certificate.**
   - **An address inside the server's own network is refused** — the machine itself, private networks, and the address of a cloud's metadata, which could leak the server's keys — checked after the name is resolved, **at every connection**, so that a name cannot be pointed elsewhere between the check and the call.
   - **Only the operator of the installation may open such an address, one by one**, for an organisation's own systems on its own servers — an insurer's old claims system. *Not chosen:* a setting of the organisation — content is written by anyone who may draft, while the risk lies with the machine, and on shared infrastructure with the other organisations on it. In the same way, **the operator may add certificates of an internal authority**.

5. **Limits stated openly** — not in v1, each able to be added later without changing what is decided here: e-mail in HTML; **a file sent with a message** — the PDF of an invoice; XML (as on the way in, D-197); copies of an e-mail to others; following a redirect.

**Tested on nine cases** (4 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Creating an invoice in Stripe | ✓ A form; a key in a header; the key of the sending in `Idempotency-Key`; the amount in cents; the due date in `unix_seconds` |
| 2 | Chat | A notice to Slack | ✓ The address itself the secret (point 2). ✗ Without it, the address holding the token would be kept as a setting, readable |
| 3 | Spreadsheets | A row added to Google Sheets | ✓ A service account, its key exchanged for a short-lived token |
| 4 | Finance | The daily exchange rate | ✓ `GET`; the answer recorded as facts through an incoming mapping |
| 5 | E-mail | Reminders through the organisation's SMTP, one address refused | ✓ Sent; the address refused recorded "refused by the recipient" |
| 6 | Security | A module's author points an address at the cloud's metadata | ✓ Refused (point 4) |
| 7 | Own servers | An insurer calls its internal claims system | ✓ Only once the operator has opened that address |
| 8 | Between organisations | A purchase order to a supplier on Uniti | ✓ A signature over the body, checked by the supplier's doors in |
| 9 | Billing | An invoice with its PDF | ✗ Not in v1 — a limit stated openly (point 5) |

## Open

No open question with an ID waits for this component.

### Discussion plan

Agreed by Fareza on 4 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard knows no outside systems (`00-principles.md` §2), so the choices here are the system's. Part E comes after B and D, since waking an agent uses the channels and the delivery of the parts before it.

**Boundary:** the doors out deliver what the read gate released, and refuse only for a mechanism — never for meaning (D-110). They do not decide what fires or when (C5), compute the content or the recipient (C3), judge what may be released (C12), record facts (C4 records the decision and the result), keep or check credentials (C7), or receive answers (C6). **Touched only at its boundary:** connections by OAuth outward — with the showcase modules (D-177); encryption and security in general — §4; the content of a message — the read gate and the evaluator; when something is sent — reactions and clock.

**One of the system's forms** enters the specification with this design (D-152, D-206): **the outgoing mapping**, with the examples of the kinds `message_out` and `answer`, and the `summary` of an agent workflow. Each part answers the holes of [the draft](../../test/Q-15-module-format/format.md#the-outgoing-mapping) that fall in it ([holes of the mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings)); holes already answered by a component designed since are marked so when their part starts.

| Part | Main question | Holes of the draft |
|---|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-208)**; see [Specification](#concept-and-boundaries) | — |
| **B. Channels and the shape of a call** | **Decided (D-209)**; see [Specification](#channels-and-the-shape-of-a-call) | Mappings 13 — answered |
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
| Delivers only what the read gate releases; never calls the evaluator and reads no read rule; fills the fields of the mapping; retries; never sends twice (*made precise by D-208*); refuses every effect from a scenario; uses only secrets registered for its kernel's kind | [§2 Components](../2-architecture.md#components), [main path 6](../2-architecture.md#main-paths) (D-20, D-57, D-110) |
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
