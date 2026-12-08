# Blind paper test of presentation

*Run 8 Dec 2026, at the closing of presentation (step P4). Cited by [C13](../spec/3-components/c13-presentation/README.md#discussion-plan) (D-289 – D-291).*

## Method

- **Twelve cases**, one or two per part of presentation, their expected results written before the run, approved by Fareza, and kept hidden from the test.
- **A fresh agent**, run in a folder outside this repository holding only a copy of `spec/` — the tables of cases of C13 removed — and the standard's normative text (`00-principles.md`, `01-glossary.md`, `rules.md`, `form/`, `content/`, `appendix/`); no log, no expected results.
- It returned a trace per case and **38 notes**, sorted below.

## The expected results

| # | Domain | Expected | Traced |
|---|---|---|---|
| 1 | Clinic | A form with first value "today"; "check only" marks the field date of birth with its reason; all by keyboard | ✓ — refused only where the clinic's module has a constraint, as the text says |
| 2 | Insurance | One passkey on identity's page, 40 items and totals; 40 approvals recorded apart; from a phone; an agent cannot | ✓ |
| 3 | Retail | Relative time shown as *T*, the band "as we knew it"; the commentary a field of prose of the issue; the signal "the numbers have changed since this text was written" | ✓ |
| 4 | Rental | Installation refused naming the part; three ways out; the report names the views and preferences pointing to nothing | ✗ **The premise is impossible**: an address never disappears (CHANGE-6, ADDRESS-8), so the version is refused at its home's freeze gate. **The test was right**; the expectation and C13's case rested on a wrong premise — corrected (D-291) |
| 5 | Retail | The generated base shows a section "points" by itself; its name from the model's address, stable | ✓ |
| 6 | Clinic | Identity number and telephone never columns, only in the detail | ✓ — *found:* no column then tells persons apart (D-289) |
| 7 | Insurance | The reader the recipient; the clause opened to holders or refused naming it; citation from the trace's path, at *R*, frozen; the file fingerprinted, the legal copy | ✓ |
| 8 | Insurance | The association's copy under its name, with source and fingerprint; new versions; rules pointing to a changed clause confirmed by a person; a translation alone starts no review | ✓ |
| 9 | Trade | A document entity; each fact points to a page or an area; a person approves; the text personal | ✓ — *found:* the file is attached to another action than the one pointing (D-290) |
| 10 | Insurance | The letters' content destroyed, fingerprints kept; tax invoices held; recipients from the record of releases | ✓ |
| 11 | Insurance | Read as the agent's session, parts locked; the card only a link to the confirmation page; personal values in the record of releases | ✓ |
| 12 | Any | The person's preference over the organisation's; the locked colour where contrast fails, the holder told (WCAG AA); large text follows to the phone, closed to administrators | ✓ |

**Eleven as expected; one premise wrong.** Case 4 assumed that a new version can remove a property; the standard forbids it, and the test found it.

## The cases, as given

1. **Clinic.** A receptionist registers a new patient in the web shell, using only the keyboard, and types a date of birth in the future.
2. **Insurance.** A claims handler approves 40 claims at once, from the browser of a phone. Afterwards, an agent tries to do the same for another batch.
3. **Retail.** A manager issues the monthly sales report "as of the end of last month", writing a commentary. A week later a sale of last month is corrected.
4. **Rental.** An organisation installs a new version of a community logic module that removes a property which a community view module, installed in the same organisation, points to.
5. **Retail.** A loyalty module adds the property "points" to the concept Customer of another module. No view module of either is installed.
6. **Clinic.** A nurse opens the list of patients that no view module defines. Patients have an identity number and a telephone number, both marked personal.
7. **Insurance.** A letter refusing a claim is issued to the policy holder. The rule that refused points to clause 4.2 of the insurer's own, private policy wording.
8. **Insurance.** The regulator, which does not use the system, publishes a new version of a circular that changes a limit. An association keeps the circular's text for its members; two insurers' modules point to its clauses. Later the English translation alone is corrected.
9. **Trade.** A supplier's invoice arrives as a scan. An agent reads it and proposes five facts for a person to approve.
10. **Insurance.** A former customer asks to be erased. Three letters were issued to them, and their tax invoices must by law be kept ten years.
11. **Insurance.** A person, working with an agent in a chat host that supports MCP Apps, opens the list of claims, then the card "approve" for one claim.
12. **Any.** A team lead pins the column "due" for the team, and one member hides it for themselves. The organisation sets a yellow accent colour that does not read well on the light theme. A member of staff with weak sight uses large text, then moves from a laptop to a phone.

## The trace, as returned

Abbreviations: **C13/xx** = `system/spec/3-components/c13-presentation/xx-*.md`; **MTF** = `c2-model-store/12-module-text-format.md`; **§1, §2, §4, §6** = `system/spec/1-scope.md`, `2-architecture.md`, `4-cross-cutting.md`, `6-implementation.md`. Standard rule IDs as in `standard/rules.md`.

---

### 1. Clinic — a receptionist registers a patient by keyboard, typing a future date of birth

**Result**

1. The receptionist opens the form through the navigation: the application's list of views per role, or else the generated base (C13/05 D-269 #1; C13/04 D-266 #6). The page arrives by path 7 "show a page": C6 → C7 (reader recognised) → C13 chooses the view → C12/C3 as the reader → C13 composes the page description → C14 renders (§2 Main paths, path 7; C13/01 D-252).
2. The form is either a view of pattern `form` (MTF "The view", example `register_patient`) or the generated form: the kind of action's `given` parts in written order, help from the card's definition (C13/04 D-266 #4). A view cannot add a field (C13/02 D-254; check `view.7`). First values come only from the closed list of sources, for example `first_visit` = `relative_time` "today", resolved by the door in the organisation's time zone. They are only a proposal (C13/02 D-255).
3. Keyboard: every action can be reached by the keyboard, and the focus order follows the view's order. The shortcuts are set by the prototype (C13/10 D-282 #8; §6 list). The date is typed into the shell's date input (D-282 #2). WCAG 2.2 AA (D-283).
4. While she types, the shell calls the write gate's door "check only". It runs the same stages, records nothing, and promises nothing (C4 "check only", point 5; C13/08 D-279 #3). The official shell is a person's own application from birth, so it may call that door (D-279 #2; C7 D-173 level 2).
5. Whether the future date is refused depends **only on the clinic's logic module**. A view holds no checks of an entry (C13/02 D-253). If the module has a constraint such as `this.date_of_birth ≤ T`, it fails. A rule cannot read "today", only *T*, which here is the valid time the constraint is read at (standard `form/06` §2.7, §2.12). The refusal names the constraint, its module version, the entity, the valid time and its message (`form/06` §2.12). It also names **the part at fault** (the property `date_of_birth`), and the form marks that field (C13/08 D-279 #1; §4 D-224 point 1). The message is in the reader's language, or in a language it has with that language marked (§4 D-225).
6. On sending: path 1. A rejection leaves a rejection record, which is not a fact (`form/06` §2.13). If accepted, the action is recorded and the shell shows "sending, then the confirmation" (C13/02 D-254 Form row). If the module has no such constraint, the future date is accepted and recorded. FACT-16 only concerns valid time, and no value type checks plausibility.

**Holes**
- The text never says the clinic module holds a "not in the future" constraint, so the outcome is undetermined. A constraint can only compare with *T* (the valid time), not with "today". Assumed: it is refused only if such a constraint exists.
- "Sending, then the confirmation" (C13/02 Form row) is not defined: is it a confirmation of will on identity's page, or an acknowledgement? Registering is not in C7's level-1 list, so I assumed an acknowledgement.
- The shortcuts and the details of keyboard interaction are deferred to the prototype (§6). The rate limit of "check only" while typing is a number set at implementation.

---

### 2. Insurance — 40 claims approved at once from a phone; then an agent tries

**Result**

1. A list (for example `claims_to_approve`, MTF) offers an action per row and **an action on several rows at once** (`many_actions`) (C13/02 D-254 List; MTF "The view" regions). The list is usable in a phone's browser (C13/10 D-283).
2. The approvals go to **identity's confirmation page**, never inside the shell (C7 D-173; §2 Agents). **One confirmation of will for the list**: the page shows every item with its main values and the totals. The fingerprint covers the whole list, and the person confirms with a passkey on the phone (C13/08 D-280; C7 D-173 points 2–4). The page also shows "does the condition still hold" and "would be rejected now" (C7 D-173 point 4).
3. **Each approval is recorded apart**, each referring to the same confirmation (D-280; C4 "Widened by C13"). Each approved proposal is recorded exactly as proposed, with all its constraints checked then. One rejected action tells the proposer and the approver (§2 path 4; §2 Approval D-21). The outcome is per action (C4 D-93 point 4).
4. The agent: **an approval is never accepted through an agent's door** (§2 Agents D-26; D-280 "never through an agent's door"). Approvals are never in an agent's list of tools (C6 MCP tools, point 1). If it calls one anyway, the write gate rejects it with `approval_through_agent_door`, retry `person_needed` (§4 catalogue). The agent may record **proposals** and hand the person a link (C7 D-173 point 1). Advance approvals with limits stay available (D-280; D-21).

**Holes**
- "Approve a claim" is either a D-21 approval of a proposal (confirmation page) or an ordinary kind of action, `claims/approve`, shown as a plain row action in the MTF list example and sent by path 1 with no confirmation of will. The texts use both. I assumed D-21 approvals, as D-280 and C13/01 case 4 do.
- The most items per confirmation is a number set at implementation (§6), so it is unknown whether 40 fits.
- `many_actions` has no example, and nothing says how it leads to one list confirmation.
- "Never through an agent's door" (D-280) against D-173 point 1, where the client that asks, an agent included, hands over the link. It is unclear whether an agent may assemble a list and hand the person one link. Assumed: yes. The agent can never confirm.
- D-280 is silent on the remaining approvals when one of the 40 is rejected at recording. Assumed: the others stand (per action, C4).

---

### 3. Retail — a monthly report "as of the end of last month", with commentary; a sale corrected a week later

**Result**

1. A view of pattern `document`, with sections, slots, and a field of prose `{"prose": name}` (C13/02 D-254; MTF). The parameter "end of last month" is a **relative time** from the closed list, resolved by the door in the organisation's time zone and shown as the page's *T* (C13/02 D-255).
2. A **preview** by path 7, as the manager (C13/07 D-272 #4).
3. The **action "issue"** (base module Documents) is recorded by C4. It holds the view and its version, the parameters, (*T*, *R*), the fields of prose by name (formatted text, D-259), no recipient, and the language (C13/07 D-272 #1; §2 path 8 step 1).
4. The content is computed at the position of the decision as a frozen rule, never cut. It is released by C12 **as the issuer**, since there is no recipient (D-273; §2 path 8 step 2). A part closed means it is not issued.
5. C13 renders the file, with the logo and citations frozen, and computes its fingerprint. **A fact of result attaches the file: the legal copy** (D-272 #2, #7; D-270 #9; §2 path 8 steps 3–4). There is no record of releases, since no outside recipient (D-272 #6).
6. A week later a sale of last month is corrected (a fact with a new *R*). The issued file does not change. Producing it again from the action's parts gives the same content, because *R* is recorded (D-272 #3; §2 Presentation D-249).
7. The locked signal **"the numbers have changed since this text was written"** is computed, never recorded. It compares the values of the prose's section at the *R* the prose was recorded with those of now, and they now differ (C13/06 D-270 #7; §2 locked signals). The "issue" form is a plain action, not a confirmation of will (C7 level-1 list).

**Holes**
- The exact instant of "the end of last month" is not defined (half-open ranges, standard `form/06` §2.7), and the names of the closed list are not written out.
- Fields of prose are named by each view, yet they are parts of one fixed kind of action in a base module. `action_kind.3` requires given parts to be properties that apply. How view-named fields become parts is not written.
- Where the stale-text signal appears for an issued document is not said. The file is frozen, so the signal cannot be in it. Assumed: on pages that show the document or its prose.
- There is no rule for correcting or re-issuing an issued report (a superseding issue). Only "signed copy of" exists, and that is for evidence (D-274 #6).
- Whether the commentary property is marked personal is not stated. The Studio asks per formatted property (D-259), but "issue" is a base module's kind.

---

### 4. Rental — a new version of a community logic module removes a property a community view module points to

**Result**

1. **The version cannot be frozen at its home.** Addresses never disappear (CHANGE-6, ADDRESS-8; `form/07` §2.2, "there is no kind delete"). The freeze gate refuses it at stage 2, naming the address (C10 Freezing, stage 2; C10 test case 3). A draft may remove a card, but freezing refuses it (C10 draft operations point 4). So no such version reaches the organisation. The owner can only **deprecate** the property (CHANGE-8 – CHANGE-10).
2. If it is deprecated, the property still exists. The view's installation checks (`view.3` "exists in the set and applies", `view.4`) and its `shows` examples pass (C13/05 D-268; C10 stage 3). The view keeps showing it.
3. If it ever came to a break, for example a module leaving the set: at the application's freezing and installing (stage 3, per module set) the view's checks and `shows` run against the new set. **The break is refused, naming the view and the part**, with three ways out: update the view in the same change, remove it, or copy it (C13/05 D-269 #2; §2 Presentation, composition table). The behaviour-change report names the views, the broken parts, the preferences that would point to nothing, and the changed clauses (D-269 #3). Orphaned preferences stay as facts and are shown as "no longer apply" (D-269 #4). A view module can always be removed (D-269 #5).

**Holes**
- C13 assumes a new version can break a view's path (C13/02 B3 risk; D-268 "Why"), but the standard forbids removing or redefining an address (CHANGE-6, CHANGE-7, CONCEPT-21). Within one module's own addresses, a break by a new version hardly arises.
- Nothing says what a view pointing to a **deprecated** property shows, or whether installing warns. Only deprecated door addresses are named (C10 "Doors becoming stricter").
- It is not said whether dropping an "applies to" statement counts as removing an address. If it is allowed, `view.3` fails and step 3 applies.
- "Bring the view up to date in the same change" is impossible for an organisation when the view module is the community's. Only its owner freezes it (ADDRESS-6; C10 drafts of another owner's module are only offers). So the organisation may only remove, copy, or wait. The text does not say this.

---

### 5. Retail — a loyalty module adds "points" to another module's Customer; no view module installed

**Result**

1. The loyalty module writes "points applies to Customer". Another party may do this, but the property **may not be required** (standard `form/04` §2.3, CONCEPT-7). It applies only where the loyalty module is installed.
2. With no view module, the **generated base** is used: computed, never stored (C13/04 D-266 #1). The Customer detail has the head, **one section per module that gives the concept properties**, so a section "points" appears by itself (D-266 #3, its own example). It also has related lists and the kinds of action on Customer, the loyalty module's included.
3. Whether "points" is a column of the generated Customer list is a heuristic (D-266 #8). It is never a column if it is marked personal (D-267).
4. The generated parts are named by model address. The "points" section is named by the loyalty module's address, and **all are published**, so any extension is stable (D-267).
5. Labels come from the cards, by language. A missing label shows in another language, marked (D-266 #5; C13/09 D-281 #6). The read gate decides: a closed value shows "closed to you" (D-266 #7).

**Holes**
- Whether a read rule of the Customer module "for its concept" covers a property added by another module (C2 read rules, point 2), or only the property owner's rule does (point 3, layer 1), is unclear. Assumed: "points" is shown only if some installed rule opens it.
- Whether "points" is a list column is a heuristic left to implementation (§6).

---

### 6. Clinic — a nurse opens the list of patients no view module defines; identity number and telephone marked personal

**Result**

1. The generated base gives the concept Patient a list (C13/04 D-266 #2). It is reached through the application's navigation, or the default navigation whose entries follow the meta view's read rules (D-266 #6).
2. Rows appear only if the concept is readable by the nurse (C2 read rules, point 6).
3. **A property marked personal is never a column of a generated list** (C13/04 D-267). The identity number and the telephone are therefore not columns. Which other columns show is a heuristic (D-266 #8).
4. Opening a row shows the **detail**, where personal properties may show (D-267). Personal properties are opened only by a read rule naming them, not by a rule for the concept (C2 read rules, point 2; D-25). If no rule names them, a locked "closed to you" shows (D-266 #7). Each personal value shown is written in the record of releases (C13/09 D-281 #8; C12 D-179).
5. An organisation wanting them as columns adds them by one view extension "add". A preference cannot do it, since preferences only hide, order and pin (D-267; §2 Presentation).

**Holes**
- The standard gives "name" as an example of a personal value (`form/04` §2.8). If the patient's name is marked personal, the generated list of persons has no identifying column, and nothing says what it then shows. The case marks only two properties, so I assumed the name is not personal.
- The column choice is a heuristic (§6).

---

### 7. Insurance — a letter refusing a claim, issued to the policy holder, citing clause 4.2 of the insurer's private policy wording

**Result**

1. A view of pattern `document` (MTF example `claim_refused_letter`). It holds a slot for the holder's name, the computed `claims/payable`, an item `cite` for it, and a field of prose.
2. "Issue" is recorded with **one recipient: the policy holder** (C13/07 D-272 #1; §2 path 8 step 1). The issuer's preview shows what the issuer may see, the rest locked (D-273).
3. The content is computed at the position of the decision and **read as the recipient** (D-273; C2 read rules, point 5 "a recipient is a reader").
4. The citation shows only the clauses of the rules **on the path of the trace** that decided the value. Their number and title are those of the module set at the computation's *R*, frozen in the file (C13/03 D-262 #3, #4; D-272 #7).
5. Clauses are read through the meta view. **Private modules are closed to outside parties by default** (C2 read rules, point 7; C13/03 D-260 #7). So clause 4.2 **must be opened to the recipient by a read rule**, for example the policy wording to its holders. **Otherwise the letter is not issued, and the issuer is told which part (the clause), never its value** (C13/07 D-273 consequence). The same applies to every slot: the holder's name is personal and must be named by a rule (C2 read rules, point 2).
6. If released: the file is rendered, fingerprinted, and attached by a fact of result (D-272 #2). The personal values leaving go into the record of releases (D-272 #6). The file is downloaded and sent by hand, since sending is outside v1 (D-272 #8). The language is the one the action names (D-281 #6).

**Holes**
- Path 8 records the decision first. When a part is closed, "not issued" is said, but **what is recorded** is not written (path 6 records `not_sent` / `closed`; path 8 has no result named).
- `cite` points only to a computed value (`view.14`; MTF item table). D-262 #3 says a constraint's refusal cites "the same way", but the item has no way to point to a constraint's refusal. Assumed: the refusal is a computed value.
- If the letter's language is not the wording's holding language, nothing says whether the "translation" signal is frozen into the file.

---

### 8. Insurance — a regulator's new circular; an association keeps its text; two insurers point to it; then only the English translation is corrected

**Result**

1. Text from outside is **copied by the association under its own name** as a whole text with `copy_of`: issuer, number, date, and the fingerprint of the original file (C13/03 D-263; MTF clause; `clause.7`). The original file is an attachment in the association's kernel, read through the read gate (D-265). Readers see "copied by X from …" (C13/06 D-270 #6). The text names its **language that holds** (`holds_in`, D-261; `clause.3`).
2. The system does not notice the regulator, which is outside. The association freezes a **new version** of its text module (D-260 #6; a text change is a new version, C13/03 C1 costs).
3. The insurers' modules use an **exact version** (ADDRESS-11, CHANGE-14). Nothing changes for them until each freezes a new version naming it (CHANGE-15; D-260 #6 "that is its review").
4. At that freezing, stage 6: **every rule pointing to a clause whose holding-language text or place changed is changed in the draft, or confirmed "still right" by a person** from a door used directly. An agent only proposes. The confirmation is kept in the freeze record: who, which clause version, when (C13/03 D-263; C10 stage 6; `clause_review.1`). Several are confirmed on one confirmation page (C13/08 D-279 #8). The new limit itself is **data, not text**. The insurer changes the setting or fact its rule reads (C13/03 D-258). Before installing, the behaviour-change report names the changed clauses and the rules pointing to them (D-262 #6; D-269 #3).
5. English translation corrected: the association freezes another version. **A translation change starts no review** (D-262 #5). The insurers still need new versions to take it (exact versions). English readers see "translation — the text that holds is in …". Before the fix, if the holding text had changed and the English had not, they saw "translation behind" (D-261; D-270 #6).

**Holes**
- Whether a changed limit in a clause keeps the clause's name (text changed, so a review) or is "a meaning changed at its root" (a new name, D-260 #5, ADDRESS-9) is not defined. With a new name the old pointers still point to the old clause and **no review triggers**.
- How "translation behind" is detected is not written. The clause form records no version that a translation follows, and nothing says whether the corrected English clears it.
- `copy_of` holds one fingerprint of "the original file". A separately corrected translation, perhaps another file, has no place.
- Assumed: the association notices the regulator's change by hand. The text is silent.

---

### 9. Trade — a scanned supplier invoice; an agent proposes five facts for a person to approve

**Result**

1. The file is uploaded. Until an action names it, it waits and is removed after 24 hours (§2 determinism table; D-196). Arrival by e-mail is later; in v1 an outside agent fetches, uploads, and proposes (§1 Documents).
2. A **document** entity in the base module Documents is recorded with its kind, owner, date, issuer, file, text and language (C13/07 D-274 #1). Its text is given by the agent or the uploader; there is no OCR (D-274 #4). **Text and file are always marked personal** (D-275; D-277).
3. The agent **proposes**. Each fact carries **a pointer**: one attachment of its action and one place, either a page or an area in fractions, or none, meaning the whole file. No text is copied into it (D-274 #2; D-275). The write gate checks that the file is an attachment of that action and checks the place's form (page ≥ 1, area 0–1). It never reads the content (C13/08 D-279 #7).
4. A person **approves as is**, on identity's confirmation page by passkey. With five proposals, one confirmation of a list may be used (D-280; C7 D-173). Or the person records corrected facts themselves, with the pointers kept (D-274 #3; §2 Approval D-21: recorded exactly as proposed).
5. Every fact shows "from: page N of invoice X". The viewer of files opens at that place (D-274 #3; C13/10 D-282 #4). Reading the file follows the read rules of the facts that refer to it (D-274 #5).

**Holes**
- The file was attached to the upload/document action, but the pointer must name "an attachment of its action", meaning the proposal's or the approved action's. Whether the file is attached again to each is not stated.
- The pointer becomes "an optional part of every fact", which is a change to the kernel's fact form. C1 carries no widening note, and the standard's fact has no such part.
- Text and file are always personal, and an agent with no workflow never reads personal values (C6 MCP tools; D-180). So it could read the scan only within a workflow whose "may see" names them. C13 does not say this.
- "Proposes five facts": proposals are of actions. Whether these are five proposals (a list confirmation) or one action with five facts is open. Both are possible.

---

### 10. Insurance — a former customer asks for erasure; three letters issued to them; tax invoices held ten years

**Result**

1. "Erase a person" is confirmed by a person present on identity's page; never by an agent (`redaction_not_present`) (§4 D-228; C7 D-173; §4 tests).
2. The page shows the person's own personal properties, and the entities referring to them **grouped by the property through which they refer**, chosen per group (§4 D-228 point 1).
3. **The three letters are within reach**, since their recipient is the person (C13/07 D-277; §4 D-228 point 1). If chosen, **the file's content is destroyed; its fingerprint and the frame stay** (D-276 #2; D-277). The document's text, being personal, is redacted (D-276 #1). Produced again, the letters show "redacted" (D-276 #3; §4 D-231 point 2). Their recipients are shown from the record of releases, and that record is **kept** (D-276 #5; §4 D-228 point 4).
4. **The tax invoices: a `hold`** (MTF "The hold for a duty of law"; D-276 #4). While `until` (for example the invoice date + 10 years) has not come, the write gate refuses redaction of those values (`held_by_law`). The page shows what is held, until when, and why. The held values are **left out of the action**, and the rest is erased (§4 D-228 point 2, D-245). If `until` cannot be computed, the values are held (MTF hold; §4 D-231). When the hold ends, a default reaction in System proposes the rest (§4 D-229 point 2).
5. The erasure also ends the person's login (C7; §4 inventory).

**Holes**
- A hold names a **concept and personal properties**. An issued tax invoice's file is an attachment, not a property value (D-34; §1 "the file itself is not a value"). D-277 calls the file "marked personal", but nothing says how a hold reaches it.
- A hold is "per kind of document" (D-276 #4), yet it is written per concept. On the concept Document, an `until` that cannot be computed for other kinds **holds them all** ("not computable means held").
- Whether the tax invoices are documents issued or kernel entities is not given. Both paths are traced above.

---

### 11. Insurance — through an agent in an MCP Apps chat host: the list of claims, then the card "approve"

**Result**

1. The request goes through C6 (MCP) and C7, which recognises the agent and the person. Path 7 (§2).
2. C13 composes **the same page description**. The shell's renderer goes with it inside the isolated frame (C13/01 D-252 point 3; C13/09 D-281 #2; C14).
3. **Content is read as the agent's session**: the person's rights ∩ the workflow, never the person alone (D-281 #3; C2 read rules, point 1). With no workflow there are **no personal values** (D-180; C6 MCP tools), so for example holders' names show "closed to you". This loss is stated openly (D-281 #3). Personal values shown are written in the record of releases, MCP Apps included (D-281 #8).
4. The card "approve" **holds only a link to identity's confirmation page** (D-281 #4). The person confirms there by passkey. That page is released with the person as reader (C7 D-173 point 3). The approval is recorded by the write gate with the person as actor (D-173 point 3).

**Holes**
- As in case 2: if "approve" is an ordinary kind of action, the agent might call it as a tool. Only a D-21 approval is barred from the agent's door.
- How a view is requested "through MCP Apps" is not described in C6. Its widening note only states the reading rule.

---

### 12. Any — team pin and personal hide; a yellow brand accent; large text from laptop to phone

**Result**

1. Preferences are facts in the base module "Presentation", recorded by the kinds of action hide, order, pin, and clear. They hold the owner, the part's address, and the operation, and go through the write gate (C13/06 D-270 #1, #2). Setting the organisation's preferences needs a right held in Permissions (D-270 #4).
2. The order of layers: the organisation's, then the person's over them. **A preference is a default**, so the member's hide wins for that member. To enforce, the organisation would need an extension or a read rule (D-270 #5; §2 Presentation). A person's preferences are readable only by them and their agents (D-270 #3).
3. Accent colour: a setting changed by "change a setting" (D-270 #8; D-79). The Studio warns when it is set. **Contrast is checked when rendering**: in the light mode where it fails, the locked colour is used, and the holder of the right is notified (D-270 #8). The thresholds are 4.5:1 for text and 3:1 for components (C13/10 D-283).
4. Large text is a preference of accessibility: **a fact marked personal, readable only by the person, open to redaction**. It **follows the person to every device**, and the shell applies it (C13/06 D-271; C14). Before sign-in on the phone, the browser's own setting holds (D-271).
5. On the phone: every page pattern is usable. The heavy editing components (graph of modules, editor of drafts, comparison of versions) are only read there (D-283).

**Holes**
- **No "team" level.** Owners are a person or the organisation (D-270 #2). §2 says "the organisation by a holder of a right for a team", which is ambiguous. The preference fact has no team scope. Assumed: an organisation-level preference for everyone.
- Nothing says what happens when a person's hide meets the organisation's pin, which are different operations on one part. Assumed: the person's wins.
- Which threshold (4.5:1 or 3:1) applies to an accent colour is not said. How the holder is "notified" is not said either, since the system sends no notices of its own (C7 D-173 point 5).
- The kinds of action list only hide, order, pin and clear. No kind is named for dark mode, density, or text size. D-271 mentions "high contrast", but §2's list of accessibility preferences does not include it.

---

### All holes found

1. **C1.** A future date of birth is refused only if the clinic module has a constraint, and a constraint can compare only with *T*, not "today". The text is silent on whether such a constraint exists.
2. **C1.** "Sending, then the confirmation" in the form pattern is undefined: confirmation of will, or an acknowledgement?
3. **C1.** Keyboard shortcuts and the rate limit of "check only" are deferred to implementation.
4. **C2/C11.** Is "approve a claim" a D-21 approval (confirmation page) or an ordinary kind of action (`claims/approve`, path 1)? The texts use both.
5. **C2.** The most items per list confirmation is a number set at implementation; 40 may not fit.
6. **C2.** `many_actions` has no example, and its link to one confirmation is not written.
7. **C2.** D-280 "never through an agent's door" against D-173, where an agent may hand a confirmation link: can an agent assemble a list for one confirmation?
8. **C2.** D-280 is silent on the rest of the list when one approved action is rejected.
9. **C3.** The exact instant of "end of last month", and the names of the relative-time list, are not written.
10. **C3.** How fields of prose named by each view become parts of the one base kind "issue" (`action_kind.3`) is not written.
11. **C3.** Where the stale-text signal shows for an issued document is not said.
12. **C3.** There is no rule for correcting or re-issuing an issued document.
13. **C3.** Whether the prose field is marked personal is not said.
14. **C4.** C13 assumes a new version can break a view's path, but the standard forbids removing or redefining addresses (CHANGE-6, CHANGE-7, ADDRESS-8). The case is refused at the home's freeze gate.
15. **C4.** Nothing says how a view treats a deprecated property, or whether installing warns.
16. **C4.** Whether dropping an "applies to" statement counts as removing an address is not said.
17. **C4.** The way out "update the view in the same change" is not open to an organisation using another owner's view module. Unstated.
18. **C5.** Whether a concept's read rule covers a property added by another module is unclear.
19. **C5/C6.** Generated list columns are a heuristic.
20. **C6.** If the name is personal, a generated list of persons has no identifying column. Unaddressed.
21. **C7.** Path 8 does not say what is recorded when an issue is refused because a part is closed.
22. **C7.** `cite` points only to a computed value, so a constraint's refusal cannot be cited, though D-262 #3 says it is.
23. **C7.** Whether the translation signal is frozen into the file of a document is not said.
24. **C8.** A changed limit: same clause with new text (review), or a new name (no review)? Undefined.
25. **C8.** How "translation behind" is detected, and cleared, is not written.
26. **C8.** `copy_of` has one fingerprint, so a separately corrected translation file has no place.
27. **C8.** Nothing notices a change by an outside issuer; it is left to people. Unstated.
28. **C9.** "An attachment of its action": the file belongs to the upload action, not to the proposal or approved action.
29. **C9.** The pointer as a part of every fact changes the kernel's fact form; C1 has no widening note.
30. **C9.** Text and file always personal against "no workflow, no personal values": the agent needs a workflow. Unstated.
31. **C9.** "Five facts": five proposals or one action? Open.
32. **C10.** A hold covers properties of a concept; an issued file is not a property value. How the hold reaches it is unstated.
33. **C10.** A hold "per kind of document" against holds per concept, where "not computable means held" may hold every other kind.
34. **C11.** How a view is requested through MCP Apps is not described in C6.
35. **C12.** There is no team level of preferences, and §2's "for a team" is ambiguous.
36. **C12.** A person's hide against the organisation's pin, as different operations, is not ruled.
37. **C12.** Which contrast threshold applies to the accent colour, and how the holder is "notified", are not said.
38. **C12.** No kind of action is named for accessibility preferences, and "high contrast" is in D-271 but not in §2's list.

## The notes sorted

| # | Note | Sort | Done |
|---|---|---|---|
| 1 | A future date refused only by a constraint, which compares with *T* | Already stated | The form judges nothing (B2) |
| 2 | "Sending, then the confirmation" undefined | Unclear | B2, the form: the result; a confirmation of will only for an approval |
| 3 | Keyboard shortcuts; the rate of "check only" | Implementation | §6 list |
| 4 | "Approve a claim": an approval of D-21 or an ordinary action | Unclear | D-280 made clear |
| 5 | The most items per list; 40 may not fit | Implementation | D-280: a longer list confirmed in parts |
| 6 | `many_actions` and one confirmation | Unclear | D-280 made clear: a list's action is ordinary |
| 7 | An agent and the link to one confirmation | Unclear | D-280: the agent gathers, the person confirms |
| 8 | One approval of a list refused | Hole | D-280: the others stay recorded |
| 9 | The instant of "end of last month"; the names of relative times | Hole | B3 and the format: names, start and end |
| 10 | Fields of prose as parts of the one kind "issue" | Unclear | D-272, point 1 |
| 11 | Where the stale-text signal shows for a document issued | Hole | D-270, point 7 |
| 12 | Correcting or issuing again | Hole | D-272, point 3: a new issue |
| 13 | Whether the commentary is personal | Unclear | D-273: through the document issued, personal |
| 14 | A new version cannot remove an address | **Wrong premise** | D-268, D-269 point 2, B3 corrected |
| 15 | A deprecated property in a view | Hole | D-268: still shown, advice |
| 16 | Dropping an "applies to" statement | Fault of the standard | Named in D-268; caught at installation by `view.3` |
| 17 | Bringing another owner's view up to date | Hole | D-269, point 2 |
| 18 | A concept's read rule and a property another module adds | Elsewhere | The read rules (C2), not presentation — Q-37 |
| 19 | Generated columns a heuristic | Implementation | §6 list |
| 20 | A generated list of persons with no column that tells them apart | Hole | **D-289, the title** |
| 21 | What is recorded when an issue is refused | Hole | D-273: a rejection record |
| 22 | A constraint's refusal and the item "citation" | Unclear | C5, point 5 |
| 23 | The translation's marks in the file issued | Hole | D-272, point 7 |
| 24 | A changed limit: the same clause or a new one | Unclear | C5, point 1 |
| 25 | How "translation behind" is found and cleared | Hole | C5, point 2 |
| 26 | One fingerprint, a corrected translation | Hole | C5, point 3 |
| 27 | Nothing watches an issuer outside | Stated openly | C5, point 4 |
| 28 | The scan attached to another action than the pointing one | Hole | **D-290, the pointer names the document** |
| 29 | The pointer and the kernel's fact form | Stale | C1, the parts of a fact |
| 30 | An agent reading a document's personal text | Unclear | D-274, point 3 |
| 31 | Five facts: one action or five proposals | Unclear | D-274, point 3: both |
| 32 | A hold reaching a file issued | Hole | G3, point 4; §4 |
| 33 | A hold per kind against "not computable means held" | Hole | G3, point 4 |
| 34 | A page asked for through MCP Apps | Stale | C6, widened |
| 35 | No team level of preferences | Unclear | D-270, point 4; §2: a role |
| 36 | A person's hide against the organisation's pin | Unclear | D-270, point 5 |
| 37 | The threshold for the accent; how the holder is told | Unclear | D-270, point 8 |
| 38 | No kind of action for accessibility; "high contrast" | Hole | D-271: a kind of action; the word removed |

**Two decisions by Fareza:** the title of an entity (D-289); a pointer names the document, not its file (D-290). **The rest decided by Claude** (D-291): text made clear, one premise corrected, stale texts fixed.
