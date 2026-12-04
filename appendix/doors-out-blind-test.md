# Blind paper test of the doors out

*Run 4 Dec 2026, at the closing of the doors out. Cited by [C11 closing](../spec/3-components/c11-doors-out.md#closing) (D-215).*

## Method

- **Nine cases**, one or two per part of the doors out, their expected results written before the run and approved by Fareza.
- **A fresh session**: `claude -p --restricted --strict-mcp-config --tools "Read,Glob,Grep" --model opus`, started in a folder outside this repository holding only a copy of `spec/` and the standard's normative text (`00-principles.md`, `01-glossary.md`, `rules.md`, `form/`, `content/`, `appendix/A-notation.md`). No log, no tests, no conversation. The expected results were kept outside that folder.
- It ran 24 turns.

## The expected results

| # | Domain | Expected | Traced |
|---|---|---|---|
| 1 | Logistics | Not tried again; "outcome unknown", the responsible person told; they check with the courier, then record a new decision linked to the first | ✓ |
| 2 | HR | The whole message not sent, a part closed; the notice names the field, never its value | ✓ |
| 3 | Retail | Refused before the call leaves. **Which result is recorded is not clear in the text**: "failed" expected, and a hole if not written | ✓ The hole expected was found |
| 4 | School | Sent; the empty field left out of its member | ✓ |
| 5 | Payments | Tried again with the same key, then "sent"; Stripe's answer recorded apart, through the doors in | ✓ |
| 6 | Agents | Given up when the task ends: "failed", the responsible person told; the agent connecting later and acting under that task refused at the door | ✓ Refused; *found:* where it is refused is not placed |
| 7 | Clinic, a test kernel | The first "not sent, test kernel"; the second sent through the test kernel's SMTP account | ✓ |
| 8 | Banking | 1,000 go, 2,000 held, the responsible person told; the bank's destination paused for 2 hours; that wait counted apart from the target | ✓ |
| 9 | Between two Unitis | Tried again with the same key; B records once, A records "sent" once | ✓ |

## The cases, as given

This folder holds two things:

- `system/spec/` — the specification of a system (start at `system/spec/1-scope.md` and `system/spec/2-architecture.md`; the components are in `system/spec/3-components/`);
- `standard/` — the normative text of the standard the system builds on (`rules.md` lists every rule by ID).

Links that point outside this folder are not available; work only from what is here.

#### Your task

Trace each case below **only by what the specification and the standard say**. For each case give:

1. **The result**: what happens, step by step — which component does what, what is recorded, what the caller or the person is told.
2. **Where it rests**: the file and section (and decision ID or rule ID where the text gives one) for every step.
3. **Holes**: where the text is silent, unclear, or contradicts itself, say so plainly, and say what you assumed. Do not fill a gap silently.

Do not guess what the authors meant beyond the text. A short, exact answer is better than a long one.

#### The cases

All cases happen in an organisation's main kernel unless a case says otherwise.

1. **Logistics.** A reaction decides to book a pickup through a courier's API. The courier does not recognise any key of a sending, and the mapping carries no mark about sending again. The courier answers HTTP 502.
2. **HR.** A payslip is sent to an employee through an outgoing mapping. One of its fields, the bonus, is closed to that employee by a read rule.
3. **Retail.** An outgoing call to a supplier is decided. The supplier's address, a setting, resolves to an address inside the server's own private network.
4. **School.** A report card is sent to a parent through a call: a group that repeats, one member per subject. For one subject the grade is empty.
5. **Payments.** A reaction decides to create an invoice at Stripe. The first attempt fails: the connection breaks before the message leaves. Stripe recognises the key of a sending.
6. **Agents.** A reaction wakes a claims agent on an agent platform that cannot take a token per task in one call. The platform is unreachable until after the task has ended. Later, the agent connects and tries an action under that task.
7. **Clinic, a test kernel.** In a test kernel, a reaction e-mails two reminders: one to a real patient's address typed into the test data, one to a doctor whose address is on the test kernel's list of addresses that may receive.
8. **Banking.** 3,000 payment instructions are decided in one day for one outgoing mapping whose ceiling is the default. The bank's API answers the first calls with HTTP 429, "try again after 2 hours".
9. **Between two Unitis.** Organisation A sends a purchase order to organisation B's Uniti through a mapping marked safe to send again. The time runs out after the message has left. What do A and B each record?

Write your answer as one Markdown document, a section per case, and end with a short list of every hole you found.

## The trace, as returned

Short names for the files used below:

- **C11** = `system/spec/3-components/c11-doors-out.md`
- **§2** = `system/spec/2-architecture.md`
- **C12** = `system/spec/3-components/c12-read-gate.md`
- **C5** = `system/spec/3-components/c5-reactions-and-clock.md`
- **C4** = `system/spec/3-components/c4-write-gate.md`
- **C6** = `system/spec/3-components/c6-doors-in.md`
- **C7** = `system/spec/3-components/c7-identity.md`
- **C1k** = `system/spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md`
- **FMT** = `system/spec/3-components/c2-model-store/12-module-text-format.md`

**Steps shared by every case.** These steps are not repeated in each case.

- **The decision is recorded first.** A reaction fires (C5), and the write gate (C4) records the decision to send. The actor is the system entity, the reaction is the basis of authority, and the approver is whoever installed the version. Sources: §2 path 3, step 3; §2 path 6, step 1; C5 "A reaction's own action" (D-190).
- **C11 finds its work.** It reads the decisions that have no result yet through the evaluator's door 13. Source: C11 Concept, point 2 (D-208).
- **The content is released by the read gate.** C11 asks C12 for the content. C12 has C3 compute the content and the recipient at the position of the decision, and judges it with the recipient as reader. Sources: §2 path 6, step 2; C12 "Messages out" (D-184).
- **The result is a fact.** C4 records the result with the system as actor. It carries the outcome, the code and text from outside, and a fingerprint of what was sent. Source: C11 "Delivering once", point 3 (D-211).
- **"Told" means "my list".** It means a line on the responsible person's list of things to handle. No message is sent about a failure. Sources: C5 D-190, points 1–2; C6 "my list".
- **Retries are not facts.** They stay in a technical log. Sources: §2 Outgoing effects (D-22); C11 D-211.

---

#### 1. Logistics: courier answers 502, mapping not marked

**Result**
1. The mapping has no mark, so it is **not safe to send again**. (C11 Concept, point 3, D-208; FMT "The outgoing mapping", `safe_to_send_again`)
2. The courier's entity is the reader. The content goes out only if the module opens it to that entity. (C12 "Who reads", D-180)
3. Before the attempt, C11 writes an **"attempt started"** note in the organisation's folder. (C11 D-211, point 6)
4. The courier answers HTTP 502. C11 classes this as **"not known"**: the server may have acted. (C11 D-211, point 2)
5. **It is not tried again.** The result is **"outcome unknown"**, with code 502 and the courier's text. (C11 D-211, point 2; D-208, point 3)
6. The module's responsible person for its reactions is told on "my list". (C5 D-190; §2 path 6, step 4)
7. That person checks with the courier. If the pickup is needed, they record a **new decision to send**, linked to this one and with themselves as actor. Its content is computed at its own position. (C11 D-211, point 5)

**Holes**
- **Three texts disagree on what an answer from outside means.**
  - D-208's table says "certainly arrived — the recipient answered".
  - D-211 says a 502 is "not known".
  - C6 D-197, point 2 says "a passing fault … is tried again by the doors out", with no exception for mappings that are not safe.
  - I followed D-211, which is the most specific text.
- **Later decisions about the same pickup are not held back.** Ordering only holds a decision while an earlier one "has no result" (D-211, point 4). "Outcome unknown" counts as a result, so a later "cancel pickup" would go out while the first booking's fate is still unclear. The text is silent on whether that is intended.
- **Possibly no key header.** Nothing says whether `key_header` is required on an HTTP mapping. Here the courier recognises no key, so I assumed none is sent.

#### 2. HR: payslip with a bonus closed to the employee

**Result**
1. C12 judges the content with the **employee** as reader, at the position of the decision. (C12 D-182, point 1; D-184)
2. The bonus is closed to the employee, so **nothing is released** and the whole message is not sent. The employee is one of the organisation's own persons, and such a person is treated like an outside recipient here: "not sent", not "released like an answer". (§2 path 6, step 2; C5 Closing, gap 8, D-193; C12 Closing, gap 5)
3. C11 does not count this as one of its refusals. It is the read gate's verdict, recorded as the result. (C11 Concept, point 5)
4. The result is **"not sent"**, with the reason **"a part closed to the recipient"**. (C11 D-210, hole 18; §2 path 6, step 4)
5. The responsible person is told on "my list". The notice names the field **bonus, by its path**, and why it is closed (no opening, closed by a rule, or not there). It **never names the value**. The notice is itself released to the responsible person like an answer. (C12 D-184, point 3; C12 gap 5)
6. Nothing personal was released, so I found no entry in the record of releases. (C12 D-184, point 4)

**Holes**
- **The channel is not stated, and the outcome depends on it.**
  - Over HTTP, the bonus is its own field and the steps above hold.
  - Over e-mail, the only fields are `subject` and `text`, and the text is judged as one value under its own read rule. The text says "a module that puts a value into a text closes the text where that value would be closed" (FMT rule 5). It does not say whether the compiler enforces this or the author must. If it is not enforced, the bonus could go out inside the text.
  - I assumed HTTP.
- **Who decided is not stated.** The case does not say whether a reaction or an approved proposal decided to send. That changes who "the responsible person" is. I assumed a reaction, so the module's responsible person.
- **The example uses another word.** In an example, FMT writes a closed part as `closed`, while D-210 calls it a reason of `not_sent`. The meaning is the same; the naming differs.

#### 3. Retail: the supplier's address resolves into the server's private network

**Result**
1. The address is a base address from a setting, plus a path. The read gate does not judge it as content. (C11 D-209, point 1, "Address"; C12 D-184, point 2)
2. C11 resolves the name and checks the result **at every connection**. An address inside the server's own network is **refused**. (C11 D-209, point 4)
3. This is one of the doors-out refusals for a mechanism: "a destination refused". (C11 D-208, point 5)
4. Only the **operator** of the installation can open such an address, one at a time. A setting of the organisation cannot. (C11 D-209, point 4)

**Holes**
- **No result is defined for a refused destination.** The results listed are sent, failed after giving up, refused by the recipient, outcome unknown, and not sent (five reasons). None covers it. (§2 path 6, step 4; C11 D-208, D-210)
- **Not said whether anyone is told,** or whether C11 keeps retrying until it gives up after 24 hours.
- **Closest analogy.** D-57 says a missing or wrong secret is "recorded as failed, the responsible person told". By analogy I would expect "failed" plus a notice, but the text does not say so.

#### 4. School: report card with an empty grade

**Result**
1. C12 judges the content with the **parent** as reader. If any subject were closed to the parent, the whole message would not be sent. (C12 D-184, point 1)
2. The subjects form a **group that repeats** (`each`), one member per subject. (FMT "A field"; C11 D-210, hole 3)
3. An **empty value means its field is left out**. So the grade field is missing from that subject's member, and the member itself still goes out. (C11 D-210, hole 18; FMT rule 3)
4. The message is **sent** if the call succeeds. Nobody is told about the missing grade.

**Holes**
- **"Empty" versus "not computable" changes the outcome.** If the grade is a computed property that comes out *not computable*, the whole message is not sent, for "a field not computable" (D-210). The standard forbids turning a not-computable result into empty (`standard/rules.md`, CALC-29). Which one applies depends on how the module defines the grade. I took the case as written: empty.
- **"In a list, the member" is ambiguous.** FMT rule 3 says "in a list, the member" is left out. It is unclear whether this covers `each` groups or only fixed `list`s. Either way, the member here is not empty, only one of its fields.
- **The parent cannot tell what a missing grade means.** It could be "no grade" or a gap. The text rejects silent omission for *closed* members (D-184, point 1: "a supplier receiving four lines of five would take the order as whole"), but allows it for *empty* fields. Nothing reconciles the two.
- **Where the address lives is stated two ways.**
  - D-210, hole 2 says "the address is a property of the recipient's entity".
  - FMT `destination.address` says "a property of the concept".
  - I assumed a computed property on the report card that reads the parent's address. This hole applies to cases 2 and 7 as well.

#### 5. Payments: Stripe, the connection breaks before the message leaves

**Result**
1. The mapping is marked `safe_to_send_again` (FMT sample `create_stripe_invoice`; D-208, point 3).
2. Stripe's entity is the reader. The module must open the content to it. (C12 "Who reads"; Closing, gap 6)
3. The first attempt fails before the message leaves, so it **certainly was not processed**. It is **always tried again**, whatever the mark. (C11 D-208 table; D-211, point 2)
4. The waits between tries grow. No "attempt started" note is written, because notes are only for mappings that are not safe. (C11 D-211, points 2 and 6)
5. Each retry sends the **same key**: the identity of the decision fact, in `Idempotency-Key`. (C11 D-209, point 1; D-211, point 1)
6. On HTTP 2xx, the result is **"sent"**, with its code and the fingerprint of what was sent. (C11 D-211, points 2, 3 and 7)
7. Stripe's reply is recorded **separately**, through C6 and the incoming mapping named in `answer`. Its actor is Stripe's system entity, and its request key is derived from the decision. If the write gate rejects that reply, "sent" stands and the rejection goes on "my list". (C11 D-211, point 3; C6 D-197, point 1)
8. If 24 hours pass with no success, the result is "failed after giving up". (C11 D-211, point 2)

**Holes**
- **How C11 knows the message "did not leave".** The text does not say how this is detected. I took it as given by the case.

#### 6. Agents: platform unreachable until after the task ends; the agent acts later

**Result**
1. The platform cannot carry a token per task in one call. So the workflow uses **way b, a key per workflow**:
   - an administrator issues it from a person's own door;
   - a person enters it in the platform's vault;
   - it is kept only as a fingerprint;
   - it holds only for the **open tasks of that workflow**;
   - the wake-up call carries only the identity of the task.

   (C11 D-212, point 2; C7 D-175, point 3)
2. C5 checks the agent's limit, and the task is opened by the system. Waking an agent is **not under the daily ceiling**. (C5 D-191, point 5 and gap 3; C11 D-213, point 2)
3. The platform cannot be reached, so the call is handled like any delivery and tried again. C11 **gives up when the task ends**. The result is **"failed after giving up"**, and the **workflow's** responsible person is told. (C11 D-212, point 3; C5 D-190, point 1)
4. Later, the agent connects with the workflow key and acts naming the ended task.
   - The key holds only for open tasks, and every action is "checked open and of that workflow". (D-212, point 2)
   - The write gate's stage 3 checks that the task is alive at the recorded time. (C4 D-95, point 1)
   - So the action is **refused**.
   - An ended task also **reads nothing**. (C12 floor, D-178)
5. **The stated risk applies.** The same key would be accepted for **another open task of the same workflow**, within that task's limits. (D-212, point 2)

**Holes**
- **Where the refusal happens is not placed.** C7 D-175, point 3 says an action after the task "is refused at the door", but that sentence is about the token (way a). For way b, D-212 does not say whether the door or C4 stage 3 refuses. This changes what is kept: a refusal at the door records nothing, while a stage-3 rejection leaves a rejection record (§2 I-A8, CALC-42).
- **How the agent knows the task's identity is unexplained.** The wake-up call never arrived.
- **Which limit comes first is not said:** 24 hours or the end of the task. I assumed whichever is earlier.
- **The summary.** When a task ends, a summary goes to the responsible person (`c2-model-store/10-agent-workflows.md`, point 7). Nothing says how it reads for a task where the agent was never woken.

#### 7. Clinic test kernel: two e-mail reminders

**Result**
1. A test kernel runs reactions as the main kernel does. Its effects go only to test destinations. (C1k "Kinds of kernel", D-40; C5 gap 7)
2. One message has one recipient, so there are **two decisions**. Each is released by C12 with its own recipient as reader. (C11 D-209, point 3)
3. **The patient.** The address is not on the test kernel's list of addresses that may receive. The result is **"not sent"**, with the reason **"test kernel"**, and the responsible person is told. (C11 D-213, point 3; D-210, hole 18; §2 path 6, step 4)
4. **The doctor.** The address is on the list, so the e-mail goes through the SMTP service set for the kernel. The password is the secret registered for the **test** kind of kernel. The Message-ID is derived from the decision. When the service accepts it, the result is **"sent"**. (C11 D-209, point 3; C1k "Secrets per kind")
   - If no test secret is registered, C11 refuses. The sending is recorded as failed and the responsible person is told. (D-57)

**Holes**
- **The order of the checks is not stated:** the test-kernel list versus the read gate's release. If C12 releases first, the patient's personal values go into the **record of releases** for a message that was never sent. D-186 keeps a release that is followed by a failure, but "not sent, test kernel" is not discussed.
- **No rule picks one reason when two apply**, for example a closed part and an address not on the list.
- **A real e-mail account can still leak.** The test kernel's SMTP host and account are settings inside the test kernel. A real sending account typed there still sends to the addresses on the list; the text only states this risk for HTTP keys.

#### 8. Banking: 3,000 instructions, default ceiling, HTTP 429 "after 2 hours"

**Result**
1. All 3,000 decisions are recorded as facts. (§2 path 6, step 1)
2. The **ceiling** is the mapping's `ceiling`, or failing that the system default of **1,000 a day** (an assumption in the text). Messages over it are **held** (the 2,000 left), and the responsible person is told. An **administrator** then releases or cancels each one, as an action recorded through C4. A cancelled message's result is **"not sent"**, with the reason **"cancelled at the ceiling"**. (C11 D-213, point 2; FMT `ceiling`)
3. Calls are limited to **10 in flight to one destination** and **50 per organisation**. Over those limits a message waits; it is never refused. (C11 D-213, point 1)
4. If the mapping is not marked safe (the case does not say), C11 writes an "attempt started" note before each attempt. (C11 D-211, point 6)
5. The bank answers **429**. That means **certainly not processed**, so it is always tried again. (C11 D-211, point 2)
6. "Try again after N seconds" **pauses the whole destination** for N seconds. Here N is 7,200, so the bank is paused for 2 hours. Other destinations go on. (C11 D-213, point 1; D-211, point 2)
7. Calls that still have not succeeded after 24 hours get the result **"failed after giving up"**. Held messages do not count toward the 24 hours. (C11 D-211, point 2; D-213, point 2)
8. The outside's wait is counted **apart** from the 5-second target. (C11 D-213, point 5)
9. The text states openly that the ceiling limits the harm but does not prevent it: the messages under the ceiling still go. (D-213, point 2)

**Holes**
- **The ceiling is not fully defined:**
  - what "a day" is (whose time zone, and where the window starts);
  - whether it counts decisions or attempts;
  - whether released messages count toward the next day's ceiling.
- **When the 24 hours start is not said:** at the decision, at the first attempt, or at release for held messages.
- **The pause is not reconciled with giving up.** A 2-hour pause on a destination with 1,000 messages waiting at 10 in flight is not checked against the 24 hours.

#### 9. Between two Unitis: purchase order, mapping marked safe, time runs out after the message left

**A's side**
1. C12 releases the purchase order with **B's entity** (B is treated as an outside system) as reader. (C12 D-184; Closing, gap 6)
2. The call is proved by a **signature over the body**. The key is the identity of A's decision fact, which B reads as **the message number**. (C11 D-209, point 2; D-211, point 1)
3. The time runs out after the message left, so the state is **"not known"**. Because the mapping is marked safe, A **tries again with the same key**, and no note is written. (C11 D-208, point 3; D-211, points 2 and 6)
4. B answers 200, so A records the result **"sent"**, with the fingerprint. B's reply is recorded separately through A's C6 if an `answer` mapping is named. Retries stay in A's technical log. (C11 D-211, point 3; C6 D-197, point 1)

**B's side**
1. **First arrival.** B's identity (C7) checks the signature. The incoming mapping makes it an action, and C4 records it:
   - actor: A's outside-system entity;
   - request key: A as sender plus the message number;
   - source: A and the message number;
   - approver: the installer's advance approval.

   (C6 D-197, points 3 and 5; §2 D-27, D-28)
2. **Retry.** The same key arrives again, so C4 returns the **first result**. Nothing new is recorded, and B answers **200 "received"**. (§2 D-28; path 1, step 3; C6 D-197, point 5)
3. **If B's write gate had rejected the order,** B keeps the rejection record and tells its module's responsible person, but still answers "received". A then records "sent" for an order that B rejected. (C6 D-197, point 5)

**Holes**
- **"Same content" is not defined across a retry.** A number used again with other content is an error (C6 D-207, point 6). The retried body is computed at the same position, so it should be identical. But a signature with a time stamp (C7 D-175, point 4a) would differ, and the text does not say whether the signature counts as content.
- **A learns nothing from "received".** It cannot tell whether B recorded the order or rejected it. Only B's responsible person knows.

---

#### Every hole found

1. **What an answer from outside means:** D-208 ("the recipient answered" means arrived), D-211 (500/502/504 are "not known") and D-197 ("a passing fault is tried again", with no exception) disagree. (Case 1)
2. **"Outcome unknown" ends the ordering wait,** so a later message about the same entity can go out while the first one's fate is unknown. (Case 1)
3. **Whether `key_header` is required** when the recipient recognises no key is not said. (Case 1)
4. **E-mail text as one value:** "a module that puts a value into a text closes the text" is not said to be enforced. (Case 2)
5. **Naming in examples:** FMT writes `closed`, while D-210 has "closed part" as a `not_sent` reason. (Case 2)
6. **A refused destination has no defined result, notice or retry rule.** (Case 3)
7. **Empty versus not computable:** the outcome depends on how the module defines the property. Silent omission is allowed for empty fields but rejected for closed members. (Case 4)
8. **"In a list, the member"** is ambiguous for `each` groups. (Case 4)
9. **The address is placed two ways:** on the recipient's entity (D-210, hole 2) or on the concept (FMT). (Cases 2, 4, 7)
10. **How C11 detects "before the message left"** is not said. (Case 5)
11. **Way b, a task ended:** the refusal is placed neither at the door nor at C4 stage 3, so it is unclear whether anything is recorded. (Case 6)
12. **The agent learning a task's identity** without a wake-up is unexplained. (Case 6)
13. **Giving up at "task ends" versus 24 hours:** which comes first is not said. (Case 6)
14. **The summary of a task that was never woken** is not covered. (Case 6)
15. **In a test kernel, the order of the list check and the release** is not stated, so a personal value may be recorded as released for a message never sent. (Case 7)
16. **No precedence rule** when two "not sent" reasons apply. (Case 7)
17. **A real SMTP account set in a test kernel's settings** still sends to the listed addresses. The risk is stated only for HTTP. (Case 7)
18. **The ceiling:** its day boundary and time zone, what it counts, and whether released messages count toward the next day are undefined. (Case 8)
19. **When the 24 hours start** is undefined: at the decision, the first attempt, or release. (Case 8)
20. **Whether a signature with a time stamp makes a retry "other content"** at B is not said. (Case 9)
21. **Who decided is not stated in case 2,** and that changes who the responsible person is. (Case 2)

## The notes sorted

| # | Note | Sort | Done |
|---|---|---|---|
| 1 | What an answer from outside means: "the recipient answered", 500 – 504 "not known", "a passing fault tried again" | Stale | D-208's table and C6 fixed |
| 2 | "Outcome unknown" ends the wait of order | Hole | Point 2 |
| 3 | Whether `key_header` is required | Unclear | The format, `http` |
| 4 | An e-mail's text closed where a value in it is: not enforced | Hole | Point 6 |
| 5 | `closed` against a reason of `not_sent` | Unclear | The format, the result of an example |
| 6 | A destination refused has no result | Hole | Point 1 |
| 7 | An empty field left out in silence; empty against not computable | Hole | Point 6, stated openly |
| 8 | "In a list, the member" | Unclear | The format, rule 3 |
| 9 | The address on the recipient's entity or on the concept | Stale | The format, its samples, and the stand-in fixed |
| 10 | How "before the message left" is known | Unclear | D-211, point 2 |
| 11 | A key per workflow and an ended task: where the refusal is | Hole | Point 3 |
| 12 | How an agent never woken learns its task | The case's premise | Every action names its task (D-95); an agent never woken has none to name |
| 13 | 24 hours against the end of the task | Unclear | Point 5 |
| 14 | The summary of a task never woken | Already stated | The summary is computed from the actions really recorded (D-83) |
| 15 | A test kernel's list checked before or after the release | Hole | Point 4 |
| 16 | No order when two reasons of "not sent" hold | Hole | Point 4 |
| 17 | A real SMTP account in a test kernel | Unclear | D-213, point 3 |
| 18 | The ceiling: its day, what it counts, released messages | Hole | Point 5 |
| 19 | When the 24 hours start | Hole | Point 5 |
| 20 | A signature with a time stamp, and "other content" | Unclear | C6, closing, point 6 |
| 21 | Who decided in case 2 | The case's premise | Either way, the module's or the workflow's responsible person |
| 22 | *Not found by the trace, found while sorting:* another Uniti puts the key of the sending in a header; the incoming mapping read its number only from the body | Hole | Point 7 |
