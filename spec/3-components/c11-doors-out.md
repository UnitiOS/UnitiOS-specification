# C11 — Doors out

*In short:* the doors out make **every call the system makes to the outside** — the effects of decisions through outgoing mappings, waking agents, and the calls of the module lifecycle — and **only deliver** content released by the read gate, never judging meaning (D-110). Their work is read from the facts through the evaluator, so there is no queue of their own to lose; they deliver decisions outside **exactly once — never twice where the recipient cannot tell** — and what may or may not have arrived, and is not safe to send again, is recorded as **"outcome unknown"** (D-208). They hold the outgoing mapping, the closed lists of channels, of ways to prove who calls, and of destinations refused, the limits of volume with a ceiling per mapping per day, and what may leave a test kernel. Its place: [§2 Components](../2-architecture.md#components) (D-20); its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), path 6 (effect out), steps 2 – 4, and waking an agent (path 4).

## Specification

Duties of the doors out decided in other files: [§2 Outgoing effects](../2-architecture.md#outgoing-effects-and-outside-systems) (D-22, D-27), [§2 Main paths](../2-architecture.md#main-paths) (D-110), [the graph's mappings](c2-model-store/08-mappings.md#mappings) (D-81), [the read gate's messages out](c12-read-gate.md#messages-out-and-exports) (D-184), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere).

### Concept and boundaries

*(D-208)* Root question: **how does a decision of the system reach the outside world — once, and only what the read gate released?** Its role in one sentence (D-110): **the doors out deliver decisions outside** — they carry and change shape, and never judge meaning. The standard knows no outside systems (`00-principles.md` §2), so the choices here are the system's.

| The doors out do | They do not (whose it is) |
|---|---|
| Make every call the system makes to the outside | Receive a message from outside (C6) — *D-354:* they receive only the replies to their own calls; an answer to be recorded is carried to the doors in |
| Ask the read gate for the content and the recipient of a decision, and fill the fields of the mapping | Compute the content (C3), judge what may be released (C12) |
| Deliver, try again where it is safe, and hand the result to the write gate | Record facts (C4), decide what fires or when (C5) |
| Use a secret for one call, and hand a woken agent its token | Keep or check credentials (C7) |
| Refuse for a mechanism, from a closed list | Judge content; change the model (C10) |

**Touched only at its boundary:** connections by OAuth outward — with the showcase modules (D-177); encryption and security in general — [§4](../4-cross-cutting.md); the content of a message — the read gate and the evaluator; when something is sent — reactions and clock.

**Five points**

1. **The one edge outward.** **Every call the system makes to the outside goes through the doors out** — the effects of decisions (a mapping), waking an agent, and the calls of the module lifecycle: sending a package, a draft, or an offer to a home or to Community OS, and fetching versions that are missing (D-168, D-169). So the rules of destinations, the limits of volume, and the security of connections are kept in one place, as the doors in keep them for what comes in (D-194). *Not chosen:* only the effects of decisions — the calls of the module lifecycle would go out by a second way, with their own rules to keep. **Outside the principle, named openly:** a backup sent to object storage by an operator's procedure (D-153) is not a call of the system's and carries no released meaning.
2. **Their work is read from the facts, through the evaluator.** The doors out never touch the kernel (D-48). **What is still to deliver** is asked of the evaluator, as reactions and clock ask it for the changes of conditions (§2 main paths, rule 7): the decisions to send with no result, from the position the doors out have reached — **a door of the evaluator, for the doors out** ([C3](c3-evaluator.md#the-evaluators-doors), door 13; *D-354:* presentation reads its decisions to issue there too). *D-354:* **the same door also gives the releases and cancels of held messages recorded since, and whether the organisation's kernel is open for writing**; while it is closed, the doors out send nothing (D-240). **How far they have run moves only past decisions whose result is recorded**, as for reactions (D-187). So there is no queue of their own to lose: what waits is the decisions minus their results.
3. **"Once", stated honestly.** Over a network, a call that times out may or may not have arrived. After every attempt the doors out are in one of three states:

| State | For example | Sent again? |
|---|---|---|
| **Certainly not arrived** | The connection refused; the server down before it took the call | **Always** — it is safe |
| **Certainly arrived** | The recipient answered with success — HTTP 2xx, or the sending service accepted (D-211) | No |
| **Not known** | The time ran out after the message left | **Only if the mapping is marked "safe to send again"**; otherwise the result is recorded as **"outcome unknown"**, and the responsible person is told |

   **"Safe to send again"** means the recipient recognises the key of the sending — the identity of the decision fact (D-22), as Stripe does, and another Uniti (D-197, D-207) — **or** a message received twice does no harm, as a reminder. **The author of the module marks it; with no mark, a mapping is not safe** — a transfer instruction to a bank that knows no key must never go twice in silence. The mapping "e-mail a person" of the base modules (D-86) is marked safe. Where the mark is written: [the outgoing mapping](#the-outgoing-mapping-and-its-content); how often and how long the doors out try: [delivering once](#delivering-once). **"Outcome unknown" is a result of sending** — beside sent, failed, refused by the recipient (D-197), not sent, and closed (D-110, D-226) (D-22). So "never sends twice" ([§2 Components](../2-architecture.md#components)) means: **the same decision is never delivered twice where its recipient cannot tell.** *Not chosen:* with no mark, safe — a duplicate would pass unseen.
4. **No meaning kept.** The doors out keep only the state of a mechanism — how far they have run, and their attempts — never the content of a message or a personal value; a secret is used for one call and not kept (D-172). **Losing that state may turn an attempt into "outcome unknown", never into a second delivery of what is not safe to send again**; how it is kept: [delivering once](#delivering-once), point 6.
5. **A closed list of refusals for a mechanism:** an effect from a scenario kernel — the decision recorded, no result, no one told (D-57, D-193); nothing at all from an example kernel, whose examples run without sending (D-81); a secret not registered for the kernel's kind (D-57); a destination refused ([channels](#channels-and-the-shape-of-a-call), point 4) — its result **"failed"**, its reason "destination refused", never tried again (D-215). **Not a limit of volume:** over a limit a message waits, and over the ceiling it is held until an administrator releases or cancels it ([limits](#limits-and-kinds-of-kernel), D-213, D-346). **A message with a part closed to its recipient is not a refusal of the doors out**: it is the read gate's verdict, recorded as the result `closed` (D-110, D-184, D-226).

**Tested on seven cases:**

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

*(D-209)* Root question: **through which channels does a message leave, in what shape, how does the system prove who calls, and to which destinations may it never go?** **Kept:** channels are mechanism, HTTP and e-mail, the mapping content (D-27); a secret named, never held (D-81); the address of a message not judged as content (D-184); only secrets that are entered in v1, OAuth outward with the showcase modules (D-177). What the doors out need of a call is **written on the outgoing mapping**; the names of its parts: [the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping) (D-214).

1. **The shape of an HTTP call.**

| What | Rule |
|---|---|
| Method | `GET`, `POST`, `PUT`, `PATCH`, `DELETE`. With `GET` the fields become parameters of the address, and the answer is read by an incoming mapping as usual — a daily exchange rate becomes facts (D-197) |
| Body | **JSON**, the default, or **a web form** — Stripe takes a form |
| Writing values | Text in NFC, as on the way in (D-197); a number from its exact digits, never through a machine fraction; yes or no as `true` or `false`; **a date or an instant in one of the four formats of the way in** — `iso_date`, `iso_instant`, `unix_seconds`, `unix_milliseconds` ([the incoming mapping](c2-model-store/12-module-text-format.md#the-incoming-mapping)) — named per field |
| Headers | **Fixed headers** written on the mapping — a version of an API — never a secret. **The key of the sending travels in a header the mapping names**, such as `Idempotency-Key` for Stripe, where the recipient recognises one (D-208, point 3) |
| Address | A base address from a setting (D-81), with the path from the mapping or a property — a list of fixed texts and properties of the concept (D-216) |
| A redirect | **Not followed**: recorded as "refused by the recipient", with its code (D-197) |

   *(D-216)* **The path of a call from a property.** **`http.path` is a text, or a list of parts: fixed texts and properties of the concept**, each value put in as one segment — so a call naming an object of the outside, such as `/v1/invoices/in_1Q/finalize`, can be written. **A property in the path is content**, judged as a field (D-110) — the address itself still not judged (D-184); **empty, the call has no address**, and the message is not sent (D-210). Proved by a mapping and two examples in the Stripe sample, and by faults planted in the mappings and the read rules; all seven proofs pass. *Not chosen:* the path a fixed text in v1, stated as a limit — almost every outside system names its objects in the path.

2. **Proving who calls: a closed list of ways**, as mechanism — the mirror of the closed list of the way in ([C7](c7-identity.md#agents-and-outside-systems), D-175). The way a mapping uses is named on it; the secret comes from the vault per kind of kernel (D-57), used for one call and not kept (D-208, point 4).

| Way | For example |
|---|---|
| A key in a header — as a bearer or under a header named | Most APIs, Stripe among them |
| A name and a password | Older APIs |
| A signature over the body | Another Uniti, whose doors in check it (D-175); systems that receive webhooks. A new way of signing sent beside the old, the old kept at least 12 months (D-235, [§4](../4-cross-cutting.md#between-unitis)) |
| **The address itself is the secret** | Slack's incoming webhooks, whose address holds the token |
| A Google service account | Its key exchanged for a short-lived token, kept in memory only |

   OAuth on a person's behalf stays out of v1 (D-177).

3. The system's own e-mails — the operator's alarms, the e-mail when writing is closed — go through **the installation's sending service**, a setting of the operator; while an organisation's writing is closed its doors out stop, nothing sent whose result cannot be recorded (D-245, [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section)) — learned through the evaluator's door 13 (D-354). **E-mail through SMTP, to a sending service the organisation chooses** — its host and account a setting, its password a secret. A common standard: it runs in the cloud and on an organisation's own servers, and binds no one vendor (D-120). **v1 runs no mail server of its own**: the reputation of a sender cannot be built by it. *Not chosen:* e-mail only through a provider's API as an ordinary HTTP mapping — the base mapping "e-mail a person" (D-86) would then rest on one vendor; such a mapping stays possible for any module.

| What | Rule |
|---|---|
| Recipients | **One recipient per message**, since the recipient is the reader the read gate judges (D-184, D-186); a message to many is many decisions |
| Content | A subject and **plain text**; the sender's address from a setting |
| Message-ID | **Derived from the decision to send**, so that a recipient's mail system can recognise a message received twice (D-208, point 3) |
| "Sent" | The sending service accepted it. **An address refused by it at once** is "refused by the recipient" (D-197); a refusal that comes later reaches v1 only if the service sends it to an incoming mapping |

4. **Destinations refused, as a mechanism.**
   - **Only connections encrypted with a valid certificate.**
   - **An address inside the server's own network is refused** — the machine itself, private networks, and the address of a cloud's metadata, which could leak the server's keys — checked after the name is resolved, **at every connection**, so that a name cannot be pointed elsewhere between the check and the call.
   - **Only the operator of the installation may open such an address, one by one**, for an organisation's own systems on its own servers — an insurer's old claims system. *D-354:* by a command on the server, as "found an organisation" (D-345), kept in the installation's settings, not in a kernel — doors 10 and 11 of [its doors](#its-doors). *Not chosen:* a setting of the organisation — content is written by anyone who may draft, while the risk lies with the machine, and on shared infrastructure with the other organisations on it. In the same way, **the operator may add certificates of an internal authority**.
   - **A destination refused:** the result is **"failed"**, its reason **"destination refused"**, **never tried again** — the setting is wrong, not the network — and the responsible person is told. So "failed" names its reason: after giving up (D-211), a secret missing or wrong (D-57), or a destination refused (D-215). *Not chosen:* tried again until giving up after 24 hours.

5. **Limits stated openly** — not in v1, each able to be added later without changing what is decided here: e-mail in HTML; **a file sent with a message** — the PDF of an invoice; XML (as on the way in, D-197); copies of an e-mail to others; following a redirect.

**Tested on nine cases:**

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

### The outgoing mapping and its content

*(D-210)* Root question: **how is an outgoing mapping written so that the content is always computed by rules, judged field by field by the read gate, and nothing is lost in silence?** **Kept:** the form of [the draft](../../test/Q-15-module-format/format.md#the-outgoing-mapping) — card, the concept the message is about, channel, destination, fields, answer (D-81); the five fences (D-81); a reaction's mapping about the concept it watches (D-193). **The text of the form is in [the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping)** (D-214), proved as the incoming mapping is (D-206).

**The holes of the draft** ([holes of the mappings](../../test/Q-15-module-format/format.md#holes-of-the-mappings)):

| # | Hole | Decided |
|---|---|---|
| 1 | One rule that gives the content, with parts | **One property for each field**, recorded or computed, as in the draft: the content is still always computed by the module's rules, and the read gate judges each field as one value (D-186) |
| 2 | What a mapping is about, and who receives | As in the draft — `concept`; `recipient`, a property giving the entity who receives, or `system`, the setting naming an outside system — **the address is a property of the recipient's entity**, as the read gate decided (D-184), not of the concept the message is about; for a `system`, a base address from a setting with the path (D-209) |
| 3 | A list in an outgoing message | **A group that repeats**, `each`, as in the draft; a member closed to the recipient — the whole message is not sent (D-184) |
| 18 | A field empty, or not computable | **An empty field is left out** of the message. **A field not computable, or an address that is empty, means the message is not sent**: the result **"not sent"** names one of **four reasons** — a field not computable, no address, cancelled at the ceiling, and test kernel; a part closed to the recipient is the result `closed` (D-110, D-226) ([limits](#limits-and-kinds-of-kernel), D-213) — and the responsible person is told which field, never its value (D-184); where two hold, the first met in [the order of the checks](#the-outgoing-mapping-and-its-content) below (D-215) |
| 21 | A text has no order | **A limit stated openly:** a list in a message is ordered by a number or a time, or not at all |
| 23 | A pair of mappings between two Unitis | **Written once by the module's author, and proved by a pair example** — the message one side's example sends is the message the other side's example reads, as the draft already runs. **No generator**: it would be code writing meaning; the pair is written, not generated (D-81, [mappings](c2-model-store/08-mappings.md#mappings)). An agent may still propose the pairs of fields through the Studio, as an ordinary draft (D-72, D-204) |
| 26 | A property of another concept named as a field, read as empty and left out in silence | **Refused at freezing**: every field names a property of the mapping's concept, or, inside `each`, of the member's. A value from elsewhere — the account number of a policy's holder — is a computed property on the concept the message is about |
| 9 | Gathering for a mapping | Only a reaction that wakes a workflow gathers (D-191) |
| 24 | A message of a constraint that holds values | **Not of the outgoing mapping**: kept with the evaluator and the write gate, as their notes already state |
| 25 | `text` of an instant | Written in the organisation's time zone (D-160, [text](c2-model-store/12-module-text-format.md#the-extensions-of-the-rule-language)) |

**The order of the checks before a message leaves** (D-215). **The first reason met is the one recorded:**

| # | Check | Its result |
|---|---|---|
| 1 | The recipient and **the address** computed — the address not judged as content (D-184); the read gate's door 10 ([C12](c12-read-gate.md#its-doors)) | "Not sent": no address, or not computable |
| 2 | **A test kernel's list** (D-213) — *D-355:* the kernel's kind given by the evaluator's door 13 | "Not sent": test kernel |
| 3 | **The ceiling** (D-213) — *D-355:* the count of the mapping's decisions to send of the local day so far given by the evaluator's door 13 | Held; "not sent, cancelled at the ceiling" if cancelled |
| 4 | **The read gate releases the content** (D-184) — its door 11 ([C12](c12-read-gate.md#its-doors)) | `closed`: a part closed; or "not sent": a field not computable (D-226) |
| 5 | The call, through the destinations allowed (D-209) | "Failed", destination refused ([channels](#channels-and-the-shape-of-a-call), point 4); then as [delivering once](#delivering-once) |

So **nothing is released — and nothing enters the record of releases — for a message that will not leave** for a reason known before.

**A field computed from a closed value** (D-215). The read gate judges a field by its own property, stopping at a computed property of a module (D-107) — an e-mail's text is one value (the format's rule 5). So **the Studio warns** where a field of an outgoing mapping is computed from a property closed to some readers, while the field's own property is not closed as tightly — **a warning, not a refusal**, as the Studio's other warnings ([C10](c10-module-lifecycle.md#quality)). **Stated openly:** an empty field is left out in silence (D-210) — the recipient cannot tell "none" from a gap; a module that must show it writes a value for "none".

**The parts of the mapping from the sections above:** the mark **"safe to send again"** (D-208); the method, the body, fixed headers, **the header of the key**, the way of proving who calls and the name of its secret (D-209). **For e-mail**, the fields are fixed — `subject` and `text` — and the mapping names the sending service through a setting (D-209). Their names: [the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping) (D-214).

**Examples and the summary:**

| What | Decided |
|---|---|
| **`message_out`** | As in the draft: starting facts and a decision to send → the recipient, the address, and every field; **or "not sent" with its reason** and the fields it names |
| **`answer`** | As in the draft: a decision to send and the answer received → the call it becomes through the incoming mapping the outgoing one names |
| **The `summary` of a workflow** | An outgoing mapping about the task, to its responsible person (D-83, D-190). **A notice of the system's own mechanism: a field closed to that person is marked "closed to you", never stopping it** (D-186) |

**Tested on eight cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Billing | A reminder e-mail with the due date in its text | ✓ The recipient the customer's billing contact, the address from that entity; the date written by `text` (D-160) |
| 2 | Purchasing | A purchase order of five lines to a supplier, one price closed to it | ✓ The whole message not sent; the responsible person told which field |
| 3 | Payments | An invoice created in Stripe | ✓ A `system` destination; the amount computed in cents; the key in its header |
| 4 | Insurance | A premium notice needs the holder's account number | ✓ Refused at freezing; written as a computed property of the policy. ✗ Without it, the field left out in silence |
| 5 | Clinic | A lab result for the doctor on duty, who has no e-mail address | ✓ Not sent, "no address"; the responsible person told |
| 6 | Finance | No exchange rate yet, so a field is not computable | ✓ Not sent, "a field not computable" |
| 7 | Between organisations | Buyer and seller use the same purchasing module | ✓ The pair carried by the module, proved by a pair example |
| 8 | Agents | The purchasing agent's summary, one field closed to its responsible person | ✓ Sent, that field marked "closed to you" |

### Delivering once

*(D-211)* Root question: **once a decision to send is recorded, how is it delivered, tried again, and closed with one honest result — after a crash too?** **Kept:** the three states after an attempt and the mark "safe to send again" (D-208); the work read from the facts through the evaluator (D-208); retries are not facts, they stay in a technical log (D-22); an answer is only the reply on the same call, carried to the doors in (D-197).

1. **The key per channel.** For HTTP, **the identity of the decision fact**, in the header the mapping names (D-209); another Uniti reads it as the number of the message (D-197, D-207). For e-mail, **the Message-ID is derived from the same decision** (D-209). **The incoming mapping's `number` may name a header of the call**, `{"header": "Idempotency-Key"}`; an example of a message in states its headers ([the format](c2-model-store/12-module-text-format.md#the-incoming-mapping)) (D-197, D-206, D-215). Many senders put the number of a delivery in a header. *Not chosen:* the key also written in the body — it is the mechanism of delivery, not content, and outside senders do not do so.
2. **Reading what comes back:**

| What comes back | Means | Then |
|---|---|---|
| HTTP 2xx; SMTP accepted | Certainly arrived | Result: **sent** |
| HTTP 429 and 503; SMTP 4xx; a connection that failed before the message left — the connection or its encryption failed before the request was written (D-215) | **Certainly not processed** | Always tried again |
| Any other HTTP 4xx; a redirect (D-209); SMTP 5xx | Refused | Result: **refused by the recipient**, with its code and text (D-197) |
| HTTP 500, 502, 504; the time run out after the message left | **Not known** — the server may have acted | Tried again only if the mapping is marked "safe to send again"; otherwise result: **outcome unknown** (D-208) |

   **The waits between tries grow**, and a recipient's "try again after …" is respected. **The doors out give up after 24 hours** — result: **failed after giving up** — counted from the first attempt, for a held message from its release (D-215). *The number is an assumption*, measured and set in implementation, as the limits of the doors in are (D-199).
3. **The result is a fact a formula can read.** The decision to send and the result of sending are already kinds of action of the base module System (D-89); the result is recorded by the write gate with the system as actor (D-94) — *D-355:* **submitted by the doors out through the write gate's submit, with a request key derived from the decision's identity**, so that a resubmission after a crash records one result — and read under read rules as any fact — so "was the reminder of day 7 sent?" is an ordinary formula, as the learning loop needs (D-205). **The result carries:** its outcome, the code and text from outside where there is one, **the fingerprint of what was sent** (point 7), and, for a decision sent again, the decision it repeats (point 5). **An answer from outside is recorded apart**, through the doors in, the outside system its actor and its request key derived from the decision (D-197); if the write gate rejects it, "sent" stays, and the rejection goes to the responsible person's list, to be sent again from there (D-207).
4. **Order: per recipient and per entity the message is about.** A decision waits while an earlier one **to the same recipient about the same entity** has no result; the others go on. So "order cancelled" never overtakes "order created" for the same order and supplier, while one invoice stuck at Stripe holds back no other. *Not chosen:* in order per recipient — one message stuck would hold back every other for up to 24 hours; no order at all — the recipient would have to sort. **"Outcome unknown" is a result, so the wait ends there** (D-215) — **stated openly:** a later message to the same recipient about the same entity goes on, a cancellation after a booking whose outcome is unknown. The responsible person is already told; a recipient that does not know the first refuses the second, and that refusal is recorded (D-197). *Not chosen:* the later messages held until the person marks the first — a new action, and every message behind an unknown one would wait.
5. **Sending again is always a new decision to send**, recorded by the responsible person from their list (D-190) — after "failed after giving up", "outcome unknown", or "not sent" — **linked to the decision it repeats**, with the person as actor. **Its content is computed at its own position**, so a fix of the data — an address filled in — goes with it. For "outcome unknown", the person checks with the outside first. *Not chosen:* the old decision tried again with its key — its content would be computed at the old position, without the fix.
6. **Going on after a crash.** **Before each attempt of a mapping not safe to send again, the doors out write a small note "attempt started"**, kept through a crash, in the organisation's folder — **not the truth, not backed up, not copied to the standby**. After a restart, a decision with no result and with such a note is **outcome unknown**; with none, it was never tried, and is sent. **After a switch to the standby** (D-154), the notes are gone: the decisions not safe to send again that were waiting become **outcome unknown** — few, since the doors out are normally at most 5 seconds behind (D-115) — and those safe to send again are sent. *Not chosen:* the notes copied to the standby at once — every sending slower; "attempt started" as a fact — one more action per message on the path of writing. **What is not safe is never delivered twice** (D-208, point 4).
7. **The fingerprint of what was sent.** The result of a message sent carries **a fingerprint of the message as it left**, made with **a key of the kernel's own**, kept by identity — not a secret of an outside system (D-177). *D-354:* identity computes it, through its door 5; the key never leaves its vault ([C7](c7-identity.md#its-doors)). *D-355:* **it is over the canonical form of the released content** — the fields as the decision fixes them, the path and the method, or for e-mail the subject, text, and recipient — **without the token and the headers of transport**, so that a message produced again compares equal. So whether the content produced again (D-107) is exactly what was sent can be proved — and asked by an audit: "what exactly did we send?". **The content itself is still not stored** (D-22); with a key of its own, a fingerprint cannot be used to confirm a guess at a personal value. *Not chosen:* relying only on "meaning never changes silently" (D-64) — a fault of the compiler or the evaluator would pass unseen.

**Tested on eight cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Stripe answers 500 | ✓ The mapping is safe: tried again with the same key |
| 2 | Banking | A bank's API with no key answers 502 | ✓ Outcome unknown; the responsible person checks, then records a new decision if needed |
| 3 | E-mail | The sending service answers 4xx, busy, for 2 hours | ✓ Tried again, then sent; the tries are no facts |
| 4 | Between organisations | "Order created" fails for a while; "order cancelled" follows | ✓ The cancellation waits. ✗ Without point 4, the supplier receives a cancellation of an order it does not know |
| 5 | Clinic | The doctor's address is filled in after "not sent, no address" | ✓ Sent again as a new decision, with the new address |
| 6 | Reliability | The process dies in the middle of a call to the bank | ✓ The note "attempt started" is there: outcome unknown, never a double transfer |
| 7 | Audit | "What exactly did the e-mail to this customer on the 3rd say?" | ✓ Produced again, and checked against the fingerprint |
| 8 | Learning | An agent compares reminders on day 7 and day 14 | ✓ The results read as facts, through a free question |

### Waking agents

*(D-212)* Root question: **how does a reaction wake an agent on an outside platform, carrying only the task and its permission?** **Kept:** one task per wake-up, its token issued by identity, kept only as a fingerprint, ending with the task (D-175, D-178); the call carries no business data, and is not meaning the read gate judges (D-110, D-184); MCP cannot wake an agent, so v1 calls out (§2 Agents); an agent at its limit is not woken, and nothing is woken from a scenario (D-191, D-193).

**A short check of a real platform** (4 Dec 2026), from the official documentation of **Claude Managed Agents** (beta, as of November 2026) — *one family of platforms only; others are checked when they are chosen:*

| Found | For v1 |
|---|---|
| A session is started from outside **by one HTTP call** — the agent, its environment, its vaults, and a first message | **Waking is an ordinary outgoing mapping**, with no code for one provider |
| A credential for an MCP server is given **only through the platform's vault**, attached **when the session is created**, one per address of a server per vault | **A token per task cannot travel in one call**: a vault, its credential, and then the session — three calls |
| A credential in the vault **never enters the agent's workspace**: the platform's proxy adds it to the outgoing call | A prompt injection cannot read the token |

So **the assumption of D-26** — that a platform can carry a permission per task into the agent's session — **does not hold for this platform in one call**; the fallback it named, a wider permission per workflow, is needed: way b below.

1. **Waking is an outgoing mapping about the task** (the concept of tasks in System, D-85), to the agent platform's entity (D-178). **Its fields may hold only the identity of the task, its token, and fixed values or settings** — the agent, the environment. **A wake mapping naming any other property is refused at freezing**, so "no business data" is enforced by the compiler, not only meant. *D-355:* **the agent workflow names its wake mapping**, in its part `wake` ([the format](c2-model-store/12-module-text-format.md#the-agent-workflow)); the evaluator's door 13 hands that mapping over with a decision for a workflow.
2. **Two ways of carrying the permission**, named by the workflow — *D-355:* way a if its wake mapping has a field `task_token`, way b if not:

| Way | When | What |
|---|---|---|
| **a. A token per task in the call** | The platform places it as authentication within the one call | The narrowest: the token holds for that task and ends with it (D-175). *D-354:* issued by identity's door 4 when the doors out deliver the waking — a new token on each attempt, each ending with the task ([C7](c7-identity.md#its-doors)) |
| **b. A key per workflow** | The platform cannot — Claude Managed Agents among them | **Issued by an administrator from a person's own door, for one workflow**, as a key for an outside system is (D-175, point 4b); a person enters it in the platform's vault; **kept only as a fingerprint, revocable**. **It holds only for the open tasks of that workflow**: every action names its task (D-95), checked open and of that workflow, the task's fences and limits as usual. The call carries only the identity of the task. **Every call under the key names its open task, reads too** (D-215) |

   **Under a key per workflow** (D-215), a read is judged with the agent of the task it names as reader, and a task that has ended reads nothing (D-178). **An action naming a task that has ended is rejected by the write gate at stage 3** (D-95), **its rejection record kept**, so the responsible person sees it — a useful signal. *Not chosen:* refused at the door — nothing would be recorded.

   **A risk of way b, stated openly:** an agent holding the key may act under **another open task of the same workflow** — within that task's fences and limits. It still never opens a task (D-95), so connecting again never resets a limit (D-175). *Not chosen:* code adapting each provider — against "no code for one provider" (D-175); a mapping chaining several calls — a mapping calls nothing itself (D-81); way a only — a woken agent on Claude Managed Agents would not be possible in v1.
3. **A platform that cannot be reached** is handled as any delivery (D-211), **giving up when the task ends** — its permission is useless after — or after 24 hours, whichever comes first (D-215); the result "failed after giving up", the responsible person told.
4. **A fixed list in a field.** The platform asks for lists, such as its vaults and the first message inside a list; **a field may be written as a list of fields of fixed length** (D-210); its name: [the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping) (D-214).

**Tested on seven cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Inventory | The low-stock reaction wakes the purchasing agent on Claude Managed Agents | ✓ One call; the workflow's key in the platform's vault; the first message names the task. ✗ Without way b, not possible |
| 2 | Inventory | The same, on a platform that takes the token in the call | ✓ A token per task |
| 3 | Reliability | The platform is down for 2 hours; another time, past the task's life | ✓ Tried again, woken late; then given up, "failed", the responsible person told |
| 4 | Security | A wake mapping names a customer's phone number | ✓ Refused at freezing |
| 5 | Security | A workflow's key leaks | ✓ An administrator revokes it from their own door; facts recorded before keep the agent as actor |
| 6 | Purchasing | Two tasks open; the agent woken for A acts under B | ⚠ Accepted within B's fences and limits — the risk stated openly |
| 7 | Training | A reaction in a scenario kernel | ✓ No agent woken (D-193) |

### Limits, and kinds of kernel

*(D-213)* Root question: **how much may leave, and from which kernel, without harming the shared machine, the outside, or real people?** **Kept:** nothing leaves a scenario or an example kernel, and the examples of a mapping run without sending (D-40, D-57, D-193); secrets per kind of kernel (D-57); every call of an outgoing mapping proves who calls with a secret, from a closed list (D-209); the system's own fetches — the list of releases, packages, missing versions — carry none, what they bring checked by its signature (D-218, D-307, D-328); the outside's "too many requests" tried again, giving up after 24 hours (D-211); the target of at most 5 seconds behind (D-115).

1. **Three limits, for three harms:**

| Limit | Protects | Rule | Starting number *(assumption)* |
|---|---|---|---|
| **Per organisation** | The shared machine | One organisation does not take the others' share (D-114) | At most 50 calls in flight |
| **Per destination** | The outside | Calls to one address limited; **an answer "too many requests" with "try again after *N* seconds" pauses the whole destination** for *N* seconds, not only that message; giving up after 24 hours still holds (D-211) | At most 10 calls in flight to one destination |
| **Per mapping per day** | Real people | The ceiling of point 2 | — |

   Over the first two, **a message waits; it is never refused**, since its decision is already recorded. **The operator may change both per organisation**, as at the doors in ([C6](c6-doors-in.md#limits-of-mechanism)). **Each destination has its own queue**, so a slow one never holds the others; order per recipient and entity is kept (D-211).
2. **A ceiling per mapping per day — the brake against a reaction gone wrong.** **"A day" is a day of the calendar in the organisation's time zone**, as the periods of reactions (D-189); it counts **the decisions to send** of that day, and a message released later counts toward the day of its decision (D-215). *D-355:* **the evaluator's door 13 answers, for each mapping with a ceiling, the count of its decisions to send of the local day so far**, and states the kernel's kind — main, test, scenario, or example. The ceiling is **a setting of the mapping** (D-79), so an organisation raises it for a large sending that is meant. *D-354:* **the doors out read their settings** — the ceiling, a test kernel's list of addresses, the sending service, the time zone, the responsible person, paused — **through the evaluator's door 4**, at the position they act at, since settings are facts (D-79). **Messages over it are held**; the responsible person is told (D-190); **an administrator releases them or cancels them**, each an action recorded through the write gate — *D-355:* naming a mapping and a day, since the ceiling holds per mapping per day. A cancelled message's result is **"not sent", its reason "cancelled at the ceiling"** — *D-354:* recorded by the doors out as its result, once they read the cancel through the evaluator's door 13. Held messages do not count toward giving up after 24 hours. **Waking an agent is not under the ceiling** — an agent has its own limit (D-95, D-191). Starting ceiling: 1,000 a day *(assumption)*. So the ceiling brings a pair of actions, release and cancel, and a reason of "not sent" (D-210). **Stated openly:** the messages under the ceiling are already gone — the brake bounds the harm, it does not prevent it. *Not chosen:* no brake — the limits of point 1 only slow a wrong sending, never stop it.
3. **What may leave a test kernel.**
   - **HTTP is safe by structure:** every call needs a secret, and a test kernel holds only the secrets of its kind — Stripe's test key reaches only Stripe's test mode. **Stated openly:** a real key entered as the test key lets a real call out — a deliberate act, beyond what structure can stop.
   - **E-mail:** the test account of a sending service may be a real one, so a real customer's address typed into test data would receive. So **a test kernel has a list of the addresses that may receive from it** — domains or addresses, **empty by default**, a setting of the test kernel kept by its administrator. **An e-mail to any other address is "not sent", its reason "test kernel"** — a fourth reason. *Not chosen:* relying on a sending service that catches every message — nothing makes a test kernel use one. So **a real sending account entered in a test kernel** still reaches only the addresses on its list (D-215).
4. **The load map** — stage 1 of measuring ([§6](../6-implementation.md#testing), D-49):

| Work | How often | Expensive? |
|---|---|---|
| Reading the work, door 13 of the evaluator | Following the stream of changes | No |
| **Computing the content** at the position of the decision — C12 releasing, the evaluator computing | One per message, a medium read | **Watched:** a burst of 100,000 messages is 100,000 medium reads, in the evaluator's units of work |
| The call outside | One per attempt | Not for the machine; its time is the outside's |
| **The note "attempt started"** | Before every attempt not safe to send again (D-211) | **Watched:** written together for calls started at once |
| The result as a fact, through the write gate | One per message | As any action |

5. **What "at most 5 seconds behind" means for the doors out** *(the insurer's monthly bills are about 100,000 e-mails at once; a sending service taking 100 a second needs about **17 minutes**, past "caught up within 10 minutes")*: **the target is measured on our side only** — from the decision to the call being ready when its destination allows it. **A wait the outside imposes, our own limits, or the ceiling is counted apart**, and stated openly. Waking an agent has the same target (D-243, [§6](../6-implementation.md#targets-and-failure-criteria)).

**Tested on nine cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Many organisations | One organisation sends 50,000 messages at once | ✓ The others' messages stay within the target (point 1) |
| 2 | Payments | Stripe answers "too many requests, try again in 30 seconds" | ✓ Stripe paused 30 seconds; other destinations go on; order kept |
| 3 | Billing | A wrong reaction e-mails 20,000 customers | ✓ 1,000 sent, the rest held; Sari told, cancels; 19,000 "not sent, cancelled at the ceiling" — the 1,000 stated openly |
| 4 | Insurance | 100,000 monthly bills, the ceiling raised by the organisation | ✓ Not held; about 17 minutes at the outside's pace, stated openly (point 5) |
| 5 | Testing | A real customer's address typed into a test kernel | ✓ "Not sent, test kernel" |
| 6 | Testing | Stripe with the test key | ✓ A call to Stripe's test mode |
| 7 | Testing | The real key entered as the test key | ⚠ The call leaves — beyond structure, stated openly |
| 8 | Scenarios and examples | A reaction runs | ✓ Nothing leaves, as before |
| 9 | Agents | 300 agents' tasks in a day | ✓ Not under the ceiling; the agents' limits hold |

### Closing

*(D-215)* Closed by a blind paper test of nine cases, their expected results written before the test and hidden, traced by a fresh session from a copy of the specification and the standard's normative text alone ([appendix](../../appendix/doors-out-blind-test.md)) — a courier's 502 on a mapping not safe to send again (logistics); a payslip with the bonus closed to the employee (HR); a supplier's address resolving inside the server's network (retail); a report card with an empty grade (school); Stripe, the connection broken before the message left (payments); a woken agent whose platform is down past the end of its task (agents); two e-mails from a test kernel (clinic); 3,000 instructions over the ceiling, the bank answering "after 2 hours" (banking); a purchase order between two Unitis timing out (between organisations) — **all nine held as expected**. Its notes, sorted: [the appendix](../../appendix/doors-out-blind-test.md#the-notes-sorted). With it, the outgoing mapping entered [the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping) (D-214), and its proofs pass. The gaps it found are decided in the sections above, marked D-215.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | Twelve numbered doors — to the module lifecycle, to the installation, and to the operator; delivering and waking an agent are read from the facts, not called: [its doors](#its-doors) |
| **Doors it uses** | **The evaluator (C3)**, door 13: the decisions to send recorded since its position, and those before with no result; *D-354:* the releases and cancels of held messages, and whether the kernel is open for writing; *D-355:* answered per kernel, its kind stated, with the count of the local day so far for each mapping with a ceiling, and a workflow's wake mapping; door 4, its settings, at the position it acts at (D-354) ([C3](c3-evaluator.md#the-evaluators-doors)). **The graph (C2)**, door 31: the whole outgoing mapping — every part, `http`, `safe_to_send_again`, `ceiling`, `answer`, and `proof` included (D-355); *D-355:* door 1, the module set at the decision's position ([C2 doors](c2-model-store/03-doors.md#doors), D-81, D-110). **The clock (C5)**, door 1, the instant ([C5](c5-reactions-and-clock.md#its-doors); D-188, every "now" in a kernel read from its one clock) — for giving up after 24 hours and the waits between tries ([delivering once](#delivering-once), point 2). **The read gate (C12)**, doors 10 and 11: the recipient and address, then the content of a decision, released at the position of the decision (D-110, D-184; [C12](c12-read-gate.md#its-doors)); door 10 also for the recipients of door 6 (D-354) — *D-355:* the administrators of an organisation and their addresses. **Identity (C7)**, doors 3 – 5: a secret of the vault for one call; the token of a woken agent's task; the fingerprint of what was sent, computed by identity (D-354) ([C7](c7-identity.md#its-doors)). **The write gate (C4):** submit — the result of sending, the system as actor (D-94), its request key derived from the decision's identity (D-355). **The doors in (C6):** an answer on the same call, recorded apart (D-197). **Outside:** HTTP; SMTP to the organisation's sending service; the installation's sending service for the system's own e-mails (D-245). Never the kernel (D-48) |
| **What it keeps** | Only the state of a mechanism: how far it has run; its attempts, in a technical log (D-22); the notes "attempt started", in the organisation's folder, not backed up, not copied to the standby (D-211); a queue per destination (D-213). **Never** the content of a message, a personal value, or a secret (D-208, point 4). The operator's opened addresses, certificates, and limits are kept in the installation's settings, not in a kernel (D-354) |
| **Forms and actions it owns** | **The outgoing mapping**, with its examples `message_out` and `answer`, and the `summary` of a workflow ([the format](c2-model-store/12-module-text-format.md#the-outgoing-mapping), D-214). **Actions:** releasing or cancelling messages held at the ceiling (D-213); sending again as a new decision to send, linked to the one it repeats (D-211). The decision to send and the result of sending are kinds of action of the base module System (D-89). **Settings:** the ceiling per mapping; a test kernel's list of addresses; the sending service's host and account |
| **Codes of refusal** | `not_computable` (with C3), `gave_up`, `secret_missing` (with C7), `destination_refused`, `refused_by_recipient`, `outcome_unknown`, `no_address`, `ceiling_reached`, `test_kernel_address`; the results of sending keep their names — `sent`, `failed`, `refused_by_recipient`, `outcome_unknown`, `not_sent`, `closed` ([§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes)). A wake mapping naming a business property, or a field naming another concept's property: refused at freezing, by C10 |
| **Stages** ([§6](../6-implementation.md#stages)) | **4** — the doors out, HTTP and e-mail, delivering once; gathering and waking agents, with C5; the operator's commands, doors 10 – 12 (D-354). **5** — the calls of the module lifecycle, doors 1 – 4. **8** — the doors of the installation's operations, doors 5 – 9 (D-354) |
| **Tests** | The cases of every section above, and the nine cases of the [closing](#closing); the proofs of the format's outgoing mapping; the load map measured from stage 1 ([§6](../6-implementation.md#testing)); the target of at most 5 seconds behind, on our side only ([§6](../6-implementation.md#targets-and-failure-criteria), D-115, D-213, D-243) |

#### Its doors

*(D-352)* Each door with its callers, what is given and what is answered, and the stage that first builds it ([§6, component manifests](../6-implementation.md#component-manifests)). **Delivering a decision to send, and waking an agent, are not doors:** no component calls them; the doors out read their work from the facts, through the evaluator's door 13 ([concept](#concept-and-boundaries), point 2).

| # | Door | Callers | Given → answered | First built in stage | From |
|---|---|---|---|---|---|
| | ***To the module lifecycle (C10)*** — every call outward ([concept](#concept-and-boundaries), point 1) | | | | |
| 1 | **Send a package** | C10: publishing to Community OS, decided by a person with "may publish" from their own door | The package — frozen versions, each the module document and its freeze record, with its home's signature; never facts → the outcome: not stated | 5 | D-167, D-168, D-208, D-218; [C10](c10-module-lifecycle.md#modules-in-and-out), point 3 |
| 2 | **Send a draft or an offer to its home** | C10, when connected | The draft, naming its base and its authors; the home — for an organisation's module, Community OS, where offers wait → the outcome: not stated | 5 | D-164, D-168, D-169, D-208 |
| 3 | **Fetch a package** | C10: "bring in a package" from an address; versions missing, fetched when connected | An address, or the versions missing; no secret carried, so only what a home serves to anyone — a package not open to all is brought in from a file (D-354) → the package, which C10 judges by its three checks and the home's signature (D-62, D-218) | 5 | D-168, D-169, D-208, D-213, D-354 |
| 4 | **Fetch what waits in Community OS** | C10, when the organisation connects | Not stated → the offers waiting for the organisation's modules, and the reasons for declining its own offers | 5 | D-169, D-208 |
| | ***To the installation*** — *D-354:* called by **the installation's operations**, one per installation | | | | |
| 5 | **Fetch the signed list of releases** | The installation's operations, once a day, unless the operator turns it off (D-354) | Nothing — a fetch only, sending no data, no secret → the signed list of releases, checked by its signature; a security release that applies is an alarm | **8** (D-354) | D-213, D-328, D-354; [§6 operations](../6-implementation.md#operations) |
| 6 | **Send the system's own e-mail** | The installation's operations (D-354): the operator's alarms; the e-mail to an organisation's administrators when its writing is closed | The address, a subject and plain text → handed by SMTP to **the installation's sending service**, a setting of the operator: accepted, or refused ([channels](#channels-and-the-shape-of-a-call), point 3). *D-354:* the administrators are read as recipients through the read gate's door 10 ([C12](c12-read-gate.md#its-doors)) — *D-355:* which answers the administrators of an organisation and their addresses; the outcome goes to the technical log | 8 — observability | D-238, D-240, D-245, D-354, D-355 |
| 7 | **Call the operator's webhook** | The installation's operations (D-354): the operator's alarms, as a second way | An alarm → a call to the webhook the operator sets; its shape decided at implementation ([§6, the list](../6-implementation.md#notes), D-354) | 8 — observability | D-238, point 2; D-331; D-354 |
| 8 | **Watch another installation's health** | The installation's operations (D-354) | The address of health of another installation, a setting of the operator → answered, or silent; silent is an alarm. How often: decided at implementation ([§6, the list](../6-implementation.md#notes), D-354) | **8** (D-354) | D-208, point 1; D-331; D-354 |
| 9 | **The age of the oldest message waiting** | The installation's operations (D-354): its status page or command, its endpoint of metrics, its alarm over 1 hour | — → the age, **per organisation and for the installation** (D-354) | 8 — observability | D-238, D-354; [§4](../4-cross-cutting.md#what-the-operator-sees) |
| | ***To the operator*** — *D-354:* **commands on the server run by the operator**, as "found an organisation" (D-345), since operators have no login (D-176); what they set is kept in **the installation's settings**, not in a kernel | | | | |
| 10 | **Open an address inside the network** | The operator, one by one | One address, for an organisation's own systems → no longer refused as a destination; **for the installation** (D-354) | **4** (D-354) | D-209, D-354; [channels](#channels-and-the-shape-of-a-call), point 4 |
| 11 | **Add a certificate of an internal authority** | The operator | The certificate → accepted for encrypted connections; **for the installation** (D-354) | **4** (D-354) | D-209, D-354; channels, point 4 |
| 12 | **Change the limits** | The operator | An organisation, and its limit in flight per organisation and per destination — starting at 50 and 10, assumptions → in force, **per organisation** (D-354) | **4** (D-354) | D-213, D-354; [limits](#limits-and-kinds-of-kernel), point 1 |

**Not doors either:**

- **Releasing and cancelling messages held at the ceiling** are the kinds of action "release held messages" and "cancel held messages" of System, each naming a mapping and a day (D-355), recorded through the write gate by an administrator (D-213); they reach the doors out as facts. *D-354:* read through the evaluator's door 13, widened to them; the doors out then record "not sent, cancelled at the ceiling" as the result of a cancelled message.
- **Stopping while an organisation's writing is closed** (D-245): *D-354:* the evaluator's door 13 also answers whether the organisation's kernel is open for writing; while it is closed, the doors out send nothing (D-240).

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of the doors out were decided outside this file. Not new decisions.

| Duty | Where decided |
|---|---|
| Delivers only what the read gate releases; never calls the evaluator for content — only door 13, for the decisions to send (D-208), and door 4, for its settings (D-354) — and reads no read rule; fills the fields of the mapping; retries; never sends twice — never twice where its recipient cannot tell (D-208); refuses every effect from a scenario; uses only secrets registered for its kernel's kind | [§2 Components](../2-architecture.md#components), [main path 6](../2-architecture.md#main-paths) (D-20, D-57, D-110) |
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
| A woken agent's token for its one task, issued by identity, delivered by the doors out with the task through a declared door between components, kept only as a fingerprint — or, where a platform cannot carry it in one call, a key per workflow ([waking agents](#waking-agents), D-212) | [C7](c7-identity.md#agents-and-outside-systems) (D-175, D-178) |
| An answer is only the reply on the same call, carried to the doors in, its request key derived from the decision to send; **a refusal by the recipient is not mapped** — recorded as the result of sending, "refused by the recipient", with its code and text, the responsible person told; a passing fault tried again by the doors out, where it is safe (D-211) | [C6 messages from outside](c6-doors-in.md#messages-from-outside) (D-197) |
| The doors out at most 5 seconds behind in normal work, at most 1 minute during a batch; caught up within 10 minutes after a burst | [§6 targets](../6-implementation.md#targets-and-failure-criteria) (D-115) |
| The mapping "e-mail a person", a base module of the capability layer, with the reaction sending summaries | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-86, D-89) |
| The summary of a workflow: an outgoing mapping about the task, computed from the actions really recorded | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83); [the format](c2-model-store/12-module-text-format.md#the-agent-workflow) (D-206) |
| A reaction's consequence `{"mapping": …}`; a mapping so named is about the concept the reaction watches | [The format, the reaction](c2-model-store/12-module-text-format.md#the-reaction) (D-193) |
