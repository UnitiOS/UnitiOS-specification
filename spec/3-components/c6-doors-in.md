# C6 — Doors in (API and MCP)

*Component file, started 1 Dec 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — opens the system to outside parties, **the one way in for every message from outside**, answers to our own calls included (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1, 2, and 4, and the answers of path 6. Its place in the order of work, with the graph's part D (agents): D-91, D-170, D-193.*

## Specification

What is decided here is below. What was already decided of the doors in and of agents stays where it was decided — [§1 In scope](../1-scope.md#in-scope) (D-07), [§2 Agents](../2-architecture.md#agents) (D-08, D-26), [§2 Main paths](../2-architecture.md#main-paths) (D-110), [the graph's doors](c2-model-store/03-doors.md#doors) (D-90), [agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts of the [discussion plan](#discussion-plan) take it up.

### Concept and boundaries

*(D-194)* Root question: **how does anything outside reach the system, and in what shape?** Its role in one sentence (D-110): **the doors in open the system to outside parties** — they carry and change shape, and never judge meaning.

| The doors in do | They do not (whose it is) |
|---|---|
| Receive every request over the network — API, MCP, answers to our own calls, and identity's pages | Recognise who comes, check a passkey or a signature, own the pages' content (C7) |
| Change the shape of a request into what a judge reads, and of an answer into the caller's protocol | Judge writing (C4), decide what is released or which part of the schema a reader sees (C12) |
| Build the whole schema of the API and MCP per module set (D-110) | Compute (C3); the doors in never call the evaluator's answering doors (D-107) |
| Refuse for a mechanism, from a closed list | Decide what fires (C5), deliver outside (C11), change the model (C10) |

**Five points**

1. **The one edge of the network.** Every request from outside passes the doors in — **identity's pages included**: login, "allow this client", and the confirmation page (D-173, D-174). The doors in only carry them; their content and checks stay identity's. So rate limits, sizes, and failed attempts are handled in one place, and every organisation has one address.
2. **Generated, or fixed — never written by hand.** Every door is either **generated from the module set** in force — one per kind of action, per concept read, per point of entry of a mapping, per named reading or work list — or one of **a closed list of the system's own doors** (for example the general door "add facts", free questions, reading the model, draft operations, scenarios and their clock, "check only", uploading a file), its content decided in parts B – E. **No door is written by hand, by anyone**: such a door could pass around the write gate, and its shape could drift from the kinds of action after a change of version. A module's author adds only **hints** — names, grouping, descriptions; a need for a shape of its own is met by **a named reading in a module**, which is meaning, not code.
3. **A closed list of refusals at the door.** The doors in refuse only when a request is (1) **not recognised** — identity's verdict; (2) **over a rate limit**; (3) **over a size**; or (4) **not readable as a request** — its envelope cannot be parsed, or it names a door that does not exist in this module set. **Everything about content goes on to its judge** — a missing property, a value of the wrong type, a kind of action not known at the general door — and the write gate records the rejection with its reasons. This makes precise "reads as an action" of [the write gate](c4-write-gate.md#concept-and-boundaries) (D-92). **The doors in do not check content, even where the schema knows the types**: one judge, one source of reasons, and agents learn from the rejection records; garbage from an agent becomes rejection records, held back by the rate limit on attempts rejected again and again (part F). **They change shape, never content**: no rounding, no conversion, no guessing — a value they cannot convert goes on as written, as the write gate accepts as written or rejects (C4, discipline 3). A refusal at the door is not testimony: it leaves only a technical log. *D-220:* over a threshold, **the system records a summary of them** as its own testimony ([§4](../4-cross-cutting.md#watching-attacks)).
4. **No meaning kept.** The doors in keep only the state of mechanisms — rate-limit counters and protocol sessions: no answers kept, no business data, no personal values; their technical logs hold no personal values ([§2 Main paths](../2-architecture.md#main-paths)) — *D-230:* except the address of origin, removed after 30 days ([§4](../4-cross-cutting.md#the-address-of-origin)). So they can be restarted or multiplied freely, and are not backed up.
5. **One named touch of the kernel.** A file uploaded before its action is stored by the doors in **directly** in the kernel's attachment store (door 7) — a waiting room, not yet testimony (D-34, D-110); the write gate checks that it exists when the action comes. It is their only direct touch of the kernel. **Migration does not call the kernel's doors**: it comes in through the general door, or through an incoming mapping of CSV rows from the old system (D-197), and goes on to the write gate (D-29).

**Tested on five cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | A message from a payment provider with a false signature | ✓ Not recognised by identity: refused at the door, not recorded |
| 2 | Inventory | An agent sends the quantity "abc" for a goods receipt | ✓ Carried as written; the write gate rejects it as a value that does not fit, and the rejection is visible to the agent's responsible person |
| 3 | Organisation | Someone floods the login page | ✓ A rate limit at the one edge (point 1) |
| 4 | Clinic | A photo of a prescription uploaded before its action | ✓ Into the waiting room (point 5); removed if its action never comes |
| 5 | Sales | A cashier application calls a kind of action removed by a new module version | ⚠ An error at the door — the door does not exist — not recorded. *Found:* it touches the stability of the API across versions; **noted for part B** (Q-06), not decided here. *Corrected by D-195:* a new version cannot remove an address (CHANGE-6; the freeze gate's stage 2), so the case does not arise from a new version; only removing the whole module removes its doors, refused while recorded facts use it (CHANGE-17) ([the shape of the doors](#the-shape-of-the-doors)) |

### The shape of the doors

*(D-195)* Root question: **in what shape does each door appear, and how does it stay stable when a module moves to a new version?**

1. **One list of doors, two protocols.** The doors are built once, as one list per module set, and served through two protocols: **HTTP with JSON**, with an **OpenAPI document generated per module set**, and **MCP**. The shapes of data are written once in **JSON Schema** and used by both. **No capability is in one protocol only**; callers differ only by who comes (C7) and what each may see (C12). So there is one generator, and the two protocols never drift apart.
2. **Named by address, never by label or version.** Every door is named by the address of what it serves; an address carries no version (ADDRESS-4). A label may change at any time, and the name of the door does not. **The name of an MCP tool is derived from the address, always the same way**, within MCP's rules for tool names — letters, digits, `_`, `-`, `.`, at most 128 characters ([SEP-986](https://modelcontextprotocol.io/seps/986-specify-format-for-tool-names)); the full address is carried in the tool's metadata.
3. **Stability across versions rests on the standard's addresses** — *answers Q-06.* An address that exists in a version exists in every later version (CHANGE-6), and its meaning never changes (CHANGE-7); the freeze gate checks both at stage 2 ([C10](c10-module-lifecycle.md#freezing)). So **while a module is installed, a door never disappears and its meaning never changes**. What can still break an outside application:

| What | Rule |
|---|---|
| **A door marked deprecated** | Still served, marked "deprecated, its replacement X" — the owner's recorded marker (CHANGE-8), naming its replacement (CHANGE-9) |
| **Content becoming stricter** — a new required property, a new constraint | **Before installing**, the report shows every door becoming stricter **and the actors who wrote through it recently**, from the indexes by actor and kind (D-119) — so the installer knows which applications to fix before deciding. **A widening of the report before installing**, whose part is closed (D-167), named openly: [C10](c10-module-lifecycle.md#installing) |

   *Rejected:* doors of an old version kept beside the new (`/v3` and `/v4`) — against one version per organisation (CHANGE-16), and translating an old shape into the new would put logic in code.
4. **Hints of a module's author: no form of their own at first.** The name of a door comes from its address; its description from its card — label, definition, what it includes and excludes (CONCEPT-1) — in the reader's language (*D-225:* the person's own, then the organisation's, then English; [§4](../4-cross-cutting.md#the-language-of-messages)); its grouping follows the module and the concept. A form for further hints is made **only if the tests with language models in part G show the need**. *The test showed no need (D-202, [the form of the model for agents](#the-form-of-the-model-for-agents)).*
5. **The named reading — a new form of the system.** Lists named in a module (D-119) had no form to be written in: the standard holds values per entity, not tables. A **named reading** holds a card, a rule whose result is a table, parameters, columns, and a mark "work list"; it has a door of its own (D-194, point 2). **An extension of the system, named openly.** Its existence is decided here; **its full form, with the mark "searchable"** (D-119), in part E.
*D-234:* **the fixed doors and the envelope only grow** — a client ignores a part it does not know; a change that cannot grow, a new door beside the old, kept at least 12 months; **MCP served in its newest revision and the one before** ([§4](../4-cross-cutting.md#the-versions-of-the-system)).

6. **The MCP library.** The official Rust SDK (`rmcp`, version 3.x, its list of tools computed per request) **if it supports the current revision of MCP**; otherwise **a thin layer of our own** — small, since MCP is JSON over HTTP, and since the revision of 28 Jul 2026 without sessions. So MCP puts no pressure on the choice of Rust ([§5](../5-technology.md), the risk accepted with D-151). *Not verified:* `rmcp`'s licence — checked against the two filters (D-120) at implementation. *Found:* that revision also changed authorisation, while identity's design was checked against the revision of 25 Nov 2025 — checked at its boundary in part G.

**Tested on five cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Version 4 requires a tax number when a sale is recorded | ✓ The same door; the report before installing shows it becoming stricter, and which cashier applications wrote through it |
| 2 | Inventory | The label "Goods receipt" becomes "Receipt" | ✓ The name of the door does not change |
| 3 | Rental | The meaning of a property changes at its root | ✓ A new address and a new door; the old door marked deprecated and still served |
| 4 | Agents | An agent uses MCP after a new module is installed | ✓ It asks for the list of tools again and sees the new tool |
| 5 | Clinic | A door "today's appointments per doctor" is needed | ✓ With a named reading (point 5); ✗ without it |


### Writing in

*(D-196)* Root question: **in what shape does a writing come in, and what does the writer get back?** Everything written goes on to the write gate, the one judge (D-92, D-194).

1. **One action at the door of a kind of action.** Its body is **exactly the call of the module text** ([the example of a kind of action: a call](c2-model-store/12-module-text-format.md#the-example-of-a-kind-of-action-a-call)) — the valid time, the entities with their parts given, a reason, and the request key. So an example in a module is a valid request, and there is one shape to learn. **Who acts, the task, and on whose behalf come from identity, never from the body** — as the door already fills the task from the one-time permission (D-95). The answer is one of the gate's five (D-98); "recorded" names the identifiers of new entities (D-159).
2. **The valid time when the caller names none is given by the write gate**, at the action's place in the order, **equal to the recorded time** — one reading of the kernel's clock, in one place. The doors change no content (D-194, point 3). *Changes the wording of D-188*, which placed this default at the doors ([C5](c5-reactions-and-clock.md#the-clock-and-now)); its source, the kernel's clock as the instant, stays. Answers the hole "the valid time when the caller names none" of the draft.
3. **Several actions in one request, and request keys.** A door of the system's own, **"submit several"**, in both protocols: a list of actions in order, of any kinds, **each with its own request key**; the writer chooses **stop** at the first rejection (the default) or **continue**; the answer is a list in the same order (D-93). The door of a kind takes one action. **A request key is required at every door that writes**, in the main and scenario kernels (none in an example kernel, D-99): without one, the envelope is not complete — refused at the door as not readable as a request (D-194, point 3). An agent must make unique keys; a key used again with other content is an error at the door, visible, so nothing is lost in silence (D-97, rule c).
4. **A rejection is an answer, not a failure of the request:**

| What happens | HTTP | MCP |
|---|---|---|
| An answer of the gate — recorded, rejected, the first result for this key, not tried | 200, the outcome named in the body | A tool result; **a rejection marked as an error of the tool**, with every reason, so the agent's model sees it — *D-245:* a list of several actions marked so when any is rejected |
| A refusal at the door — not recognised, a rate limit, a size, not readable; *D-226:* a key used again with other content | 401, 429, 413, 400; 409 | An error of the protocol |
| A system error (D-102) | 503, safe to send again with the same key | An error of the protocol |

   The field of the outcome is always present, and a client must read it: a careless client could take 200 for success. *D-224:* **an answer that does not succeed always carries a code from the system's catalogue and whether it may be tried again** ([§4](../4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again)).
5. **The general door "add facts".** Its body: facts as written — entity, property, value, marks, each with its valid time — the source (FACT-19), a reason, and the request key. **A recorded time sent by the caller is not used** (FACT-15). **Who may: only a person holding the right "may add facts directly"**, content in the base module Permissions as "may freeze" (D-164), **checked by the write gate at stage 3** — *a widening of the gate, closed (D-99), named openly* ([C4](c4-write-gate.md#checking-one-action)). An agent never: an action with no kind is never in a workflow's "may do" (D-71, D-95). **Migration** comes through "submit several" with "continue", in valid-time order (D-29).
6. **Files waiting for their action.** A door **"upload a file"** answers with its fingerprint — **the same answer whether the file was already in the store or not**, so it reveals nothing. **The uploader is recorded in the waiting room.** **A file is attached only by an actor who uploaded it within the waiting time** — proof of holding it — also when the store already holds it; otherwise anyone who saw a fingerprint could attach a file closed to them and read it through their own action (D-25). *A widening of the gate, named openly* ([C4](c4-write-gate.md#checking-one-action)). **The waiting time is 24 hours**; then an orphan file is removed; a file named by an action is never removed ([C1](c1-kernel/01-concept.md#files)).
7. **Writing in a scenario.** **The same doors, at the address of the scenario's kernel** (D-178). **The door "move the clock forward"**: forward only, never back, for those who may write in the scenario; the move is a fact of the scenario (D-188, D-193). **Assumptions in bulk** — "every price +10%" — **need no new mechanism**: the client reads the prices and sends "submit several" with actions that change the price — an agent through kinds of action, a person holding the right also through the general door; counted in the rate limits (D-105). *Rejected for v1:* a door that computes a formula over a set and writes the results — a new mechanism of writing; noted for part G if agents struggle. **"Check only"** (D-98) is in both protocols, only for a client registered as a person's own application (D-173); an agent never sees it.

**Tested on six cases** (1 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Restaurant | A waiter's application sends an order twice, on a weak signal | ✓ The same key: the first result |
| 2 | Finance | Migrating 50,000 old invoices | ✓ Through the general door by a holder of the right, "continue", in valid-time order; the recorded times in the old file not used |
| 3 | Logistics | A courier reports five deliveries, each with its own hour | ✓ One request of five actions |
| 4 | Clinic | Budi attaches the fingerprint of someone else's prescription | ✓ Rejected: he did not upload it. ✗ Without point 6, he could read it |
| 5 | Retail | An agent tries "prices +10%" in a scenario, then moves its clock to the end of the month | ✓ Actions that change the price sent together to the scenario's kernel, counted in the rate limits; the clock moves forward only |
| 6 | Sales | An agent tries the general door | ✓ Rejected by the write gate, and the rejection recorded |


### Messages from outside

*(D-197)* Root question: **how does a message that comes by itself, or an answer to our own call, become an action — once, and with its sender known?** *D-245:* while the organisation's writing is closed, a message is answered `writing_closed` and its sender tries again [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section). **Kept:** the incoming mapping — card, sender, match, one kind of action, fields to parts through changes from a fixed list (D-81); the sender recognised by identity before anything is read (D-175, D-178). **The doors in carry out the match and the changes** the mapping declares — meaning written by its author, not guessed; a value they cannot change goes on as written (D-194, point 3); **finding or creating an entity is the write gate's** (D-96, D-159).

1. **Answers to our own calls.** **An answer is only the reply on the same call.** **Its request key is derived from the decision to send that it answers** (D-22), so an answer received twice — after a crash, say — gets the first result. **What comes later by itself is a new message**, even about something we sent — a bank's "paid" three days later: it comes through an ordinary incoming mapping with its own number, and finds its entity by the outside identifier recorded from the answer.
2. **An answer that is a refusal** — the outside refuses our call, an address not valid — **is not mapped**: the doors out record it as the result of sending, **"refused by the recipient"**, with its code and text, and the responsible person is told (main path 6, step 4). A passing fault — the outside server down, no reply in time — is tried again by the doors out — *made precise by D-211:* where it is safe; a call whose outcome is not known, on a mapping not safe to send again, is recorded "outcome unknown" ([C11](c11-doors-out.md#delivering-once)). So one mapping reads one kind of successful answer.
3. **Senders, one or many.** Every sender has its own incoming address (D-178). **A mapping's sender is one outside system, or every outside system of a concept** — thirty suppliers on Uniti each keep their own address, secret, and entity, and each is the actor of its actions. **The request key is the sender with the message's number** — a key is unique per actor (D-97, rule d). *D-215:* the number may be read from a header of the call — another Uniti sends the key of the sending there ([C11, delivering once](c11-doors-out.md#delivering-once)).
4. **The match** stays as in the draft: a field equal to a fixed text, all holding. **Two mappings of one sender that can fit one message are refused at freezing** — with "equals" only, an overlap can be computed exactly — *a widening of the freeze gate, named openly* ([C10](c10-module-lifecycle.md#freezing)). **A message that no mapping fits is answered "received"**, records nothing, and leaves a technical log: a provider sends many kinds of events, and refusing those not mapped would make it send them again and again, or switch our address off.
5. **What the sender is told.** A message recorded, or rejected by the write gate, is answered **200, "received"**: sending it again changes nothing, its key being the same (D-97, rule b). **A rejection is told to the module's responsible person**, as for its reactions (D-190) — *a widening, named openly* ([C5](c5-reactions-and-clock.md#a-reactions-own-action)). A refusal at the door — a false signature, a rate limit, not readable — is answered as an error (D-194, point 3).
6. **Formats, and reading values.**

| What | Rule |
|---|---|
| Formats | **JSON, a web form, and CSV** — each row one message, its fields named by the header; *D-207:* a CSV file answered as "submit several", a list in the order of its rows, always going on ([Closing](#closing)). **XML is not in v1**: it has several readings, so it is changed outside first — *a limit stated openly* |
| Numbers | Read from their digits, never through a machine fraction — as in the draft |
| Times | The four formats of the draft |
| A message in an example | Held as text — as in the draft |
| Text | **Every text that comes in is put in the Unicode normal form NFC, at every door** — a change of shape, not of content, as the module text keeps text (D-160): otherwise "José" from one system does not find "José" with us, written in another order of characters. **The raw message, when kept, stays as received** |

7. **The raw message as evidence: a mark on the mapping, not kept by default.** Marked, the raw message is attached to the action as a file — stored by the doors in, its uploader the sender (D-196, point 6) — and read under the read rules of the facts that refer to it (D-25), redacted with personal data (D-55). So personal data does not pile up without a reason. *Rejected:* always kept — personal data piling up; never kept — no evidence for an audit.

**Holes of the draft answered:** [mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings) 6 (point 4), 7 (point 6), 8 (`when_new`, by D-159), 12 (point 3), 14 (point 6), 16 (point 7), 22 (point 6); *at the closing, by D-206:* 4, 10, 11, 15, 19, 20 ([the format](c2-model-store/12-module-text-format.md#the-incoming-mapping)).

**Tested on eight cases** (2 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Stripe sends the same event twice | ✓ The same sender and number: the first result |
| 2 | Banking | "Paid" comes three days after our call | ✓ A new message; it finds its invoice by the outside identifier |
| 3 | Between organisations | Thirty suppliers send order confirmations | ✓ One mapping for every supplier's system |
| 4 | Payments | Stripe sends an event we did not map | ✓ Answered "received"; nothing recorded |
| 5 | E-mail | The e-mail provider refuses an address not valid | ✓ "Refused by the recipient" recorded; the responsible person told |
| 6 | Clinic | A patient's name comes in another Unicode form | ✓ Put in NFC; the patient found |
| 7 | Migration | A CSV file of old customers | ✓ Each row one message |
| 8 | Logistics | A courier sends only XML | ✗ Not in v1; changed outside first — a limit stated openly |


### Reading out

*(D-198)* Root question: **in what shape does meaning leave through the doors, and how does a reader — a person or an agent — find and follow it?** **Kept:** every reading goes through the read gate, the one judge (D-107, D-179); the evaluator knows one form of question — a formula, the points of asking, the asker (D-101); honest answers (D-102); traces and three layers of explanation (D-103).

1. **The doors for reading, and their points of asking.**

| Doors | Content |
|---|---|
| **Generated per concept** | **Read one entity** — its properties, the references it holds, and **"what refers to it"**, grouped per kind of reference and opened page by page, from the kernel's index of references (door 10, D-56), only entities there for the reader; **a list of the concept**, page by page |
| **Generated per named reading** | Its parameters in, its table out (point 3) |
| **The system's own** | Free questions; explain; search; the list of things to handle; fetching a file; pin and unpin (points 5 – 7). *Added since:* "rejections" (D-201); "corrections" and "repeated questions" (D-205, [the learning loop](#the-learning-loop)); **"the state of the installation"** — only what touches the promises to the organisation (D-240, [§4](../4-cross-cutting.md#the-boundary-between-operator-and-organisation)) |

   **Points of asking**, the same at every door for reading: the valid time — by default now, from the kernel's clock (D-188); as known at — by default the latest knowledge; **"at least as of position *N*"** — empty by default, for reading one's own writes (D-119); the kernel — the main one, or a scenario's address (D-178). **The schema per reader:** the list of MCP tools and the OpenAPI document are made per request, the read gate deciding which part a reader sees (D-110, D-183). So a reader — a person or an agent — follows the graph of the data **both ways** in simple steps.
2. **One shape for every cell — never `null` or 0 in silence** (D-25, D-102): **a value**, with its unit; **not computable**, with its reason; **closed to you** — *D-207:* also a free question refused at layer 1, naming the property that closes it where its card is open to the asker; **not answered**, with its reason — too costly, or closed in the middle of computing. **The head of every answer** holds its points of asking, its scope **"as far as you may see"** (D-183), and the marks of freshness (D-102). **An entity that does not exist and one closed are answered exactly alike** (D-186): 404 with the same body over HTTP, the same result in MCP. *D-240:* **the answer of a fault of the system carries the request's number**, for the operator to find its line ([§4](../4-cross-cutting.md#the-boundary-between-operator-and-organisation)).
3. **The named reading — its form.** A form of the system's own in the module text — *an extension, named openly* ([the module text, cards](c2-model-store/12-module-text-format.md#cards)), its existence decided by D-195. It has an address, so its door's name is stable (D-195, point 2).

| Part | Content |
|---|---|
| Card | Label and definition by language, as every card |
| `parameters` | As a calculation rule's. **It may read the reader** — `{"op": "reader"}`, as a read rule does: "the claims waiting for *my* approval" |
| `formula` | In the standard's language; its result a collection of rows (D-101, point 3) |
| `columns` | The fields of each row, each with a label by language |
| `order` | What it is sorted by, for reading page by page |
| `work_list` | The mark: **the evaluator keeps a ready list** for it (D-119), updated while following the stream |
| Examples | **"Starting facts → the table expected"**, a kind of example, run at the freeze gate (stage 5) |

   No new machinery of computing: **a named reading is a free question frozen in a module**, checked by the same compiler.
4. **A named reading has no read rule of its own.** It is judged **as a free question**: every column and every filter must be readable by its reader, in the two layers (D-101, point 5; D-107). **The one way to open a summary stays the computed property**, under its own read rule (D-183) — no second way to open what is closed. *Rejected:* a read rule per named reading — a second way to open closed data, harder to check.
5. **Search — a way in, not the power of asking.** **The mark "searchable"** is put on a property of type text — *an extension of the system, named openly*; the compiler refuses it on another type. **The door "search"**: a text and, if wanted, a concept → the entities that match, by exact match, the start of a word, or a part of a word (D-122); **matching only values the asker may read**, over the entities there for the asker (D-119, D-183). It finds where to start — "which Budi?"; asking is the free question, the named reading, and following references. **Search by meaning** — over free text, with vectors — **is not in v1**: it would add an engine and a reliance outside; taken up in part G, by its tests.
6. **Explanation in words.** **The door "explain"**: an answer, one of the five kinds of explanation, and a depth (D-103) → **the mechanical explanation**, from the trace and the cards' labels, in the reader's language (*D-225:* [§4](../4-cross-cutting.md#the-language-of-messages)). **Its sentence shapes are a closed list of the system's own**, one per kind of step of a formula; a module writes nothing for it. **Every number names the address of its node in the trace**, so an agent can cite it without computing (D-103, point 6). *D-262:* it names **the clauses of the rules on its path** ([C13](c13-presentation/03-text.md#a-rule-and-its-clause)). Always available and always the same; an AI's narrative is only a view on top of it (D-108).
7. **Three small doors.**

| What | Rule |
|---|---|
| **The list of things to handle** | A door of the system's own, **"my list"**: groups per reaction and cause, with a count, each opened page by page (D-190) — rejections of the system's actions, "failed", "not sent", the firings set off by knowledge later corrected (D-193), and the messages coming in that were rejected (D-197) — *D-207:* each may be sent again by the responsible person, and a message number used again with other content is put here too ([Closing](#closing)); released like an answer (D-193) — *D-239:* **the one place for what asks a person to act**, each item naming how to handle it: also proposals waiting for the approver, summaries of attacks for the administrators, conditions that cannot be computed, a paused module, a withdrawn or deprecated version still installed; the business's work lists stay in named readings; **an agent in a conversation may read the list of the person it acts for**, handling an item only through kinds of action ([§4, what the organisation sees](../4-cross-cutting.md#what-the-organisation-sees)) |
| **Navigating documents by meaning** | **No new mechanism**: a document is reached through the entity that refers to it, or through a named reading over the base module Documents — "the invoices of supplier X in 2026" (D-34). A file is fetched by its fingerprint, released whole if a fact in force that refers to it is readable (D-183) |
| **Pinning kept values** | The doors **"pin"** and **"unpin"**, for a computed property or a named reading, **for administrators only, from a person's own door** (D-173); they change no result (D-106). Discarding and rebuilding stay operator procedures (D-107, door 10) |

**Tested on eight cases** (2 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Insurance | "Claims waiting for my approval, oldest first" | ✓ A named reading marked as a work list, the reader as its parameter |
| 2 | Inventory | The head of a warehouse reads "stock per warehouse"; cost prices are closed to that person | ✓ The cells of stock value "closed to you"; a total the module opens as a computed property shown |
| 3 | Clinic | A receptionist searches "Budi"; diagnoses are closed | ✓ The search matches names only |
| 4 | Sales | A reader approves an order, then opens the list at once | ✓ With "at least as of position *N*", the order is gone from the list |
| 5 | HR | A reader asks for an employee closed to them, then one that does not exist | ✓ The same answer exactly |
| 6 | Finance | "Why did this number change since the October report?" | ✓ Explained in Indonesian, every number citing its node |
| 7 | Documents | "The invoices of supplier X in 2026" | ✓ Through a named reading, with no new mechanism |
| 8 | Agents | An agent asks for the list of MCP tools | ✓ Only the readings and concepts that may be open to it |


### Limits of mechanism

*(D-199)* Root question: **how do the doors keep the machine safe from too much, without ever judging meaning?** **Kept:** the doors refuse only for a mechanism — not recognised, a rate limit, a size, not readable — and a refusal at the door is not testimony: it leaves only a technical log (D-110, D-194). The limits **protect the machine, not meaning**, so they are not content of modules. **Every number below is an assumption**, measured again in the load test of the whole system ([§6](../6-implementation.md#testing), stage 3). *D-243:* the doors and identity's check add ≤ 50 ms (p99) to the core's target; a message from outside the same ([§6](../6-implementation.md#targets-and-failure-criteria)).

1. **What is counted, and per whom.**

| Counted per | For |
|---|---|
| **The client and the login**, from identity | Every request once the caller is recognised |
| **The network address of origin** | Requests before the caller is recognised: the login pages, and failed signatures. *D-230:* treated as personal; in the technical log for 30 days ([§4](../4-cross-cutting.md#the-address-of-origin)) |
| **The organisation** | A ceiling for the whole organisation, so that on a shared infrastructure one organisation does not take the others' share — the pressure of "many organisations" (D-114) |

   The counters live in the doors and hold no meaning (D-194, point 4); a restart sets them to zero — accepted, since a restart is rare.
2. **Four counts.**

| Count | Rule |
|---|---|
| **Requests** | Every request, reading and writing |
| **Attempts to write** | Every action the write gate takes up, **attempts in a scenario included** (D-105), so a scenario is never a cheaper door |
| **Attempts rejected again and again** | A count of its own, tighter: over it, **writing from that client is held back for a while** — against an agent sending a wrong action again and again (D-95, point 3), and against guessing a hidden value by trying |
| **The load of questions** | **Counted in the evaluator's units of work, not in requests** — the work it already counts for its limit on cost (D-102): one heavy report weighs as much as many light reads |

3. **Starting numbers — assumptions.**

| Limit | Default |
|---|---|
| Requests per client | 20 a second, bursts to 100 |
| Attempts to write per client | 10 a second |
| Attempts rejected again and again | 100 in 10 minutes; then writing held back for 10 minutes |
| The load of questions per client | At most a quarter of the evaluator's work in a minute |
| The body of a request | 10 MB; "submit several" at most 1,000 actions |
| Facts in one action | 10,000 |
| One file | 25 MB |
| The waiting room per client | 1 GB in 24 hours |
| One page of a list | 50 rows by default, at most 500 |
| A message from outside | 10 MB |

   A migration of 350,000 actions is 350 requests of 1,000, far above 10 a second — so **the operator may raise a client's limits for a while**.
4. **Who changes them: the operator.** The system gives the defaults; **the operator may change them per organisation and per client** — for a migration, say — since the limits protect the machine, which is the operator's. *Not now:* an organisation's administrator changing them under the operator's ceiling — may be added later.
5. **Failed passkeys and signatures** (D-178).
   - **A failed passkey is slowed, never locked**: the wait grows per login and per address of origin. A lock could be used by an attacker to lock someone else out.
   - **A false signature is counted per address of origin, not per sender**: counted per sender, an attacker flooding Stripe's incoming address with false signatures would block Stripe's real messages too.
   - **A sender is never switched off automatically.** Every failure goes to the technical log — *D-220:* the operator told of floods; over a threshold, a summary recorded as a fact and the administrators told ([§4](../4-cross-cutting.md#watching-attacks)).
6. **What the caller is told.** **429, with "try again after *N* seconds"**; the same in MCP, in words an agent reads. A refusal for a limit **is not a rejection of the write gate**: nothing recorded, no request key used, so the action may be sent again with the same key (D-97, rule f).

**Tested on seven cases** (2 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Agents | An agent sends the same wrong action 500 times | ✓ After 100, its writing held back 10 minutes; the rejections seen by its responsible person |
| 2 | Migration | An insurer's data of 350,000 actions | ✓ The operator raises the migration client's limits for a while |
| 3 | Clinic | An agent asks a heavy report again and again | ✓ Counted in units of work: held back though its requests are few |
| 4 | Payments | An attacker floods Stripe's address with false signatures | ✓ Held back per address of origin; Stripe's real messages still come in |
| 5 | Identity | Someone tries to log in as Sari again and again | ✓ Slowed; Sari not locked out |
| 6 | Many organisations | Month-end in 1,000 organisations at once | ✓ The limit per organisation keeps the others' share; the numbers measured in the load test |
| 7 | Scenarios | An agent tries thousands of times in a scenario | ✓ Counted with its real attempts |

### MCP tools

*(D-200)* Root question: **which tools does an agent see, and how does its identity limit them — without the list becoming the guard?** *Answers Q-13.* **Kept:** one list of doors served through HTTP and MCP ([the shape of the doors](#the-shape-of-the-doors), D-195); the schema per reader made per request (D-198); an agent acts only through kinds of action (D-71); its authority the rights of the party represented ∩ its workflow (D-83), with no workflow never personal values (D-180); the token names the task, and the task its workflow (D-175).

**Fixed from outside** (MCP, revision of 28 Jul 2026; checked 2 Dec 2026): the list of tools **may differ by the caller's authorisation**, but must not differ per connection or change as a side effect of other requests; it has no limit on its length; a server may tell its clients that the list changed; an error of a tool is returned in the tool's result, so the model sees it — as a rejection is an answer (D-196).

1. **What the list holds, by caller.** The token gives the task, the task gives the workflow (D-175).

| Caller | Tools in its list |
|---|---|
| **An agent woken by a reaction** | The kinds of action in its workflow's "may do", each described as **direct** or **proposal** (D-83), the draft operations only where the workflow names them; reading under its "may see" |
| **An agent in a chat, within a workflow** | The person's rights ∩ the workflow |
| **An agent in a chat, with no workflow** | The kinds of action the person may use; reading as the person, **with no values of personal properties** (D-180) |

   **Never in an agent's list:** approvals, freezing, installing, "check only", the general door "add facts", pinning, and changing its own workflow's settings.
2. **The list is clarity, not the guard.** A call is judged by the write gate and the read gate whatever the list holds: an agent calling a kind of action not in its list is rejected as any caller would be (D-03).
3. **Too many tools: a joint way above a threshold.** Under the threshold, **one tool per kind of action** (D-71). Above it, the list holds the system's tools, **"find tools"** — kinds of action with their schemas — and **"call a kind of action"**, which names the kind's address and its parts: the same kind, the same schema, the same checks. An insurer may have hundreds of kinds of action, and a language model given hundreds of tools chooses wrongly more often. **The threshold is an assumption — 40 tools in one reader's list — tested in G3.** *Not tested by G3's test (D-202): it stays an assumption.* *Sharpens D-71's "one MCP tool per kind": while the list is under the threshold.* *Rejected:* always one tool per kind — the agent flooded; always the joint way — the detailed schemas lost, though most workflows have few tools.
4. **The system tool "my task".** It answers the letter of assignment — purpose, brief, and subject of the task; **every limit with its use so far** ("42 million of 50 million"); and the life left. Computed by the evaluator, released through the read gate. So an agent knows its limits before it is rejected, not by trying.
5. **Tools only.** In v1 everything is served as MCP tools; MCP's resources and prompts are not used — tools are what clients support most widely. The form of the model given through the tools: a map and cards (D-202, [the form of the model for agents](#the-form-of-the-model-for-agents)).
6. **The list changes when a module set is installed.** The server tells the clients that listen that the list changed, and they ask for it again. Nothing else changes it (point "Fixed from outside").
7. **Authorisation, checked against the revision of 28 Jul 2026: identity's design holds** — registering by the client's document is now preferred and dynamic registration deprecated; an authorisation server of the server's own and issuers per organisation are allowed. Three details for the implementation are noted in [C7](c7-identity.md#who-comes).

**Tested on six cases** (2 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | The purchasing agent woken by a reaction | ✓ Only "propose an order" and "write a task note", and reading for this task's goods |
| 2 | Insurance | Sari chats with Claude with no workflow; 300 kinds of action | ✓ The joint way: find tools, then call the kind |
| 3 | Purchasing | An agent calls "approve an order" through "call a kind of action" | ✓ Rejected by the write gate: approvals never come through an agent |
| 4 | Sales | An agent wants to know its limit left before making a quotation | ✓ Through "my task" |
| 5 | System | A new module installed while an agent is connected | ✓ The change told; the agent asks for the list again |
| 6 | Identity | An agent's token used after its task ended | ✓ Refused at the door; the client sent back to the page of allowing |

### Agents at work

*(D-201)* Root question: **how does an agent work inside its workflow — what it is handed, what it may touch, how it says it is unsure, and how it learns from what was refused?** **Kept:** the form of a workflow, a fence and a brief (D-83); its limits checked at stage 3 of the write gate (D-95); the group handed with its members (D-191); the tools made from the task ([MCP tools](#mcp-tools), D-200).

1. **The holes of the draft** ([agent workflow](../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)), sorted:

| Sorted | Holes |
|---|---|
| **Answered by decisions since** | 9 — the responsible person by default the installer (D-190), the summary an outgoing mapping; 11 — draft operations guarded by the module lifecycle (D-169), in an agent's list only where named (D-200); 12 — the task an entity of the base module System (D-85); 16 — "only the subject of the task" (D-159); 19 — every reason of stage 3 named (D-93); 20 — settings of the whole organisation on the organisation's own entity ([C10](c10-module-lifecycle.md#installing), D-161); 21 — the group's key and members, each with `since`, `learned`, `late` (D-191). Also the list of firings set off by knowledge later corrected (D-192), on "my list" (D-198) |
| **Accepted as in the draft** | 1 — `subject` always a collection, `subject_key`; 2 — no reader written; 3 — no closing; 4 — a proposal unless `direct`; 6 — a limit of value a property of one entity of the action; 7 — day, week, month, a week from Monday, in the organisation's time zone; 8 — "only for" a setting with many references; 13 — a chat task has no subject; 14 — an example has state; 15 — an entry naming properties makes the entity there, chosen by Fareza on 16 Nov 2026; 18 — limits of value and "only for" on direct actions only, a proposal judged by the person who approves it |
| **Decided here** | 5 (point 2), 10 (point 3), 17 (point 8) |

2. **Limits that differ by person or by branch** (hole 5). **One set of limits per workflow in an organisation, a common ceiling.** A difference by person is carried by **the person's own rights**, since the agent acts with the person's rights ∩ the workflow (D-83): Sari's limit of 5 million on discounts holds for her agent. A difference by branch is written as **two workflows** in the organisation's own module. No new mechanism. *Weak, stated openly:* an organisation with many branches writes several workflows.
3. **The limit per period in a chat** (hole 10). **A chat task counts per workflow and per person; a task woken by a reaction counts per workflow**, across all its tasks. The aim of the limit per period holds both ways: a reaction firing often cannot open a thousand tasks a day, and a person cannot escape a limit by allowing again; one person no longer uses up the others' share. **Who may use a workflow in a chat:** whoever may allow a client (D-175) — safe, since a workflow only narrows. *A widening of the write gate, whose part is closed, named openly* ([C4](c4-write-gate.md#agents-and-workflows-at-the-gate)).
4. **An agent acts only on what it may see** — the detail of D-186. **Every entity an agent's action touches must be there for the agent**: the subject of every fact, and every entity referred to, **in a proposal as in a direct action**. An entity the action itself creates is excepted. The write gate asks the read gate's verdict through the declared door (§2 main paths, rule 7). **A refusal reads as "the entity is not there"**, the same answer as for an identifier that does not exist (D-186), so trying reveals nothing. *A widening of the write gate, named openly* ([C4](c4-write-gate.md#agents-and-workflows-at-the-gate)).
5. **A woken agent receives its group through "my task".** The tool "my task" (D-200) also answers **the subject**: the group's key and its members, each with `since`, `learned`, and `late` (D-191), page by page when many. No tool of its own.
6. **How an agent states that it is unsure.**
   - Every reading already says **"not computable", with its reason** (D-198), never 0 or empty (CALC-28, CALC-29).
   - **An agent says "I am not sure" by proposing instead of acting directly** — also with a kind it may record directly (the draft, rule 4) — and writes why in the reason of the action; the approver sees it.
   - **No "confidence" number on an action**: the system cannot check it, and it means something different in every model.
7. **Rejections, to find patterns.** A door of the system's own, **"rejections"**: the rejection records grouped by kind of action and reason, with a count, each opened page by page; **every record filtered by the read gate as the facts inside it** (D-110); an agent always sees the rejections of its own task. So an agent can see "four in ten orders refused: a supplier outside the list" and propose a fix — material for the learning loop, at the closing (Q-26).
8. **A dead entry** (hole 17): an entry of "may see" that reads `subject_key`, in a workflow no reaction of the set wakes with gathering, opens nothing. **A warning in the report before installing**, not a refusal: a reaction that gathers may come from another module later. *A widening of the report before installing, named openly* ([C10](c10-module-lifecycle.md#installing)).

**Moved to G3**, since both are about the form of the model: the vocabulary of the meta view (D-183), and building through closed steps and the Studio (D-66).

**Tested on nine cases** (2 Dec 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari's agent gives a discount of 8 million; Sari's limit 5 million, the workflow's ceiling 10 million | ✓ Rejected by Sari's own rights |
| 2 | Retail | The Jakarta branch limited to 50 million, Surabaya to 20 million | ✓ Two workflows; the weakness stated openly |
| 3 | Sales | Sari uses up 200 actions of a day | ✓ Budi still uses the same workflow |
| 4 | Clinic | An agent guesses the number of a patient not there for it | ✓ The same answer as "not there" |
| 5 | Purchasing | An agent proposes an order to a supplier not there for it | ✓ Rejected: a proposal is checked too |
| 6 | Warehouse | An agent woken with a group of 12 items | ✓ "My task" gives the key and the 12 members with their times |
| 7 | Finance | A report's total not computable, an exchange rate missing | ✓ The agent proposes with its reason, not recording directly |
| 8 | HR | An agent looks for patterns in rejected leave requests | ✓ The door "rejections" gives the pattern; salaries closed |
| 9 | Warehouse | A workflow reads the group's key, but nothing wakes it with gathering | ✓ A warning before installing |

### The form of the model for agents

*(D-202)* Root question: **which form of the model does an agent read, and is the graph already a semantic layer for meaning in the model?** Answers Q-03. **Kept:** views generated from the stored structure, never a second source (D-61); free questions in the standard's language, judged before computing (D-100); named readings for tables (D-195); searching inside free text outside v1 (D-198).

1. **The form: a map and cards.** An agent is given **a map**: one line per concept, with its labels in each language, what it is, its properties, its computed properties, and the kinds of action that touch it. It opens **the cards of a concept** when it needs them, in the standard's notation, with that concept's kinds of action. Both are generated from the stored module text. *Why:* in the test it was as accurate as the stored form, and about 40% cheaper for the larger model; it reads only what a question needs. The stored form was read whole every time, and already took two reads at 22 concepts. *Stated openly:* the gain is cost and scale, not accuracy; scale is argued, not measured.
2. **A free question uses every module of the set.** An agent cannot write a `uses` line. So a free question's formula is read as if it used every module of the set in force, the calculation library included, which is installed from birth (D-86). *Sharpens condition 2 of free questions* ([C3](c3-evaluator.md#the-questions-that-can-be-asked)).
3. **A formula's errors go back to the agent.** When the compiler refuses a free question, the answer names the rule and the name at fault, in words an agent can act on: for example "the local name `paid` equals a choice name; rename it". The agent corrects it and asks again, as an ordinary new question. *Sharpens condition 4 of free questions* ([C3](c3-evaluator.md#the-questions-that-can-be-asked)).
4. **A measure the organisation defines is a computed property in the model.** "Claim ratio" and "premium overdue" are written once, on the organisation's own entity or on the concept they belong to, with the period as a parameter. Without them, two agents answered the same question two ways: one chose a definition, the other refused. No new form is needed: a computed property already does this, and a named reading stays for tables (D-195). So named readings weigh more for measures, written as computed properties.
5. **No other names on cards, for now.** None of the 24 questions in the users' own words failed: the label in each language and the definition bridged them. Revisited if a later test fails.
6. **Hints need no form of their own, for now.** Actions passed 12 of 12, with every required part right; the agents also named the checks the model does not make itself. Answers the question left by D-195.
7. **Is the graph already a semantic layer?** **For meaning in the model, yes, at this size:** the right concept was found in 120 of 120 answers, from the map and cards, with no vectors. **For meaning inside free text:** the agents found the free-text property and said it must be read, in 11 of 12; searching inside it stays outside v1 (D-198).
8. **Two traps of the standard's language for agents:** a local name equal to a choice name, and the sum of an empty collection having no unit. Sent to the standard as candidates (CF-48, CF-49); point 3 handles the first meanwhile.

**The test** ([the check](../../test/Q-03-agent-view/README.md)), run 2 Dec 2026, with the answers expected and the pass criteria approved by Fareza before it ran:

- **Material:** three organisations, trading, a clinic, and an insurer, of 21 – 24 concepts each, every rule checked by the standard's reference calculator on sample data. 30 questions in users' words: direct, other words, formulas, absent, free text, and actions.
- **Runs:** two forms × two models (Sonnet, Haiku), 12 runs. Each was a fresh session started inside a folder holding only its view and its questions, with reading tools only; the files it read were taken from its tool calls, not from its own list.

| Measure | Result |
|---|---|
| Right concept found | 120 of 120 |
| Fabrications | None |
| Passed by the key, of 30 | 29, 29, 29, 28 |
| Formulas with the right logic | Sonnet 6 of 6; Haiku 5 of 6 |
| Words that are not labels | 24 of 24 |
| "Not in the model" said honestly | 12 of 12 |
| Actions | 12 of 12 |

**Criteria met:** the semantic layer (at least 9 of 10 in every domain, no fabrication); formulas (at least 4 of 6). **Not proved:** that map and cards is more accurate (point 1). *Limits stated openly:* one family of models; medium size; one question per kind and domain; two variants of the sample data did not separate (no premium in arrears; the bill date and the visit date fall the same way). *Not tested here:* the threshold of tools (D-200), still an assumption.

The rest of G3 decided since: the vocabulary of the meta view (D-183), by D-203 ([C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints)); building through closed steps and the Studio (D-66), by D-204 ([building through the Studio](#building-through-the-studio)).

### Building through the Studio

*(D-204)* Root question: **how does an agent build a module, and how does a measure the organisation needs get into the model?** **Kept:** the Studio as a meta module, with a floor that never depends on it (D-66); the closed list of draft operations, derived from the forms, guarded by C10 (D-164, D-169); an expected result written by an agent stays a proposal (D-77); freezing, confirming, and installing only from a door a person uses directly, the system's confirmation page (D-165, D-167, D-173); a developer may edit a module document directly (D-61); the map and cards (D-202); the meta view of a draft with its findings (D-203).

1. **The Studio's agent is an ordinary agent workflow of the Studio module.** Its "may do" names draft operations, its "may see" the meta view of drafts and sets, and its brief holds the procedure. An organisation may write a building workflow of its own. No special mechanism: limits, rights, and rejection records apply as to any workflow.
2. **A draft is read in the same form as an installed set: a map and cards**, with its holes. **Every finding of the compiler on a draft goes back in words an agent can act on** — not only a formula's errors (*widens* [the form of the model for agents](#the-form-of-the-model-for-agents), point 3).
3. **An agent never sends a whole module text; it uses draft operations only.** A person, such as a developer, may still send a module document through the floor. *Why:* agents writing raw files failed in the PoC; the judge is the same either way.
4. **The Studio's brief holds guidance, not rules:** an order of work it suggests; and **the definition of a measure is chosen by a person** — the agent offers the choices and writes the one chosen into the card's definition. What guards is still the one judge, and a person confirming the expected results.

**Traced on case 5 of the seven** (3 Dec 2026): an insurer's agent builds "claim ratio".

| Step | What happens | Rests on |
|---|---|---|
| 1 | The finance manager opens a chat with the Studio's building workflow | The person ∩ the workflow (D-200); "may draft" (D-164) |
| 2 | The agent reads the map of the installed set: claim payments, premium payments, line of business | D-202 |
| 3 | The agent offers definitions of the ratio; **the manager chooses** claims paid ÷ premium paid | Point 4 |
| 4 | The agent starts a draft of the insurer's own module and adds the computed property "health claim ratio (period)" | Draft operations (D-164) |
| 5 | It asks for holes; a local name equal to a choice comes back in words, and it renames it | Point 2; D-202, point 3 |
| 6 | It adds an example expecting 0.325 and runs it | D-77: a proposal |
| 7 | The manager confirms the expected result, freezes, and installs, in one confirmation on the system's confirmation page | D-165, D-167, D-173 |
| 8 | Who may read the ratio: the read rule of the organisation's concept covers it; the organisation's own module may close it to all but finance | D-82, points 2 and 3 |
| 9 | Every later question "claim ratio this year" is answered through the property: one number | D-202, point 4 |

**Run:** the property, in the insurer's own module over the test's insurance module, with its example, passes with 0.325 ([appendix](../../appendix/meta-vocabulary-check.md#case-5-a-measure-built-through-the-studio)). No hole was found; part G is complete.

### The learning loop

*(D-205)* Root question: **can an agent learn from what happens — refusals, corrections, outcomes, repeated questions, its own workflow — and propose improvements, assembled from the mechanisms with no special one?** Answers Q-26, by the paper test planned for this closing (D-170). **Kept:** four steps, each in its component — understand (the map and cards, D-202), see evidence, propose and test (a scenario kernel, D-40; a draft, D-164), a person decides (D-165, D-173); three kinds of proposal — a setting as an ordinary fact with approval (D-79), a rule in the organisation's own module through the lifecycle, a fix to another owner's module offered to its owner or patched in one's own (D-24, D-169).

**Traced on five cases** (3 Dec 2026), one per way of learning, chosen before the test:

| # | Learning | Domain | Case | Result |
|---|---|---|---|---|
| 1 | From refusals (L1) | Trading | 4 of 10 purchase orders refused, "supplier not on the approved list"; the agent proposes adding supplier X; a person approves | ✓ The door "rejections" (D-201) → a proposed action → an approval |
| 2 | From corrections (L1) | Clinic | A BPJS patient's share corrected 37 times in October, since a community module's rule is wrong; the agent patches in the clinic's own module and offers the fix to the owner | ✗ → ✓ by point 1: no door showed corrections, and no formula can count them, since a formula reads at one point of knowledge (`form/06` §2.5) |
| 3 | From outcomes (L2) | Finance | Reminders on day 7 against day 14: how many paid within 14 days; tried in a scenario; a setting proposed | ✓ A free question over facts → a scenario → a proposed setting. *Assumes* a message sent leaves a fact a formula can read — noted for C11; *answered by D-211* ([C11](c11-doors-out.md#delivering-once), point 3) |
| 4 | From repeated questions (L3) | Insurance | "Claim ratio" asked again and again by many people; the agent proposes a computed property | ✗ → ✓ by point 2: a free question leaves no trace (D-100), and the record of releases holds only personal values (D-179) |
| 5 | Improving its own workflow (L4) | Sales | 70% of the sales agent's discount proposals declined "above 10%"; the brief of its workflow improved | ✓ Through the Studio's agent (D-204); ✗ → ✓ by point 3 on one side |

**Every other step is assembled from what exists:** the doors for reading, free questions, scenario kernels, draft operations, proposed actions, and the confirmation page. **No mechanism of its own for learning** (D-05).

1. **A door of the system's own, "corrections"** — the twin of "rejections". Corrections and retractions grouped by concept and property, counted per period — *D-298:* by **recorded time**, when the correction was made —, each opened page by page, with their required reasons (FACT-21); **every one filtered by the read gate as the facts inside it** — *D-207:* a correction of a value closed to the reader neither appears nor counts, and a reason is readable only where every fact of its action is; anyone may open it, filtered. No new record: they are already in the kernel. *A widening of the system's own doors, named openly.*
2. **The evaluator counts the shapes of free questions per period.** A shape is a formula with every fixed value taken out: no name of a person, no number. **A door of the system's own, "repeated questions"**, gives the shapes asked most, with their counts, **only to a reader who may read everything the shape names**; *D-207:* a question refused is not counted. A small new record: not facts, no personal values. It is also where the measures worth writing as computed properties are found ([the form of the model for agents](#the-form-of-the-model-for-agents), point 4). *A widening, named openly.* *Rejected:* no record — learning from repeated questions would depend on a person noticing.
3. **An agent never drafts the card of the workflow it runs under.** C10 refuses such a draft operation; the change is drafted by a person, or by an agent under another workflow ([C10](c10-module-lifecycle.md#closing)). In line with "never in an agent's list: its own workflow's settings" ([MCP tools](#mcp-tools)). *Rejected:* allowed with a mark in the differences — safety would rest on a person's attention.

### Closing

*(D-207, 3 Dec 2026)* By the plan's closing: the learning loop traced (D-205), the two forms brought into the specification (D-206), a blind paper test, a consistency check, and a comparison with the plan ([CLAUDE.md](../../CLAUDE.md) §8, rules 11 and 14).

**The blind paper test.** Nine cases, their expected results written before the test, approved by Fareza, and hidden: a payment amount that does not read as a number (payments); one mapping for thirty suppliers, one confirming another's order (between organisations); a count over diagnoses closed to the asker (clinic); a claims agent changing what is outside its subject (insurance); an agent proposing for an employee closed to its person (HR); a version removing a property an outside application reads (trading); the door "corrections" with salaries closed (finance); the Studio's agent asked to raise its own workflow's limit (school); 350,000 customers by CSV (migration). A fresh session traced them in a folder holding only a copy of the specification and the standard's normative text, with the tools to read and search, and no other ([appendix](../../appendix/doors-in-blind-test.md)). **All nine held as expected**; in the clinic, the question is refused before computing, as decided (D-101, point 5) — not a number, not 0.

**Its 26 notes, sorted** ([appendix](../../appendix/doors-in-blind-test.md#the-notes-sorted)):

| Sort | Count | What was done |
|---|---|---|
| A text stale or unclear | 7 | Fixed in the consistency check: the reason "back to the sender" (§2), the writing of a number in a text, a value not changed carrying no unit, the key between organisations, "touch" against "change", a call naming no entity, the two ways of migration |
| A hole | 13 | Decided below, points 1 – 6 |
| Stated openly | 1 | Point 7 |
| Elsewhere, or already stated | 4 | A package frozen at another home (C10, Q-27); readers of a door not known, the doors keeping no record of them (D-194); a module with no facts removed with its doors (CHANGE-17); imports beside real writing, to be measured (D-29, D-155) |
| The trace mistaken | 1 | A name given again to a customer found is a replacement, accepted ([from a call to facts](c2-model-store/12-module-text-format.md#from-a-call-to-facts), rule 2) |

1. **For an agent, an entity that does not exist and one closed get the same answer at the same stage.** The check "there for the agent" at stage 3 counts an entity that does not exist as not there: both refused `not_there`, and checking stops ([C4](c4-write-gate.md#agents-and-workflows-at-the-gate)). Otherwise a closed entity, refused at stage 3, and a missing one, refused at stage 4 by VALUE-16, could be told apart.
2. **A message refused by the write gate can be sent again by a person.** Where the mapping is marked `keep_raw`, the raw message is kept with the rejection record too. **The module's responsible person may send it again from "my list"** — once the mapping or the data is fixed —, as a new attempt **whose request key is derived from the rejection record**, so the outside system's own key stays used and the new attempt is recorded once. *A widening, named openly.* *Rejected:* recording by hand only — a payment refused by a wrong mapping is easily lost.
3. **One mapping for many senders: the guard is content.** A sender of a concept may name an entity of another sender, and the doors do not judge it: **a constraint of the module** ties the actor to what it touches — "the one who confirms is the supplier of the order". **The entity of an outside system refers to the party it belongs to** ([C7](c7-identity.md#agents-and-outside-systems)), so the constraint can be written. **The Studio warns** on an incoming mapping whose sender is a concept and whose kind of action has no constraint reading the actor ([C10](c10-module-lifecycle.md#quality)).
4. **The door "corrections", sharpened.** **A correction of a value closed to the reader neither appears nor counts.** **The reason of an action is readable only where every fact of the action is**: a reason is free text, and may hold the value ([C12](c12-read-gate.md#what-is-released-and-how)). Anyone may open the door, filtered, as "rejections".
5. **An agent may not propose a change of its own workflow's settings either**: refused at stage 3 as `own_setting`, as a direct change is — in line with no agent drafting its own workflow's card (D-205, point 3).
6. **Small rules of the doors.**
   - **A CSV file is answered as "submit several"**: a list in the order of its rows, each "received" or refused at the door, always going on. Its size is the limit of a message from outside (D-199): a larger file is split by its sender; for a migration, the operator may raise it.
   - **A message number used again with other content** is an error at the door to the sender, **and put on the responsible person's "my list"**, so that nothing is lost in silence (D-97, rule c). *D-215:* the content is the body; a header — a signature with its time — is not content ([C11, delivering once](c11-doors-out.md#delivering-once)).
   - **A free question refused at layer 1** is answered "closed to you", **naming the property that closes it where its card is open to the asker**; it is not counted in "repeated questions" ([the learning loop](#the-learning-loop), point 2).
7. **Stated openly: a person writing directly can tell "not there" from "closed"** by the rejection, since "only what it may see" binds agents only. Widening it to every actor would break incoming mappings — an outside system sees nothing. Held back by the limit on attempts rejected again and again (D-199); **noted for §4** — *decided by D-221:* stated openly, the real way being "find or create" by a value, with a Studio warning where it finds by a personal property ([§4](../4-cross-cutting.md#not-there-and-closed)).

**The consistency check.** The texts fixed: §2 on incoming messages; [mappings](c2-model-store/08-mappings.md#mappings), the key between organisations — the sending side derives the number from its decision fact, the receiving side keys it as the sender with that number; [the format](c2-model-store/12-module-text-format.md#the-incoming-mapping), rules 3, 5 (workflow), and 8; [C4](c4-write-gate.md#agents-and-workflows-at-the-gate), a call naming no entity; [concept and boundaries](#concept-and-boundaries), point 5, migration. Every question left open has the section that will answer it.

**Compared with the plan:** every part A – G and the closing is done. **Decided outside the plan, each named when proposed:** the doors "corrections" and "repeated questions", and the fence on an agent's own card (D-205); sending a refused message again from "my list" (point 2). The outgoing mapping is left to C11 (D-206) — *entered by D-214*. **The doors in are closed.**

**Widened by C13** ([part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279): **a door that pushes only "this page changed"**, never content, the shell asking again through the doors of reading; the index of search over the plain form of formatted text; search over the text of clauses through the meta view. *Part I* ([channels](c13-presentation/09-channels.md#channels), D-281): **content in MCP Apps read as the agent's session**, never as the person alone; an approval only through a link to identity's page. *After the [blind paper test](../../appendix/presentation-blind-test.md) (D-291):* **a request for a page** (path 7 of [§2](../2-architecture.md#main-paths)) — the view's address, its parameters, the position — comes through the same doors: the API for the web shell, **a tool of the MCP server for MCP Apps**.

## Open

*Moved here when this file was created (1 Dec 2026):* Q-06 and Q-13 from [§2 Open](../2-architecture.md#open); Q-03 and Q-26 from [the graph](c2-model-store/README.md#open), whose part D is part G of this plan. *Answered:* Q-06, by D-195 ([the shape of the doors](#the-shape-of-the-doors)); Q-13, by D-200 ([MCP tools](#mcp-tools)); Q-03, by D-202 ([the form of the model for agents](#the-form-of-the-model-for-agents)); Q-26, by D-205 ([the learning loop](#the-learning-loop)).

### Discussion plan

Agreed by Fareza on 1 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard does not govern software or how people interact (`00-principles.md` §2), so the choices here are the system's. **The graph's part D (agents) is part G of this plan** (option agreed by Fareza, 1 Dec 2026): serving the model to agents is C6's (D-20), so the two are discussed once. Part G comes last, since it uses the tools, the reading, and the limits of the parts before it.

**Boundary:** the doors in carry and change shape, and refuse only for a mechanism — no login, a rate limit, a size — never for meaning (D-110). They do not judge writing (C4), decide who may read what or which part of the schema a reader sees (C12), compute (C3), recognise who comes or keep credentials (C7), decide what fires (C5), deliver outside (C11), or change the model (C10). **Touched only at its boundary:** displays and end-user applications — not v1's (D-07); the authenticity of module packages — Q-27, §4 (security); how the outside agent's capability is tested — Q-23, §6; technical logs and watching failed attempts — §4.

**Two of the system's forms** enter the specification with this design (D-152): **the incoming mapping** — the outgoing half and the mapping as a whole with C11 — and **the agent workflow**. Each part answers the holes of the draft that fall in it ([holes of the mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings), [holes of the agent workflow](../../test/Q-15-module-format/format.md#holes-of-the-agent-workflow)); holes already answered by a component designed since are marked so when their part starts. *Entered by D-206* ([the incoming mapping](c2-model-store/12-module-text-format.md#the-incoming-mapping), [the agent workflow](c2-model-store/12-module-text-format.md#the-agent-workflow)).

| Part | Main question | Holes of the draft |
|---|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-194)**; see [Specification](#concept-and-boundaries) | — |
| **B. The shape of the doors, and their stability** | **Decided (D-195)**; see [Specification](#the-shape-of-the-doors) | — |
| **C. Writing in** | **Decided (D-196)**; see [Specification](#writing-in) | — |
| **D. Messages from outside** | **Decided (D-197)**; see [Specification](#messages-from-outside) | Mappings 6, 7, 8, 12, 14, 16, 22 — answered |
| **E. Reading out** | **Decided (D-198)**; see [Specification](#reading-out) | — |
| **F. Limits of mechanism** | **Decided (D-199)**; see [Specification](#limits-of-mechanism) | — |
| **G. Agents** — *the graph's part D (D-91)* | **G1 decided (D-200)**; see [MCP tools](#mcp-tools). **G2 decided (D-201)**; see [agents at work](#agents-at-work). **G3: the form of the model and the test decided (D-202)**; see [the form of the model for agents](#the-form-of-the-model-for-agents). **The vocabulary of the meta view decided (D-203)**; see [C2 rules](c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints). **Building through the Studio decided (D-204)**; see [building through the Studio](#building-through-the-studio). **Part G decided**; the threshold of tools stays an assumption. *Order and test agreed by Fareza (2 Dec 2026):* **G1** — the MCP tools and how an agent's identity limits them (Q-13); **G2** — the agent workflow: its holes 1 – 21, how a woken agent receives a group, how an agent states uncertainty; **G3** — the form of the model for agents (Q-03) and **the test with language models**, the semantic layer included, last since it uses G1 and G2. **The test's budget:** three domains, about 30 questions of real users, one or two models. **Its method:** fresh subagents, not forks, working in a folder of their own outside `system-design` holding only the graph's views and the questions; the answers expected and the pass criteria written before and approved by Fareza, kept where the subagents do not read; every subagent lists the files it read, checked before its result is used. *Limits stated openly:* one family of models (Claude); formulas not run unless the standard's reference calculator can run them on sample data, checked in G3. **The form of the model given to agents, tested with language models (Q-03)** — its budget decided in this part; the MCP tools per workflow and how an agent's identity limits them (Q-13); building through closed steps and the Studio (D-66); how a woken agent receives a group; rejection records for finding patterns; how an agent states uncertainty; the list of firings on knowledge later corrected; the vocabulary of the meta view; an agent's action only on entities there for it. *From part B (D-195):* whether hints need a form of their own, by the tests with language models; MCP's revision of 28 Jul 2026 changed authorisation — identity's design, checked against that of 25 Nov 2025, checked here at its boundary. *From part E (D-198), raised by Fareza:* **is the graph already a semantic layer?** — proved, not assumed, by the tests with language models. Two questions kept apart: (1) **finding meaning in the model** — "turnover this month" → which property or rule — which the cards should serve with no vectors, if the map fits an agent's context; (2) **finding meaning inside free text** — notes, complaints — which the graph does not model: modelled as structured values, or search by meaning (vectors, not in v1). Material for the test, not decided: questions of real users in several domains, in their own words, mixed languages included; the agent given only the graph's views; measured — the right concept found, the right formula, "not in the model" said honestly, and how often a question needs free text; pass criteria set before the test. Also tested: **whether a card needs other names** beside its one label per language ("omzet", "penjualan", "revenue"); **whether a language model writes the formulas of free questions correctly** — if not, named readings weigh more. *From G1 (D-200):* **the threshold of tools above which the joint way is used** — 40 assumed. *From G2 (D-201):* the vocabulary of the meta view, and building through closed steps and the Studio, taken up in G3 | Agent workflow 1 – 21 — answered (D-201) |
| **Closing** | **The paper test of the whole learning loop of agents (Q-26)** — *traced, D-205*; see [the learning loop](#the-learning-loop); a blind paper test, a consistency check, and a comparison with this plan; the incoming mapping and the agent workflow brought into the specification — *entered, D-206*. **Closed (D-207)**; see [Closing](#closing) | — |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| v1 gives only an API and MCP generated from the graph; no end-user application or display — *changed by D-246:* v1 has its own shell, a client of these doors; the display is C13's and C14's (D-250) | [§1](../1-scope.md#in-scope) (D-07); [§1 The shell](../1-scope.md#the-shell) |
| One universal agent on an outside platform, as an MCP client; four roles around its action; one task and a one-time permission per wake-up, the call carrying no business data; approvals and freezing never through an agent's door | [§2 Agents](../2-architecture.md#agents) (D-08, D-26, D-110, D-165) |
| The one way in for every message from outside, answers to our own calls included; carries and changes shape; refuses only for a mechanism; a file uploaded before its action waits, not yet testimony | [§2 Main paths](../2-architecture.md#main-paths) (D-110) |
| The whole schema of the API and MCP per module set; which part each reader sees is the read gate's | [§2 Components](../2-architecture.md#components) (D-110); [C12](c12-read-gate.md) |
| The graph's doors for C6: the schema per concept; one tool and endpoint per kind of action and the tools of a workflow; points of entry and their mappings; hints of requirements from constraints; the settings and "change a setting"; web vocabulary through bridges; for agents, the map, a compact slice, cards, examples, a workflow's letter of assignment, questions about the model | [C2 doors](c2-model-store/03-doors.md#doors), doors 22 – 27, 45, 46 (D-65, D-90) |
| An agent acts only through kinds of action, one MCP tool per kind — *D-200:* under a threshold | [C2 kinds of action](c2-model-store/04-vocabulary.md#kinds-of-action) (D-71) |
| The form of an agent workflow: a fence and a brief, authority as the rights of the party represented ∩ the workflow, five fences, its list of MCP tools | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| Mappings: incoming — card, sender, match, one kind of action, fields to parts through fixed changes; the raw message attached as evidence | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| The write gate checks one action at a time; a request may carry several actions, the unit of all or nothing being the action; the rejection record, five answers to the writer, warnings | [C4](c4-write-gate.md#checking-one-action) (D-93, D-98) |
| The doors in never call the evaluator's answering doors; every reading goes through the read gate; only pinning kept values reaches the evaluator from the doors | [C3 doors](c3-evaluator.md#the-evaluators-doors) (D-107) |
| OAuth as MCP requires, v1 its own authorisation server per organisation; a person's own door and the confirmation page; a chat task as one allowing; one agent entity per client per organisation | [C7](c7-identity.md#who-comes) (D-173 – D-175) |
| A question ranges only over what is there for the asker, every answer stating its scope; an identifier that does not exist answered as an entity not there | [C12](c12-read-gate.md#what-is-released-and-how) (D-183, D-186) |
| The default time of a reading and the default valid time read from the kernel's clock, as the instant — *D-196:* the valid time given by the write gate | [C5](c5-reactions-and-clock.md#the-clock-and-now) (D-188) |
| Files: actions carry attachments, checked by the write gate; the archive takes the modules' structure of meaning | [C1](c1-kernel/01-concept.md#files) (D-34) |
| Reading needs: work lists, reading one's own writes, a search index over values marked searchable | [C1 open](c1-kernel/README.md#reading-needs-added-after-s2) (D-119, D-155) |

### From the architecture discussion

Moved from §2 when this file was created (1 Dec 2026).

- **From the closing of reactions and clock (D-193):** a group's members with `since`, `learned`, `late` for a woken agent's tools — *decided by D-201, through "my task"* ([C5](c5-reactions-and-clock.md#closing)). *The door that moves a scenario's clock: decided by D-196; the list of things to handle: by D-198.*
- **From the closing of the module lifecycle (D-169):** the MCP tools for the draft operations and for offers — *the draft operations decided by D-200: only where the workflow names them, freezing and installing never*; telling a person's own door from an agent's door — decided in [C7](c7-identity.md#a-persons-own-door) (D-173).

- **From the evaluator (D-108):** *the explanation in words decided by D-198; writing into a scenario kernel by D-196.*
- **From paper test B (F10):** agents need the rejection records through MCP, under the read gate, to find patterns — *the door "rejections" decided by D-201*; the learning loop itself at the closing (Q-26) — *traced by D-205*, with the doors "corrections" and "repeated questions".
- **From the crossings and triggers (D-110):** C6 is **the one way in for every message from outside**, answers to our own calls included; it carries and changes shape, and refuses only for a mechanism (no login, a rate limit, a size), never for meaning. A file uploaded before its action waits as in a waiting room, not yet testimony, with limits of size and rate at the door. *Decided by D-194, D-196, and D-199.*

- The graph is the system's logic, but packaged for what people need: **an API or MCP generated from the graph**. Users can build their own interfaces or connect outside systems. The same doors serve **data input, migration, and projection**.
- The standard does not govern display or how people interact (`00-principles.md` §2).
- **Migration fits the two times:** old data comes in with its original valid time; the recorded time is the moment of import; the action's source names the original system (FACT-19).
- The compiler and generator do not disappear; they move behind the doors. Something still has to run the rules.
- The agent is an MCP client (D-08); the read and write tools it uses are exposed here — *decided by D-200.*
- Writing through the API needs access rights (C7). Every write goes through the gate (C4).
- *(D-161)* **From [the paper test across the main paths](../../appendix/main-paths-paper-test.md)** — *all decided:* carrying a call, the identifiers of new entities, the default valid time, and the general door by D-196; hints by D-195; an answer recorded once, a bank's "paid", and an answer that is a failure by D-197.

### Agents (from the architecture discussion)

Moved from §2 when this file was created (1 Dec 2026).

The agent runs outside v1 (D-08); these notes inform the doors (C6) and identity and access (C7).

- **From the PoC:** a builder agent put together modules from business language; a separate accountant agent worked out the expected numbers without seeing the model; a person approved every step. Realistic sessions were more honest than scripted evals. Prototype 1 had an MCP connector with 11 tools for outside AI (tag `p1-final`), not carried over to P2.
- **To specify:** the read and write tools exposed through MCP — *decided by D-200*; how an agent states uncertainty, using results that are not computable with their reasons (CALC-28..30) — *decided by D-201*; mechanical checks that the tools and permissions are enforced (D-03) — *at the closing (D-207): the fences proved by examples of the kind `agent` ([the format](c2-model-store/12-module-text-format.md#the-example-of-a-workflow-agent), D-206); their running in v1 with §6.* *Who may see and do what, and the limits enforced by the system, were decided by read rules and agent workflows (D-82, D-83).*
- **What MCP allows** (checked on 26 Oct 2026 against the MCP specification, SEP-2260): a server cannot start an agent session on its own; requests from a server to a client (sampling, elicitation) may only be sent inside a request the client started. So v1 cannot wake an outside agent through MCP; it can only call out (for example to a webhook or a scheduled task of the agent platform), after which the agent connects to v1's MCP. Asking a person for input in the middle of a session (elicitation) is possible while the session runs; support in clients is uneven.
- **What a workflow module states** is decided in [C2](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83); the proposal first noted here (purpose, trigger, reading, writing, instructions, approvers, proposal or direct, limits) became that form.
- **Safeguard** (proposal): the independent check (the PoC's accountant) runs as a separate session with narrower read permissions — for example, it may not read the draft it checks. *At the closing (D-207): it can be written as an ordinary workflow with a narrower "may see" ([building through the Studio](#building-through-the-studio), point 1); nothing decided requires it.*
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
