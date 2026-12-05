# Blind paper test of the cross-cutting section

*Run 5 Dec 2026, at the closing of §4. Cited by [§4, closing](../spec/4-cross-cutting.md#closing-of-the-cross-cutting-section) (D-245).*

## Method

- **Nine cases**, one or two per part A – F of §4, each crossing components, their expected results written before the run and approved by Fareza.
- **A fresh session**: `claude -p --restricted --strict-mcp-config --tools "Read,Glob,Grep" --model opus`, started in a folder outside this repository holding only a copy of `spec/` and the standard's normative text (`00-principles.md`, `01-glossary.md`, `rules.md`, `form/`, `content/`, `appendix/A-notation.md`). No log, no tests, no conversation. The expected results were kept outside that folder.
- It ran 22 turns.

## The expected results

| # | Part | Expected | Traced |
|---|---|---|---|
| 1 | Security | Refused at admission; one security summary recorded; the administrators told by e-mail and on "my list"; nothing switched off | ✓ *Found:* no threshold for packages — gap 7 |
| 2 | Security | Slowed, never locked; at most one summary an hour, without the address of origin; the address in the technical log 30 days, for the operator only | ✓ |
| 3 | Refusals | Marks per action: 1 `after_change`; 2 `person_needed`, "closed" not told; 3 recorded | ✓ |
| 4 | Personal data | The phone redacted everywhere, rejection records too; the address refused `held_by_law` with its date; the record of releases kept; backups 30 days, stated openly | ✓ "Redacted" also at the earlier *R* |
| 5 | Versions | Refused `form_version_unknown`, naming release 1.4; nothing guessed | ✓ *Found:* 1.2 cannot know 1.4 — gap 4 |
| 6 | Observability | A's writing refused `writing_closed`, `person_needed`, reading marked; the administrators e-mailed by the system; the operator's alarm naming only A's number; B runs on; reopened after the switch, the chain passing | ✓ |
| 7 | Observability | Recorded as a fact in each organisation, told by the default reaction; in C only on the door of the state; the operator sees no addresses | ✓ |
| 8 | Performance, versions | The report ≤ 1 hour in the preparation, the cut ≤ 1 second; the proposal named "would be rejected now", on the approver's "my list" | ✓ |
| 9 | Personal data, performance | A reaction proposes, a person confirms in groups; one pass within the time of rebuilding; held values kept | ✓ *Found:* one proposal per person against one approval — gap 6 |

## The sorting of the holes

The trace's list of holes at its end, by number:

| Hole | Sorted | Where |
|---|---|---|
| 1 — the layers | **Gap 1** | [§4 closing](../spec/4-cross-cutting.md#closing-of-the-cross-cutting-section) |
| 2 — no threshold for packages | **Gap 7** | The same |
| 3 — who is told of a refused package | As designed: the answer to the caller and the summary to the administrators are two things | — |
| 4 — the key of an organisation-home | As designed: registered in Community OS, replacing and revoking announced by it (D-218, point 2) | — |
| 5 — passkey numbers; the owner slowed; "per hour" | As designed: numbers left to the load test; "per hour" made precise | D-220 |
| 6 — stage 3's reasons; MCP marking | As designed: every reason gathered (C4, stage 7); MCP made precise | C6 |
| 7 — an agent's rejections | As designed: the workflow's summary and the door "rejections" (D-201) | — |
| 8 — all or nothing | Text made precise | D-228 |
| 9 — rejection records at erasure | **Gap 5** | C4, C1 |
| 10 — the earlier *R* | As designed, stated openly (CF-53) | — |
| 11 — 1.2 and 1.4 | **Gap 4** | The format, C10 |
| 12 — asking the operator; a package of several versions | Outside the system; **gap 9** | — |
| 13 — the switch and B | Text made precise | C1 physical form |
| 14 — while writing is closed | **Gap 3** | C5, C6, C11 |
| 15 — the operator's notice | **Gap 8** | — |
| 16 — the sending service | **Gap 2** | C11 |
| 17 — the insurer's case | The case written on a shared installation by mistake; the risk known (D-242); expiry stated (D-94); "told" for an agent made precise; **gap 10** | §6, C4 |
| 18 — 10,000 proposals | **Gap 6** | D-229, C7 |

## The cases, as given

This folder holds two things:

- `system/spec/` — the specification of a system (start at `system/spec/1-scope.md` and `system/spec/2-architecture.md`; the components are in `system/spec/3-components/`; the cross-cutting rules in `system/spec/4-cross-cutting.md`; implementation and targets in `system/spec/6-implementation.md`);
- `standard/` — the normative text of the standard the system builds on (`rules.md` lists every rule by ID).

Links that point outside this folder are not available; work only from what is here.

#### Your task

Trace each case below **only by what the specification and the standard say**. For each case give:

1. **The result**: what happens, step by step — which component does what, what is recorded, what the caller or the person is told, what the operator sees.
2. **Where it rests**: the file and section (and decision ID or rule ID where the text gives one) for every step.
3. **Holes**: where the text is silent, unclear, or contradicts itself, say so plainly, and say what you assumed. Do not fill a gap silently.

Do not guess what the authors meant beyond the text. A short, exact answer is better than a long one.

#### The cases

All cases happen in an organisation's main kernel, on an installation serving many organisations, unless a case says otherwise.

1. **Security.** An administrator brings in a module package from a home outside the installation. The package's signature does not match its home's key.
2. **Security.** Over one hour, someone tries 50 passkeys against an administrator's login, from many network addresses.
3. **Refusals.** An agent, under a task of its workflow, submits three actions in one request, choosing "continue". Action 1 breaks a constraint of the module. Action 2 is over the workflow's limit of value per action and touches an entity outside the subject of the task. Action 3 is valid. What does the agent receive, and what is recorded?
4. **Personal data.** A customer asks for their personal data to be erased. Their address appears on invoices under a hold for a tax duty of 10 years, still in force. Their phone number appears in three rejection records. Later, someone reads the customer as known at a position before the erasure.
5. **Versions.** An installation on release 1.2 of the system receives a module package whose reaction uses version 2 of the form `reaction`, first read by release 1.4.
6. **Observability.** The checking of the journal's chain finds organisation A's chain broken, on a Tuesday afternoon while the machine has been running for weeks. Organisation B is on the same installation. Afterwards the operator switches to the standby machine, whose chain passes.
7. **Observability.** The operator announces a planned upgrade of the system to every organisation. At that moment organisation C's writing is closed. Who learns of it, how, and what does the operator see of the recipients?
8. **Performance and versions.** A large insurer (3 million policies) installs a new version of its pricing module. A purchase proposal of an agent, which the new version would reject, is waiting for a manager's approval. What happens before, at, and after the cut, and how long may each part take?
9. **Personal data and performance.** In a retailer, the retention period of 10,000 former customers ends on the same day.

Write your answer as one Markdown document, a section per case, and end with a short list of every hole you found.


## The trace, as returned

### Tracing the nine cases through the specification and the standard

Abbreviations: **§2** = `system/spec/2-architecture.md`, **§4** = `system/spec/4-cross-cutting.md`, **§6** = `system/spec/6-implementation.md`, **C*n*** = the files in `system/spec/3-components/`, **fmt** = `c2-model-store/12-module-text-format.md`, **base** = `c2-model-store/11-base-modules.md`. Unless stated, every case is in an organisation's main kernel on a shared installation.

---

#### 1. A package whose signature does not match its home's key

**Result**
1. An administrator holding "who may install" uses the door "bring in a package" (C10 §Modules in and out, D-168/D-169).
2. C10 runs the four checks: fingerprint, freeze record, modules used, and the home's signature (C10 §Concept, D-163; §4 §Authenticity, D-218 pt 3). The home's key is known and the signature is wrong, so the package is **always refused, with no way round it** (D-218 pt 3). This is not the "cannot be checked yet" path, which needs an explicit, recorded decision by a person.
3. The administrator gets `package_refused` with the mark `after_change`, naming the signature check (§4 catalogue, family 8; D-224).
4. **What is kept:** a line in the technical log and the draft's findings. No fact is recorded for the refusal itself (§4 D-223, family 8).
5. **Who is told:** the administrators, because "a module package with a wrong signature" is on the D-220 list (§4 §Watching attacks, pt 1). When a threshold is reached, the system records one fact of the kind "security summary" naming the package as target, at most one per kind, per target, per hour, with no address of origin (D-220 pt 3). A default reaction in System e-mails the administrators through "e-mail a person" (D-220 pt 4, base row D-220), and the summary goes on their "my list" (D-239).
6. **The operator** sees only the technical-log line: organisation number, code, request number. No meaning (D-238 pt 4).
7. Nothing is switched off automatically (D-220 pt 2). The package never enters the local store, so there is nothing to install.

**Holes**
- **The threshold for packages is not stated.** Thresholds are "assumptions" (D-220 pt 3). If the threshold is above one, a single forged package records no summary and the administrators are not told. I assumed one refusal is enough.
- **Family 8 and D-220 disagree about who is told.** Family 8 says "the author or the installer"; D-220 says the administrators. Here the installer is an administrator, so they agree in effect.
- **How the installation gets the key of an organisation-home.** The key is registered in Community OS (D-218 pt 2), but how and when it reaches this installation is not said.
- **Possible contradiction of layers (base pt 7):** "A configuration module never uses a capability module." Yet the default reaction in System (configuration layer) uses "e-mail a person" (capability layer, base §content pt 1). This affects cases 1, 2 and 7.

---

#### 2. Fifty passkeys in one hour against an administrator, from many addresses

**Result**
1. Each try is a request at the login page through C6, checked by C7 (C6 §Limits of mechanism, D-199; C7 D-174).
2. Each failed passkey is **slowed, never locked**. The wait grows **per login and per address of origin** (C6 D-199 pt 5). The caller gets `slowed` with the mark `after_wait` (§4 catalogue, family 1).
3. **Nothing is recorded per try.** A refusal at the door is not testimony (D-194). Every failure goes to the technical log (D-199). The address goes into its own part of the log, read by the operator only and removed after 30 days (D-230).
4. Spread over many addresses, the per-address counts stay low. A flood or a per-address limit reached would tell **the operator** (D-220 pt 1). The rest of this trace assumes no such limit is reached.
5. "A login's passkey failing again and again" tells **the administrators** (D-220 pt 1). Over the threshold, the system records one security summary naming the login, the count and the span, without the address. At most one is recorded per kind, per target, per hour (D-220 pt 3, test case 6). In a fixed one-hour span that is one summary.
6. The default reaction e-mails the administrators and puts the item on their "my list" (D-220 pt 4; D-239). The attacked administrator is among them (D-220 test case 4: "its owner and the other administrators told").
7. Nothing is switched off and no passkey is revoked automatically (D-220 pt 2). Only the operator can act on the addresses, from the technical log.

**Holes**
- **No numbers.** Neither the passkey threshold nor the curve of the growing wait is given. D-199's table has no passkey row. So it cannot be said whether 50 tries even fit in an hour, or whether a summary is recorded.
- **The real owner may be slowed.** The wait grows per login, so the genuine administrator could be slowed too. The text does not say whether the per-login wait applies to them from their own address.
- **"Per hour" is not defined** as a fixed or a sliding window.
- The layer contradiction from case 1 applies to the e-mail.

---

#### 3. Three actions from an agent in one request, "continue"

The task has a subject, so the workflow was woken by a reaction: a chat task has no subject (C4 D-94 pt 5).

**What the agent receives**
- One answer: a list in the order of the actions, each with its own outcome and request key (C6 §Writing in pt 3; C4 D-93 pt 4). Over HTTP this is 200 with the outcomes in the body. Over MCP it is a tool result, with a rejection marked as an error of the tool (C6 pt 4).
- **The marks are per action, with no mark for the whole** (D-226, refining D-224 pt 3).

| # | What happens | Answer to the agent |
|---|---|---|
| 1 | Passes stages 2–3. Fails a constraint at **stage 5** (C4 D-93). | `rejected`. The constraint's address and module version, the entity, the time, and its message. Values in the message pass C12, so closed ones show "closed to you" (D-98 pts 2, 4; D-160). Mark `after_change`. |
| 2 | Fails two fences at **stage 3**, which stops checking (D-93; D-95 pt 4; D-94 pt 5). Constraints are never evaluated, so nothing about the content leaks (D-93 pt 1). | `rejected` with two reasons: `value_per_action` and `outside_subject`, both `person_needed`. The action's mark is `person_needed`. |
| 3 | Taken up after 1 and 2, and passes. | `recorded`: identifier, order number, recorded time, any warnings (D-98 pt 3). |

**What is recorded**
- **Two rejection records**, one each for actions 1 and 2. Each holds the action with its facts, actor, approver, task, on behalf of, request key and fingerprint, the order number of the state it was checked against, every reason, and the stage of each reason. Action 2's record also says where checking stopped (D-98 pt 1; D-97 pt 5).
- These records are kept apart from the facts and never read with them (§2 D-28). Their personal values are destroyed after the organisation's setting, by default 1 year (D-229).
- **Action 3's facts** are recorded with the task as source (§2 D-26). They count against the task's and the workflow's limits. Rejections never count (D-95 pt 3).
- The responsible person later receives the workflow summary computed from the recorded actions (§2 D-26).

**Holes**
- **Whether stage 3 gathers every fence reason** is implied, not stated: "stop; report only these" in C4, and three reasons at stage 3 in §4 part B test case 1. I assumed both reasons are reported.
- **The MCP marking of a mixed list** (one recorded, two rejected) is not stated.
- **Are the agent's own rejections on the responsible person's "my list"?** D-190 lists only rejections of the system's actions. C6 test case 1 says they are "seen by its responsible person", without saying where.
- **Part B test case 1 says "the whole `person_needed`"** for a single action. That fits D-226 only because it is one action.

---

#### 4. Erasure: address under a 10-year hold, phone in three rejection records, a later reading at an earlier position

**Result**
1. A person of the organisation who may approve opens "erase a person", one kind of action in System (C7 D-178; §4 D-228). Who may ask and approve is content in Permissions.
2. The confirmation page shows:
   - the personal properties on the customer's own entity;
   - the entities that refer to the customer, **grouped by the property through which they refer**, found through the kernel's door 10 (C1 `04-doors.md`), for example "Invoice, as customer: address, *n* invoices";
   - **what is held, until when, and why**, from the module's `hold` (fmt §The hold; D-231 pt 1);
   - the recipients from the record of releases (D-228 pts 1, 2, 4).
3. The person confirms with a passkey, present (C7 D-173; C4 §Special actions, redaction: a person present only). The redaction passes the write gate with a reason (FACT-21).
4. **The invoice addresses are not redacted.** The gate refuses a redaction while a hold is in force (`held_by_law`, `person_needed`). The page erases the rest (D-228 pt 2). There is no override in v1. If the hold's date is not computable, the value stays held (fmt §The hold).
5. **The phone** is redacted on its facts, and the same value in the three rejection records is made unreadable too (C4 §Special actions; C1 `02` D-55; C4 D-98 test case 6).
6. Effects of the redaction:
   - The values are destroyed in the value store. The journal and its chain stay whole (C1 `05` row 4).
   - Indexes, cards, search and snapshots are rewritten within **1 hour** (§6 targets; D-243).
   - The redaction never fires a reaction (C5 D-189 pt 2).
   - The customer's login, if any, ends (C1 `02` D-172).
   - The record of releases is **kept**, and its recipients are named in the result (D-228 pt 4).
   - Backups keep the old values for at most 30 days (C1 `05` row 4).
7. **The later reading at a position before the erasure:** the phone reads **"redacted" at every R**, also at the earlier one, and a rebuilt trace shows "redacted" (§4 D-231 pt 2; C1 `03-content.md` "Redaction"). The invoice addresses still read normally, since they are held. Releasing them adds entries to the record of releases (D-179).
8. **When the hold ends, after 10 years:** the result of the erasure named the held values. A default reaction in System proposes the rest of the erasure, which again needs a person's confirmation (D-229, "when a hold ends"; base row D-229).

**Holes**
- **Departure from the standard, stated openly:** the reference calculator would return the phone at an earlier R. The system puts FACT-25 first (D-231 pt 2; CF-53).
- **All or nothing:** FACT-18 makes one action all or nothing. If a held value were included in the action, the whole erasure would be rejected. The text implies that the page leaves held values out of the action ("erases the rest") but never says so. I assumed it does.
- **How the "same values" in rejection records are found** is not stated. Door 10 covers facts in force, not rejection records, and the page's groups do not list rejection records.
- **The address on the customer's own entity:** the case does not say whether that copy is also held. Only a hold naming it would keep it.

---

#### 5. A package with `reaction` version 2 at an installation on release 1.2

**Result**
1. An administrator uses "bring in a package" (needs "who may install").
2. C10 refuses it at admission: `form_version_unknown`, naming the form `reaction`, version 2, and the first release that reads it, 1.4. The mark is `person_needed`, since the operator must upgrade the installation (§4 D-235 pt 1; C10 door row; fmt §Sources). `package_refused` is not used, because a code's meaning never changes (D-234).
3. Nothing is guessed: an unknown form version is refused (§4 D-232 row "module text format", D-152).
4. **Kept:** a technical-log line only; this is family 8. **Told:** the installer. No security summary is recorded, since this is not a wrong signature.
5. If the package came from Community OS, it shows the release each module version needs, so the organisation could know before trying (D-235 pt 1).
6. **After the operator upgrades to ≥ 1.4** (an addition, so the second part of the release number rises; D-234 pt 1), the package can be brought in again. Installing it stays a separate step (C10 D-167). Upgrading needs no stop: the standby is upgraded first, then switched to (C1 `05` row 7).

**Holes**
- **Release 1.2 cannot know "1.4".** Its table of sources lists every form at version 1, first read by 1.0.0. Later rows are *added* as forms grow (fmt §Sources). So 1.2 cannot name the first release that reads `reaction` v2, as the code promises. Whether a release fetches newer tables is not said.
- **On a shared installation the operator's upgrade touches every organisation,** and the path from the administrator to the operator for this request is not stated. D-240 lets only "a request's number" cross from the organisation, and that is described for faults.
- **A package of several versions where only one uses v2:** whether the whole package is refused is not stated.

---

#### 6. Organisation A's chain found broken mid-run; B on the same installation; then a switch to the standby

**Result**
1. **Detection:** the background check reads every closed segment again, covering the whole chain within 7 days. The check on start covers only the open segment and the links (§4 D-243 pt 1; C1 `05` row 2). So the break is found while running, up to 7 days after the damage.
2. **What the operator sees:**
   - an **alarm**, since the chain check is on the health list and "a failure is an alarm" (D-238 pt 1);
   - the alarm is e-mailed to the operator's addresses, possibly also by webhook (D-238 pt 2);
   - the status page or command, and the metrics endpoint;
   - a technical-log line naming A only by its random number (D-238 pt 4).
3. **A's kernel is closed for writing** (D-238 pt 3; D-240 pt 3):
   - every write is refused `writing_closed` (HTTP 503, `person_needed`), so agents stop;
   - reading goes on, and the head of every reading answer carries the mark;
   - the door "the state of the installation" shows "writing closed for this organisation" (D-240 pt 2);
   - the administrators get **an e-mail the system sends itself**, the one exception to "who is told is content". It reads their addresses from A's damaged kernel and may fail (D-240 pt 3; D-241 pt 2).
4. **B** sees nothing and runs on (D-238 pt 3; D-240 test case 7).
5. **The switch:** the operator switches with one command, and the term number rises (C1 `05` D-154). The standby checks every record as it receives it (D-243 pt 1), so its chain passes and **writing opens again**. No one may accept a broken chain (D-240 pt 3).
6. The copy was synchronous, so no confirmed action is lost (D-154). A's administrators are told of the operator's procedure on their folder through a summary fact and the default e-mail (D-219 pt 4a; D-220 test case 5).

**Holes**
- **The switch is per machine, not per organisation,** so it also switches B. The text says B "sees nothing", but does not say whether the switch counts as a procedure on B's folder that must be told to B's administrators (D-219 pt 4a).
- **The old, damaged main becomes the standby.** Whether every organisation's door of the state then shows "the standby not in step" is not said.
- **Order of the record:** the summary of the operator's procedure can only be recorded after writing reopens. The text does not order these steps. Nor does it say whether anyone is told that writing has reopened.
- **What waits while writing is closed** is not stated: reactions that cannot record their actions, results of the doors out that cannot be recorded, and incoming messages (503, or "received" as in D-197?). I assumed C5 resumes from how far it ran, since it moves forward only past what is decided and recorded (§2 C5 row).
- **Reading from a damaged journal is "marked"**, but whether the values read can be trusted is not addressed.

---

#### 7. An operator's notice of an upgrade to every organisation, while C's writing is closed

**Result**
1. The operator writes the notice for all organisations (D-240 pt 5).
2. In **every organisation whose writing is open**:
   - the system records a fact of the kind "operator's notice", with the system entity as actor (D-241 pt 1; base row D-241);
   - a default reaction in System tells the administrators through "e-mail a person". This is path 6: a fact of decision, the content released by C12 with each administrator as reader, then delivery by C11 (§2 path 6);
   - the result (sent, failed, and so on) is recorded as a fact in that organisation;
   - the notice is shown on the door of the state, which every login may read (D-240 pt 2);
   - it is not on "my list", since it asks no act (D-240 pt 5);
   - an organisation may have changed who is told (D-241 test case 4).
3. **Organisation C:** a notice cannot be recorded while writing is closed, so **no fact and no e-mail**. It is shown **only on C's door of the state** (D-241 pt 1, test case 6; base row D-241). C's people learn of it only by reading that door, or through an agent that reads it (D-241 test case 5).
4. **The operator sees** none of the recipients' addresses or names, and does not know who received it (D-240 pt 5, test case 4).

**Holes**
- **Through which door the operator submits the notice,** and how it becomes a fact without a login in the organisation (D-176), is not stated.
- **C after writing reopens:** whether the notice is then recorded and e-mailed is not stated.
- **What the operator learns:** whether the operator learns that C, or any organisation, did not get the notice, or that a delivery failed, is not stated. Results stay in each kernel.
- **The organisation's sending service:** e-mail goes through SMTP to a sending service the organisation chooses (§2 D-209). If none is set, the default reaction's e-mail fails (presumably `secret_missing` or `failed`). This is not addressed.
- The layer contradiction from case 1 (base pt 7) applies to the default reaction.

---

#### 8. A large insurer installs a new pricing version while a proposal waits for approval

**Result**

*Before the cut (preparation):*
1. An agent may prepare and propose; a person installs (C10 D-167 pt 1). The application's next draft is made with "move a module to a version", and C10 computes the plan of chained installs. If the chain is not ready, the install is refused `chain_not_ready`.
2. The new set's projections, kept values, compiled model and API are built beside the old ones, without holding up other actions (§2 D-23; D-109).
3. The person sees:
   - the behaviour-change report;
   - every outgoing effect;
   - "doors becoming stricter";
   - "what fires at once";
   - **proposals still waiting.** C10 asks C4's "check only" with the next set. The proposal is **named in the report and not cancelled** (C10 D-167 pt 2, test case 6).
4. **Time:** the behaviour-change report counts as a heavy report, **≤ 1 hour** for the insurer (§6, D-243). Other preparation work has no bound of its own.

*At the cut:*
5. One confirmation, from the person's own door with a passkey, freezes the application and installs it. The freeze gate runs again (D-167 pt 1).
6. One fact enters C4's order, naming the state its preparation was built on (C4 D-96). **Writing is held ≤ 1 second** (§6).
7. If another cut has entered meanwhile: `cut_overtaken`, the cut is prepared again, and the person is asked again (D-167 pt 4).
8. Every action in progress is checked again under the new version (C4 D-97 pt 3).

*After the cut:*
9. Clean-up: old projections dropped; reactions take a baseline (§2 D-23; C5 D-189 pt 2). No time bound.
10. The proposal stays on the manager's "my list" (C4 D-94 pt 7). The approval page shows "would be rejected now" (C10 D-167; C4 D-98 test case 4).
11. **If the manager approves anyway:**
    - the approval is recorded;
    - the proposed action is checked through every stage with the frame and the module set of the moment of approval, except the task's life and limits (C4 D-93 pt 5; D-95 pt 7);
    - it is **rejected by the new version**, and a rejection record is kept;
    - the proposal is **ended**. Its status is computed as "failed to record". Trying again is a new proposal (D-94 pt 7);
    - the proposer and the approver are told (§2 path 4).
12. That write's target: p99 ≤ 200 ms, plus ≤ 50 ms at the doors (§6).

**Holes**
- **The case does not fit the reference load:** §6 says the large insurer "runs on its own infrastructure", not on the shared installation this case assumes.
- **Risk to the 1-hour target:** the similar valuation of 3 million policies is estimated at 1.4–5.8 hours against 1 hour (§4 D-242), so the report's 1 hour is at risk. It is an assumption.
- **No bound** is given for the other preparation work (projections for 3 million policies) or for the clean-up. Rebuilding derived storage, ≤ 24 hours, is the nearest number. I did not apply it.
- **"Told" for an agent proposer** is not defined. "My list" belongs to persons.
- **How long a proposal may wait** (its expiry) is not stated for this case.

---

#### 9. A retailer: the retention period of 10,000 former customers ends on one day

**Result**
1. **Only if the organisation has a module with such a reaction:** retention is content (D-229, per-record "Facts"). System's default reaction covers only holds that end.
2. The reaction is set off by time, at **the next tick (1 minute) + 5 seconds** (§6; C5 D-188). It fires per entity and proposes "erase a person" for each person (D-229 "Erasure by time" pt 1).
3. Each proposal is a reaction's own action: actor the system, approver the installer of the version (C4 D-94).
4. **No erasure happens without a person:** a person must be present for a redaction (D-55). Erasing on an advance approval was explicitly not chosen (D-229 pt 3).
5. **One confirmation page** shows them together: "10,000 former customers", the groups by role, and what is held. One passkey confirmation erases them (D-229 pt 1). If any part shown is closed to the confirming person, the confirmation is refused `confirmation_closed` (§4 catalogue; C7 D-178).
6. Held values are left out and named. When their holds end, the default reaction in System proposes the rest (D-229 pt 2).
7. Redactions fire no reactions (C5 D-189).
8. Derived storage is rewritten **in one pass, within the time of rebuilding derived storage**: Nusantara ≤ 1 hour, the insurer ≤ 24 hours (§4 D-244 pt 3; §6).
9. **If no one confirms,** the data stays past its period, stated openly. The proposals stay and remind, on the approver's "my list" (D-229 pt 3; D-239).
10. **Separately,** these customers' values in rejection records are destroyed by the system after the setting, by default 1 year, with no person needed (D-229).

**Holes**
- **How 10,000 per-entity proposals become one page** is not stated. Gathering is only for waking an agent (C5 D-191 pt 4). "An approval of a proposal is used once" (C4 D-94 pt 4) sits uneasily with one confirmation for 10,000 proposals.
- **No number for a retailer:** the retailer matches no reference load, so the time bound is unclear. I assumed Nusantara's ≤ 1 hour if it is of that size.
- **The tick target with 10,000 firings in one tick** is not stated: whether the target applies to each firing or to all of them.
- **One action, or 10,000?** Whether one confirmation makes one action or 10,000 is unsaid. If one, it may meet the door's limit of 10,000 facts in one action (C6 D-199). Whether that limit applies to a confirmation is unclear.
- **Who may approve** an erasure proposal is content and was not given.

---

#### Holes found (all cases)

1. The layers contradict each other: "a configuration module never uses a capability module" (base pt 7), yet System's default reactions use "e-mail a person" (cases 1, 2, 7).
2. No threshold for a security summary from wrong-signature packages; one forged package may tell no one (case 1).
3. Who is told of a refused package: family 8 says the author or installer; D-220 says the administrators (case 1).
4. How an organisation-home's public key reaches an installation (case 1).
5. No numbers for the passkey threshold or the curve of the growing wait; whether the real owner is slowed per login; "per hour" undefined (case 2).
6. Stage-3 gathering of several fence reasons implied, not stated; MCP marking of a mixed "continue" answer unstated (case 3).
7. Whether an agent's rejections reach the responsible person's "my list" (case 3).
8. FACT-18's all-or-nothing against "erases the rest" when held values are on the page (case 4).
9. How the "same values" in rejection records are found at erasure (case 4).
10. The system departs from the standard's reading at an earlier R (stated openly, CF-53) (case 4).
11. Release 1.2 cannot name "first release 1.4" from its own table of sources (case 5).
12. No path from an organisation's administrator to the operator for an upgrade; how a multi-version package is refused (case 5).
13. A standby switch is per machine and touches B; whether B is told; the door of the state after the switch (case 6).
14. What happens to reactions, results of sending, and incoming messages while writing is closed; order of the summary and the reopening; whether reopening is told; trust in reads from a damaged journal (case 6).
15. The operator's notice: its door, its fate in C after reopening, and what the operator learns of failures (case 7).
16. The default e-mail depends on the organisation having chosen a sending service (cases 1, 2, 7).
17. The insurer case conflicts with §6 (the insurer runs on its own infrastructure); the 1-hour report is at risk; preparation and clean-up are unbounded; "told" is undefined for an agent proposer; no proposal expiry (case 8).
18. 10,000 proposals on one page and "used once"; one action or 10,000, and the 10,000-facts limit; the tick target for mass firings; no reference load for a retailer; retention exists only if a module provides it (case 9).
