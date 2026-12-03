# Blind paper test of the doors in

*Run 3 Dec 2026, at the closing of the doors in. Cited by [C6 closing](../spec/3-components/c6-doors-in.md#closing) (D-207).*

## Method

- **Nine cases**, one or two per part of the doors in, their expected results written before the run and approved by Fareza.
- **A fresh session**: `claude -p --restricted --strict-mcp-config --tools "Read,Glob,Grep" --model opus`, started in a folder outside this repository holding only a copy of `spec/` and the standard's normative text (`00-principles.md`, `01-glossary.md`, `rules.md`, `form/`, `content/`, `appendix/A-notation.md`). No log, no tests, no conversation. The expected results were kept outside that folder.
- It read 13 files of the specification and the rules; 21 turns.

## The expected results

| # | Domain | Expected | Traced |
|---|---|---|---|
| 1 | Payments | The value goes on as written; the write gate rejects and records it; Stripe answered "received", so it does not send again; the responsible person told | ✓ |
| 2 | Between organisations | The doors do not judge; a constraint of the module rejects; without one, the confirmation is recorded with B as actor, traceable | ✓ |
| 3 | Clinic | Not a number, not 0: "closed to you" | ✓ Refused before computing (layer 1), as decided |
| 4 | Insurance | The note allowed; the phone refused `outside_subject`, unless the kind says `beyond_subject` | ✓ |
| 5 | HR | Refused "not there", exactly as for an identifier that does not exist | ✓ for the closed entity; *found:* the one that does not exist may be refused at another stage |
| 6 | Trading | Refused at freezing: an address that exists exists in every later version | ✓ |
| 7 | Finance | Only the corrections the auditor may see appear and count | ✓, with holes on counts and reasons |
| 8 | School | Refused: never its own workflow's settings or card | ✓ |
| 9 | Migration | Each row one message; names in NFC; the repeated row gets the first result; the operator raises the limits | ✓ |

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

1. **Payments.** A payment provider (Stripe) sends a webhook to the organisation's incoming address. The amount arrives as the text `"15.000,00"`, where the incoming mapping expects a number with a scale and a unit.
2. **Between organisations.** Thirty suppliers each run their own system and send order confirmations through **one incoming mapping for every supplier**. Supplier B sends a confirmation that names, by its order number, an order placed with supplier A.
3. **Clinic.** A receptionist uses an agent in a chat and asks: "how many diabetes patients did we see this month?" Diagnoses are closed to receptionists by the read rules.
4. **Insurance.** A claims agent is woken by a reaction for claim K1. In its task it first records a note about the policy holder of K1, then tries to change the policy holder's phone number. Its workflow allows both kinds of action, directly.
5. **HR.** Sari uses an agent in a chat, within a workflow. The agent proposes a bonus for an employee whose entity is closed to Sari. Compare with the answer for an employee identifier that does not exist.
6. **Trading.** A new version of a module removes a property that an outside application reads through the API.
7. **Finance.** An auditor, who is not an administrator, opens the system's door for corrections. Some of the corrections are about salaries, which are closed to the auditor.
8. **School.** An administrator asks the Studio's agent, in a chat, to raise a limit of the very workflow under which that agent is working.
9. **Migration.** An organisation moves 350,000 old customers in through CSV. Some names arrive in another Unicode form than the same names already stored, and one row repeats the message number of an earlier row.

Write your answer as one Markdown document, a section per case, and end with a short list of every hole you found.

## The trace, as returned

**Sources and short names used below:**
- **§1**, **§2**: `system/spec/1-scope.md` and `system/spec/2-architecture.md`.
- **C*n***: the files in `system/spec/3-components/`.
- **C2/08**, **C2/09**, **C2/10**, **C2/06**: the mappings, read rules, agent workflows and settings files in `system/spec/3-components/c2-model-store/`.
- **fmt**: `system/spec/3-components/c2-model-store/12-module-text-format.md`.
- Rule IDs come from `standard/rules.md`.

---

#### 1. Payments: Stripe sends `"15.000,00"`

**Result**

1. **C6 receives the webhook at Stripe's own incoming address.** The sender is known from that address before anything is read (C7, Closing, gap 5, D-178).
2. **C7 checks Stripe's signature** with the secret from the vault (C7, "Agents and outside systems", point 4a, D-175). If the signature is false, the message is refused at the door, only a technical log is kept, and nothing is recorded (C6 D-194 point 3; D-199 point 5).
3. **C6 chooses the one mapping whose `match` fits.** If none fits, Stripe is answered "received" and nothing is recorded (C6 D-197 point 4; fmt "The incoming mapping", rule 1).
4. **C6 applies the "scale and unit" change.** A number must be read "from its digits" (fmt rule 2; C6 D-197 point 6). `"15.000,00"` does not read as a number: module text allows "digits and a point; no thousands mark" (fmt, values table), and the standard's notation uses a point for decimals and a comma only every three digits (NOTATION-5). So **the value goes on as written, as the received text**. The doors do no rounding, conversion or guessing (fmt rule 8; C6 D-194 point 3).
5. **The request key is Stripe plus the event number** (fmt `number`; D-97 rule d).
6. **C4 handles it at stage 2, "fit of values".** A text in a number property breaks VALUE-2, and probably VALUE-5 (no unit). Checking **stops** there and reports only those reasons (C4, "Checking one action", D-93).
7. **A rejection record is kept** (CALC-42). It holds:
   - Stripe's entity as actor;
   - the installer's advance approval (C4 D-94, "Outside system");
   - a source naming Stripe and its message number (§2 D-27);
   - the reason with its standard rule ID (C4 D-98 point 2).
8. **Stripe is told "200 received"** (C6 D-197 point 5).
9. **The module's responsible person is told** through "my list" (C6 D-197 point 5; D-198 point 7). They read the rejection record filtered by C12 (C4 D-98 point 4).
10. If Stripe sends the same event again, the same key returns **the same rejection** (C4 D-97 rule b).

**Holes**

- **Contradiction: what Stripe is told.** §2 D-27 and C2/08 say "the reason goes back to the sender". C6 D-197 point 5 says "200, received". I followed D-197 because it is later.
- **The number grammar for incoming text is not defined.** "A text written as one [a number]" (fmt rule 3) is not defined. I assumed the module-text form or the standard's notation, and both reject `"15.000,00"`.
- **The unit when the scale fails.** fmt says "one of the two is enough" for scale and unit. It does not say whether the mapping's unit is still attached when the scale cannot apply. That decides whether VALUE-5 is reported next to VALUE-2.
- **The payment cannot be replayed.** The key is fixed (sender plus number), so fixing the mapping later cannot reprocess this event. No text describes how to recover it. I assumed a person records the payment by another kind of action.
- **The raw message on a rejected action.** fmt `keep_raw` attaches the raw message "to the action". The text is silent on what happens when the action is rejected.

---

#### 2. Thirty suppliers, one mapping; supplier B confirms supplier A's order

**Result**

1. **B has its own incoming address, secret and entity.** C7 recognises B (C6 D-197 point 3; C7 gap 5).
2. **The mapping's sender is `{"concept": "Supplier"}`**, so B is the actor of its own message (fmt sender; C6 D-197 point 3). The key is B plus B's message number, so it cannot clash with A's numbers (D-97 rule d).
3. **The order is found by `find: order_number`.** C4 does the lookup "as known when the message arrives", and the action is accepted if exactly one entity holds the number (fmt rule 5; C4 D-96 point 3). A's order is found.
4. **Nothing mechanical ties the order to its sender.** The rule that an agent may act only on what it may see applies to agents only (C6 D-201 point 4). Outside systems are covered by the installer's advance approval for the mapping's kind of action (C2/08; C4 D-94). So the outcome **depends on content**:
   - With no constraint like "the confirming actor is the order's supplier" (written with `this_action.actor`, C4 notes), **B's confirmation is recorded on A's order**.
   - With such a constraint, it is rejected at stage 5 and the responsible person is told (C6 D-197 point 5).
5. **B is answered "200 received" in both cases** (C6 D-197 point 5), so B learns nothing.

**Holes**

- **No stated guard on the sender.** Nothing in the specification (no mapping rule, the C6 D-197 case 3 test, or a Studio warning) catches a mapping shared by many senders that lets one sender touch another's entities. C6 D-197 case 3 is marked ✓ without testing this.
- **The Supplier party and the outside system entity.** It is unclear whether they are the same entity. "Each keep their own … entity" (C6 D-197 point 3) against "the outside system is an entity of its own" (C2/08). A constraint comparing actor and supplier needs to know which it is.
- **Which key applies between organisations.** D-22 and D-28 say the key between organisations is the identity of the decision fact. D-197 says it is sender plus message number. It is unstated which one applies when both sides run Uniti.

---

#### 3. Clinic: a receptionist's agent asks "how many diabetes patients this month?"

**Result**

1. **The agent comes in through MCP.** C7 recognises the agent and the receptionist (§2 path 4).
2. **The agent writes a free question.** "Now" comes from the kernel's clock and *R* is the latest knowledge (C6 D-198 point 1; C3 free questions, condition 3).
3. **C12 judges it at layer 1, before computing.** The formula **uses** diagnosis as a filter. A value used to compute, filter or sort that is wholly closed to the asker **refuses the question at once** (C3 "Reading rights in two layers"; C12 Closing, gap 2; C3 D-101 point 5: "filtering is reading"). The C3 test case 5 (clinic, receptionist refused) is the same case.
4. **The refusal is doubled.**
   - The agent reads with the receptionist's rights ∩ the workflow (D-83).
   - With **no workflow**, an agent never sees personal values at all (C12 D-180 point 1). A diagnosis is presumably personal (CONCEPT-20).
5. **The one exception: a computed property.** If a module or the organisation opened a computed property (for example "diabetes patients per period") to receptionists, a free question identical to it by fingerprint **is** that property. It is computed over all patients and answered with the scope "the whole organisation" (C3; C12 gap 1; D-202 point 4).
6. Nothing is recorded, because an answer is not testimony (§2 rule 4).

**Holes**

- **What the refusal says.** The text does not specify the wording of a layer-1 refusal (C6 D-198 point 2 lists only "not answered: too costly or closed in the middle of computing") or whether it names the closed property.
- **Whether a workflow was used.** The case does not say. I assumed either: both are refused.
- **Counting refused questions.** It is not stated whether a refused question still counts in "repeated questions" (C6 D-205 point 2).

---

#### 4. Insurance: a claims agent woken for K1 writes a note about the policy holder, then changes the holder's phone

**Result**

1. **The reaction records one task**, with the system as actor and the installer as approver (§2 path 3).
2. **C11 delivers only the task and a one-time token** (§2 Agents D-110; C7 D-175 point 3).
3. **The agent reads its subject (K1) through "my task"** (C6 D-200 point 4; D-201 point 5).
4. **It reads by its workflow alone** (C12 D-180 point 2). The holder, and any personal property such as the phone, must be named in `may_see`.
5. **Every action names the task.** C4 stage 3 checks:
   - the task is alive;
   - the kind of action is in `may_do`;
   - the limits;
   - **only the subject of the task**, which is on by default in a woken task. This rule covers "an existing entity whose facts the action changes" (C4 D-94 point 5, D-95; fmt agent workflow).
6. **The note:**
   - If the kind **creates a note entity that refers to** the holder, the created entity is excepted. The holder is referred to, not changed, so it only has to be "there for the agent" (C6 D-201 point 4). The note is **recorded directly**, under the installer's advance approval (C10 D-167 point 3).
   - If the note is a fact **on** the holder, it is rejected like the phone (next point).
7. **The phone change** changes facts of the holder, who is not K1 and not a group key. Unless that kind carries `beyond_subject`, it is **rejected at stage 3 with `outside_subject`**. Checking stops and nothing about constraints leaks (C4 D-93 point 1).
8. **The rejection reaches people.** It comes back as an MCP tool error (C6 D-196 point 4). A rejection record is kept and is visible to the responsible person (C6 D-201 point 7).
9. **Each action has its own outcome**: the note stays recorded even though the phone change was rejected (C4 D-93 point 4).
10. **The summary at the end of the task** is computed from the recorded actions (C2/10 point 7).

**Holes**

- **The "note about".** Whether it is a new entity or a fact on the holder depends on the kind of action, which the case does not give. I gave both outcomes.
- **Referring versus changing.** "Touch" (D-201) and "changes facts of" (D-94 point 5) differ. I read a reference as a touch that must be seen, but not as a change.

---

#### 5. HR: Sari's agent proposes a bonus for an employee closed to Sari, and for an identifier that does not exist

**Result**

1. **Sari's allowing opened one chat task.** Authority is Sari's rights ∩ the workflow (C7 D-175 point 1; D-83).
2. **The agent cannot find the employee.** Reading or searching for the closed employee gives the same 404 or MCP result as a nonexistent one (C6 D-198 point 2; C12 D-183).
3. **If it sends the employee's identifier anyway**, C4 asks C12 for its verdict. An agent's action may touch only entities there for the agent, **"in a proposal as in a direct action"**. It is rejected as **"the entity is not there", reason `not_there`, the same answer as for an identifier that does not exist** (C6 D-201 point 4; C4 D-95 point 9; fmt agent workflow, refusals).
4. **Fences stop checking**, so no constraint reasons are added that could tell the two cases apart (C4 D-93 point 1).
5. **The record and the answer differ.** The rejection record keeps the real identifier, but every reading of it is filtered: the entity shows as "closed to you" (C4 D-98 point 4).
6. **Guessing is throttled** by the limit on attempts rejected again and again (C6 D-199).
7. **A further guard for an approved proposal:** the confirmation page refuses it if any part is closed to the approver (C7 gap 3).

**Holes**

- **The nonexistent identifier may get a different answer.** The specification never states how a nonexistent identifier is rejected for an agent.
  - Read literally, a reference to no entity breaks VALUE-16 at **stage 4**, which gathers reasons and goes on to constraints.
  - The closed entity is rejected at **stage 3**, which stops.
  - Reported as different reasons and stages, the two would be distinguishable. Only fmt's wording implies both get `not_there`; I assumed that.
- **The call may not convert.** A call is turned into facts at stage 1 "with the state at this place" (C4 D-93). The text is silent on what happens when a named entity does not exist.
- **A person writing directly is not covered.** "Act only on what you may see" covers agents only. Sari writing directly through her own app gets no such rule, and her rejection would differ ("closed to you" against VALUE-16).

---

#### 6. Trading: a new version removes a property an outside application reads

**Result**

1. **Freezing refuses it at stage 2.** Addresses never disappear (CHANGE-6), and freezing refuses the draft, naming the address (C10 D-165, stage 2 and its case 3; draft removals "refused at freezing", D-164 point 4).
2. **So the door and its field stay** while the module is installed, with the same name and meaning (C6 D-195 point 3; CHANGE-7). The outside application is unaffected.
3. **The owner's legitimate routes** are:
   - mark the property deprecated, naming its replacement. It is still served (CHANGE-8, CHANGE-9; C6 D-195 table);
   - change its meaning only at a new address (C6 D-195, case 3).
4. **Removing the whole module** is refused while recorded facts use it (CHANGE-17; C10 D-167 point 1). The organisation sees nothing change until it installs (CHANGE-15).

**Holes**

- **Packages frozen at another home.** Such a package gets only three integrity checks locally (C10 D-165 point 3; D-163). Stage 2 is not re-run, so a non-conforming home's removal would not be caught here. Q-27 (authenticity) is still open.
- **Readers are not listed before installing.** The report names deprecated or stricter doors with "the actors who **wrote** through it recently" (C6 D-195; C10 D-167). Readers of a deprecated field are not listed, and the doors keep no record of readers (C6 D-194 point 4).
- **A module with no facts.** If no recorded facts use it, CHANGE-17 does not protect it, and removing it removes its doors with no warning to readers.

---

#### 7. Finance: an auditor (not an administrator) opens the "corrections" door; some corrections are of salaries

I read "the system's door for corrections" as the reading door "corrections" (C6 D-205 point 1). It is not a door for making corrections; those are ordinary actions.

**Result**

1. **No right is stated for this door.** Unlike pinning, which is for administrators only (D-198 point 7), so the auditor may open it.
2. **The door returns corrections and retractions** grouped by concept and property, counted per period, opened page by page, with their reasons (FACT-21). **Every one is filtered by C12 as the facts inside it** (C6 D-205 point 1).
3. **Rights are judged now**, by the read rules installed now, whatever period is asked about (C12 D-182 point 1; gap 3).
4. **Salary values are "closed to you"**, never empty or 0 (C12 D-183). The actor is shown only if the actor's entity is there for the auditor (C12 D-183, provenance).
5. **Salary is personal**, so a value released would be logged in the record of releases (C12 D-179). Here nothing is released.

**Holes**

- **The salary group and its count.** The text is silent on whether the "salary" group appears with a count. Counts "range over what is there for the asker" (D-183), but the employee entity may be there while the value is closed. A count would show how many salary corrections exist.
- **The reason text.** The required FACT-21 reason is free text with no read rule. It may hold the amount. No text says how C12 filters it.
- **Who may use the door.** No right to use it is stated. I assumed anyone, with filtering.

---

#### 8. School: an administrator asks the Studio's agent to raise a limit of the Studio's own workflow

**Result**

1. **The agent works with the administrator's rights ∩ the Studio workflow.** That workflow's `may_do` names draft operations (C6 D-204 point 1; D-200).
2. **A workflow's limit is a setting, a fact** (C2/10 point 3; C2/06). Changing it means the kind "change a setting".
3. **The agent has no tool for it.** "Changing its own workflow's settings" is never in an agent's list (C6 D-200 point 1).
4. **If it tries through "call a kind of action"**, **C4 rejects it at stage 3**, because an agent never changes the settings of the workflow it runs (C2/10 fence 3; C4 D-93 stage 3, D-95 case 5). A rejection record is kept and the agent gets a tool error.
5. **It cannot use the card instead.** Drafting its own workflow's card is refused by C10 (C6 D-205 point 3; C10 gap 2).
6. **The administrator can do it themselves**, as a person, with "change a setting":
   - a reason is required (C2/06 point 5);
   - the constraint on who may change the setting judges it (C2/06 point 2);
   - no approver is needed if they may change it alone (C2/06 point 4).
   
   A raised limit applies at once, including to the open task, because limits are read at the frame (C4 D-95 case 6).

**Holes**

- **Whether the agent may *propose* the change.** The fence says "changing". An approved proposal skips only the life and limits of its task (C4 D-95 point 7), so the fence would apparently still reject it at approval. The text is silent on whether the proposal itself is refused when it is recorded.
- **What "a limit" means.** The case does not say whether it is a limit value (a setting) or the kind of limit (the card). I covered both.

---

#### 9. Migration: 350,000 customers by CSV; names in another Unicode form; one repeated message number

**Result**

1. **Migration is a procedure, not a component** (§2 D-29). The text gives two routes, and both reach the write gate:
   - **(a)** CSV through an incoming mapping, each row one message, fields named by the header (C6 D-197 point 6, case 7). The old system is the sender and actor, under the installer's advance approval.
   - **(b)** "Submit several" with "continue" through the general door, by a person holding "may add facts directly" (C6 D-196 point 5, case 2).
2. **Volume:**
   - 350,000 rows are above the rate limits and probably above 10 MB per request or message. **The operator raises the client's limits for a while** (C6 D-199 point 3, case 2).
   - Rows go in valid-time order (§2 D-29). Recorded times come from the gate, so everything is recorded on the import date and the old recorded time is only a property.
   - Bulk mode serves projections (C3).
   - Modules with reactions are installed after the import (§2 D-29).
3. **Unicode:** every incoming text is put into NFC at every door, so "José" in another form becomes equal to the stored "José". `find` / `find_or_create` and search then match the existing customer (C6 D-197 point 6, case 6). The raw message, if kept, stays as received.
4. **The repeated number** (key = sender plus number, D-97):
   - **Same content:** the first result comes back and nothing is recorded twice (rule b).
   - **Other content:** **an error at the door, not recorded**, "visible, so nothing is lost in silence" (rule c; C6 D-196 point 3).
   - Other rows go on, because outcomes are per action (C4 D-93 point 4).
5. **Rejections:** rows the gate rejects are answered "received" and appear on the responsible person's "my list" (route a), or in the per-action answer list (route b).

**Holes**

- **Which route.** Two routes are given and neither is chosen for CSV. C6 D-194 point 5 says migration "comes in through the general door". §2 D-29 and C6 D-197 point 6 say incoming mappings.
- **CSV as one request.** It is not defined whether a CSV file is one request or many, how the 10 MB limits apply to it, whether "stop/continue" exists for it, or how one row refused at the door is reported to the sender among 349,999 others.
- **The meaning of "visible" (rule c)** for a message from outside is not stated.
- **Restated names may be rejected.** A row that restates the name of a customer already found is rejected by FACT-14 unless the mapping marks the name `when_new` (as conformance 22 shows). The text does not warn migration authors of this.
- **Imports alongside real writing.** Whether imports and real writing run together is an unmeasured hypothesis (§2 D-29, D-117, D-155).

---

#### Every hole found

1. **§2 D-27 and C2/08 contradict C6 D-197 point 5:** the reason goes back to the sender, against "200 received".
2. **No number grammar** for incoming text ("a text written as one").
3. **The unit is unclear** when the scale change cannot apply.
4. **A rejected incoming message cannot be replayed** after the mapping is fixed (the key is fixed).
5. **`keep_raw` on a rejected action** is not covered.
6. **No guard stops a sender of a shared mapping from touching another sender's entities.** The C6 case 3 test is passed without checking it.
7. **The Supplier party versus the outside system entity** is unclear.
8. **The key between organisations** is stated two ways: the decision fact (D-22, D-28) against sender plus number (D-197).
9. **The wording of a layer-1 refusal** of a free question is unspecified.
10. **Refused free questions and "repeated questions":** whether they are counted is not stated.
11. **"Touch" (D-201) against "changes facts of" (D-94 point 5)** for the subject and visibility rules.
12. **A nonexistent identifier** may be rejected as VALUE-16 at stage 4 (gathering) while a closed one gets `not_there` at stage 3 (stopping). The answers can differ, and only fmt implies they are the same.
13. **A call naming a nonexistent entity** at stage 1 is not covered.
14. **"Act only on what you may see" covers agents only.** A person writing gets a distinguishable answer.
15. **A package frozen at another home** gets no local stage-2 (CHANGE-6) check.
16. **The report before installing lists writers only**, never readers of a deprecated or removed door.
17. **A module with no facts** can be removed together with its doors, with no warning to readers.
18. **The "corrections" door** does not say whether groups or counts of closed properties are shown.
19. **Free-text reasons (FACT-21)** have no read rule and no stated filtering.
20. **No right is stated** for using the "corrections" door.
21. **Whether an agent may *propose* a change** to its own workflow's settings is not stated.
22. **Two migration routes** are given (general door against mapping) and neither is chosen for CSV.
23. **CSV is not defined as requests or messages:** its size limits, stop/continue, and per-row door errors are not reported to the sender.
24. **The meaning of "visible" for a key reused with other content** in a message from outside is not stated.
25. **Restating a found customer's name in a migration hits FACT-14** unless it is marked `when_new`. No guidance is given.
26. **Imports alongside real writing** remain an unmeasured hypothesis.

## The notes sorted

| # | Note | Sort | Done |
|---|---|---|---|
| 1 | §2 and mappings say the reason goes back to the sender; C6 says "received" | Stale | §2 fixed |
| 2 | No writing of a number in a text | Unclear | The format, rule 3 |
| 3 | The unit when the change fails | Unclear | The format, rule 8 |
| 4 | A rejected message cannot be replayed | Hole | Point 2 |
| 5 | `keep_raw` on a rejected action | Hole | Point 2 |
| 6 | No guard on one sender touching another's entities | Hole | Point 3 |
| 7 | The party and the outside system's entity | Hole | Point 3 |
| 8 | The key between organisations stated two ways | Unclear | Mappings fixed |
| 9 | The wording of a refusal at layer 1 | Hole | Point 6 |
| 10 | Refused questions in "repeated questions" | Hole | Point 6 |
| 11 | "Touch" against "change" | Unclear | The format, workflow rule 5 |
| 12 | A missing and a closed entity refused at different stages | Hole | Point 1 |
| 13 | A call naming no entity | Unclear | C4, with point 1 |
| 14 | A person writing can tell "not there" from "closed" | Stated openly | Point 7 |
| 15 | A package frozen at another home | Elsewhere | C10, Q-27 |
| 16 | Readers of a door not listed before installing | Already stated | The doors keep no record of readers (D-194) |
| 17 | A module with no facts removed with its doors | Already stated | CHANGE-17 |
| 18 | Counts of closed corrections | Hole | Point 4 |
| 19 | Free-text reasons not filtered | Hole | Point 4 |
| 20 | Who may open "corrections" | Hole | Point 4 |
| 21 | An agent proposing its own settings | Hole | Point 5 |
| 22 | Two ways of migration | Unclear | C6, concept and boundaries, point 5 |
| 23 | CSV as requests or messages | Hole | Point 6 |
| 24 | "Visible" for a key used again from outside | Hole | Point 6 |
| 25 | A name given again hits FACT-14 | The trace mistaken | A replacement with the same value is accepted (the format, from a call to facts, rule 2) |
| 26 | Imports beside real writing | Already stated | To be measured (D-29, D-155) |
