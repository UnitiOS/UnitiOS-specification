# §4 — Cross-cutting

**Status: In discussion.** Started 5 Dec 2026, after all ten components closed (D-215). Topics that no one component owns and every component touches: security, refusals and errors, personal data, versions, observability, and performance targets. Its place in the order of work: D-91, after the components, before §5 and §6.

## Specification

What is decided here is below. What is already decided of these topics stays where it was decided — gathered under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts of the [discussion plan](#discussion-plan) take it up.

### Security

Root question: **who may attack what, and what does the system promise against each?** The standard leaves security out of its scope (`00-principles.md` §2); the choices are the system's.

#### The map of attackers

*(D-217)* Drawn first, so that the questions handed over by the components are checked against the whole, and a gap no component handed over is found.

| # | Attacker | After | Already guarded by | Still open, and its step |
|---|---|---|---|---|
| 1 | Someone outside, over the network, with no login | Getting in; flooding the system | Passkeys (D-174); limits on attempts (D-199); encrypted connections (D-153, D-209) | Who is told of an attack — step 4, [decided](#watching-attacks) (D-220) |
| 2 | A member of the organisation beyond their rights | Reading or writing what is not theirs | The write gate and the read gate | A rejection telling "not there" from "closed" (D-207) — step 5, [decided](#not-there-and-closed) (D-221): stated openly, with a Studio warning |
| 3 | An agent tricked into acting (prompt injection) | Using a person's rights | Workflows; a token per task; "may see" (D-175, D-200, D-212) | Nothing new; the risk of a key per workflow already stated openly (D-212) |
| 4 | A malicious module author, or a forged package | Smuggling rules in; sending data out | The fingerprint; the checks of a package (D-62, D-163); the address from a setting (D-81, D-210) | **The authenticity of a package** — step 2, [decided](#the-authenticity-of-module-packages) (D-218) |
| 5 | Those who run the servers | Reading raw data | No login in any organisation (D-176) | Raw access on a running machine — step 3, [decided](#backups-at-rest-and-raw-access) (D-219): stated openly, with two promises |
| 6 | A thief of a copy of a disk or a backup | Reading everything | The disk encrypted by the operating system (D-153); the vault encrypted by a key kept apart (D-178) | The encryption of backups at rest; the record of releases in the folder — step 3, [decided](#backups-at-rest-and-raw-access) (D-219) |
| 7 | Code of others inside the system itself — libraries | Getting in through a dependency | Nothing yet | All of it — step 6, [decided](#code-of-others--libraries) (D-222): five principles |

**A limit stated openly:** a person with a right to read who carries out what they may see cannot be stopped. For personal values the system only records it, in the record of releases (D-179).

#### The authenticity of module packages

*(D-218)* Root question: **how does a local store know that a version was frozen by its home, and not forged?** A fingerprint proves a package is whole, not who froze it (D-62). *Answers Q-27.*

1. **Signed by the home.** Every home has a signing key: Community OS signs the community modules; every organisation signs its private modules. **What is signed:** every frozen version with its freeze record, and the owner's statements "deprecated" and "withdrawn" — otherwise a forged "withdrawn" could block a module in use. **The signer is the home, not a person**: the freeze record already names who froze; the signature adds "this home froze it". *Not chosen:* asking the home online for each version — installing must not need the home (D-38, D-62); a warning only — warnings are ignored.
2. **The keys.** **The public key of Community OS comes with every installation. An organisation's public key is registered in Community OS with its account** (D-39), every organisation having one from its founding (D-176). **An organisation's private signing key lives in the vault** (D-177, D-178), and so moves with a relocation. **Replacing and revoking a key are announced by Community OS**; versions signed by a revoked key are checked again.
3. **The fourth check.** A package enters a local store after **four checks** — the three of D-62 and **the signature** — judged by the module lifecycle (D-163). *Changes "three checks" of D-62 and D-163, named openly.*
   - **A signature checked and wrong: always refused.** No way round it.
   - **A signature that cannot be checked yet** — the home's key not known, for an organisation with no connection: **brought in only by an explicit decision of a person who may install**, recorded, and **checked again when connected**; found false, the administrators are told, as for a version withdrawn (D-62, point 5). *Not chosen:* always refused until checked — an organisation without a connection could install nothing from outside.
   - **Two different versions with the same number, both signed validly by one home: both refused, the administrators told** — the home's key may have leaked.
4. **The weakest point, stated openly:** one key guards every community module. How it is kept is §5's.

**Tested on six cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | A community module from a mirror on GitHub, its read rules changed | ✓ The signature is wrong: refused |
| 2 | Between organisations | A package carried by hand to an organisation with no connection | ✓ In only by a recorded decision; checked again when connected |
| 3 | Own servers | An organisation on its own servers freezes its application | ✓ Signed by the organisation's own key |
| 4 | Relocation | An organisation moves from the cloud to its own servers | ✓ The key moves in the vault |
| 5 | A key leaked | The key of Community OS leaks | ✓ Replaced and revoked; versions under the old key checked again. The weakest point (point 4) |
| 6 | Blocking | A forged "withdrawn" is spread | ✓ The signature is wrong: ignored |

#### Backups at rest, and raw access

*(D-219)* Root question: **who can read an organisation's data outside the running system — in a backup, or on the machine itself?** **Kept:** the disk encrypted by the operating system, connections encrypted, backups copied continuously and kept at most 30 days (D-153, rows 4, 5, 8); the vault encrypted by a key of the installation kept apart (D-178); operators with no login in any organisation (D-176). **The hole:** the disk's encryption guards only a disk switched off or taken out; a backup that has reached its second place was promised no encryption.

1. **Backups encrypted by the system itself, before they leave the machine, with a key per organisation**, wrapped by the installation's key, as the vault is (D-178); in a relocation it is opened with the old installation's key and closed with the new. So the provider of the storage cannot read them, and the record of releases (D-179), in the organisation's folder, is guarded with them. The standby machine is not a backup: it is reached by encrypted connections and its disk encrypted, as the first (D-154).
2. **The installation's key is kept in two places apart**, an operator's procedure. **A key lost means backups lost**, stated openly; the folder and the standby still hold the truth.
3. **When an organisation is destroyed, its key is destroyed**: its backups are unreadable at once, before they expire. *Changes "after a set time its backups" of D-58's destruction, named openly.*
4. **Raw access on a running machine cannot be prevented**, stated openly: the system must hold the keys to compute, so whoever has root on it can read. Two promises: (a) **every procedure of an operator on an organisation's folder** — a recovery from a backup, for example — **is told to its administrators**; (b) the real protection is the organisation's right to **take its whole kernel to its own servers at any time** (D-41, D-58).

*Not chosen:* the encryption of the storage provider — reliance on an outside system, and the provider can still read; one key for the whole installation — no destruction per organisation; keys held by the organisation — they must still be in the server's memory to compute, so the protection would be false; heavy, not for v1.

**Tested on six cases** (5 Dec 2026):

| # | Case | Result |
|---|---|---|
| 1 | A copy of the backups is taken from the storage provider | ✓ Unreadable without the installation's key, kept apart |
| 2 | An organisation is destroyed | ✓ Its key destroyed; its backups unreadable at once |
| 3 | One copy of the installation's key is lost | ✓ The second copy. Both lost: backups lost, the truth still in the folder and the standby — stated openly |
| 4 | An operator recovers an organisation's folder from a backup after a failed disk | ✓ Its administrators are told |
| 5 | An organisation moves to its own servers | ✓ Its key opened with the old installation's key and closed with the new |
| 6 | A personal value is redacted | ✓ As before: backups keep the old value for at most 30 days (D-55); a key per organisation, not per person (D-42) |

#### Watching attacks

*(D-220)* Root question: **when the system is attacked, who learns of it, and who acts?** **Kept:** a failed passkey slowed, never locked; a false signature counted per address of origin; a sender never switched off automatically; a client rejected again and again held back for a while; every failure in the technical log, which holds no personal values (D-42, D-199); a refusal at the door is not testimony (D-194). **The holes:** no one was named to read the technical log or to be told; and no way existed to tell administrators — needed also by the promise of [raw access](#backups-at-rest-and-raw-access) (D-219, point 4a).

1. **Who is told of what — by who can act.**

| Sign | Told | Why |
|---|---|---|
| A flood of requests; a limit reached per address of origin | **The operator** | What is at risk is the machine, the operator's |
| A login's passkey failing again and again | **The organisation's administrators** | Someone may be trying to get in |
| False signatures at a sender's incoming address — Stripe's, say | **The administrators** | The secret may be wrong, or someone forging |
| A client rejected again and again — an agent, say | **The administrators** | An agent misbehaving, or someone guessing a hidden value |
| A module package with a wrong signature (D-218) | **The administrators** | Someone trying to bring in a forged module |
| An operator's procedure on the organisation's folder (D-219) | **The administrators** | The promise of raw access |

2. **Nothing is switched off automatically**: a person decides — revoking a key, replacing a secret (D-199).
3. **A summary recorded as a fact by the system.** When a threshold is reached, **the system records one summary**: what was attacked — a login, a sender, a client, a package — and how many times, in what span. **At most one summary per kind, per target, per hour**, so an attack that goes on cannot flood the kernel. **The address of origin is not in the summary**; it stays in the technical log, for the operator. **The thresholds are assumptions**, set with the starting numbers of the limits (D-199) and measured again in the load test; the operator changes them. *A widening of D-194, named openly:* a single refusal at the door stays no testimony; only the summary — the system's testimony of what it saw, as the clock's — is recorded.
4. **Who is told is content.** A kind of action "security summary" and **a default reaction telling the administrators through "e-mail a person"** (D-86) are in the base module System ([base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)); an organisation may change who is told. *Not chosen:* a notice outside the facts, shown and e-mailed by the mechanism — its recipients decided in code, and nothing left to trace.

**Tested on six cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Someone forges Stripe's webhooks | ✓ Counted per address of origin; Stripe's real messages still come in; one summary an hour to the administrators; nothing switched off |
| 2 | Agents | An agent guesses a hidden value by trying | ✓ Held back by the doors; a summary names the client; an administrator revokes it |
| 3 | Network | A flood from one address | ✓ The operator told; no summary in the organisation's kernel |
| 4 | Identity | Someone tries to log in as an administrator | ✓ Slowed; a summary names the login; its owner and the other administrators told |
| 5 | Operator | An operator recovers the folder from a backup | ✓ A summary recorded; the administrators told |
| 6 | Volume | An attack goes on for a week | ✓ At most one summary per kind, per target, per hour; the kernel not flooded |

#### "Not there" and "closed"

*(D-221)* Root question: **can a person learn that an entity exists when it is closed to them?** **Kept:** for an agent, an entity closed and one that does not exist are both "not there" (D-201, D-207); "only what it may see" binds agents only, since an outside system sees nothing (D-207).

1. **Three findings.**
   - **Guessing by identifier is all but impossible**: an entity's identifier is meaningless and unique in the whole world (FACT-5), random in the system ([C1 content](3-components/c1-kernel/03-content.md)).
   - **The real way to learn is "find or create" by a value** (D-96): a kind of action that finds an entity by a value — a national identity number, an e-mail — answers whether it was found or made. A clinic's receptionist finding "the patient with this number" learns that the person is a patient, which is health data in itself.
   - **That way cannot be closed cleanly**: counting a closed entity as not there would make a duplicate; refusing would itself tell that it exists. **Whoever may perform such a kind of action can learn whether the entity exists.**
2. **Stated openly**, with four guards: (1) random identifiers; (2) the limit on attempts rejected again and again (D-199); (3) the summaries of attacks to the administrators ([watching attacks](#watching-attacks), D-220); (4) **a Studio warning: a kind of action that finds by a property marked personal** (CONCEPT-20) — "this tells whoever may perform it whether the entity exists". *A widening of the Studio's warnings, named openly* ([base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)). Who may perform it is the module author's choice, made knowingly.

*Not chosen:* "only what it may see" for persons too — it closes only the way by identifier, already safe, leaves "find or create" open or makes duplicates, changes a closed write gate, and binds read rules to open to every writer; stated openly with no warning — a clinic's author may not see the leak.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Clinic | A receptionist's kind of action finds a patient by national identity number | ✓ The Studio warns the author, who decides who may perform it |
| 2 | Sales | A kind of action finds a customer by e-mail | ✓ The same warning; the author keeps it for sales staff, knowingly |
| 3 | Any | A member tries identifiers at random | ✓ Never found; held back by the limit; a summary to the administrators |
| 4 | Payments | Stripe's incoming mapping finds a payment by Stripe's number | ✓ No personal property: no warning; an outside system, as before |
| 5 | Agents | An agent's action names an entity closed to it | ✓ "Not there", as before (D-207) |

#### Code of others — libraries

*(D-222)* Root question: **code of others runs inside the system with all its power — how is it chosen and kept honest?** **Kept:** everything v1 is built from is open source under a permissive licence, and nothing rests on one small vendor (D-120); the stack of v1 in Rust (D-151). Decided at the level of principles; the tools are §5's.

| # | Principle | Meaning |
|---|---|---|
| 1 | **Few, each with its reason** | Every direct library is in **one list**, with its reason and who maintains it. Rust's standard library first; a new library only where writing it ourselves is clearly riskier or dearer |
| 2 | **Locked and copied** | Exact versions and their fingerprints locked; **their sources copied into our own repository**, so a build rests on no outside server and a new version that was tampered with cannot come in unseen |
| 3 | **Updated on purpose** | No automatic update; every update's changes looked at, and the whole conformance suite passed; the advisories of a database of vulnerabilities checked at every build |
| 4 | **No cryptography of our own** | Encryption and signatures from widely tested libraries — the one place where relying on others is the safer way |
| 5 | **The system's own releases signed** | An operator can check that the program installed is ours — the mirror of the [authenticity of module packages](#the-authenticity-of-module-packages) (D-218) |

**A limit stated openly:** a library cannot be shut in — code in one Rust process cannot cheaply be limited in its power. The defence is in **choosing and locking**, not in confining. *Not chosen:* only locking versions and checking advisories — a build would still rest on outside servers, and libraries could grow with no reason recorded.

**Tested on five cases** (5 Dec 2026):

| # | Case | Result |
|---|---|---|
| 1 | A new version of a library is tampered with | ✓ Not taken: versions locked, sources copied; an update is looked at first |
| 2 | The outside server of packages is down during a build | ✓ The build uses the copied sources |
| 3 | A vulnerability is announced in a cryptographic library | ✓ Found at the next build; updated on purpose, the conformance suite passed |
| 4 | An operator is handed a forged program | ✓ The release's signature does not match |
| 5 | A developer wants a small library for something easily written | ✓ Refused without a reason in the list (principle 1) |

#### Closing of part A

**Compared with the plan:** all six steps within the plan (D-217 – D-222). **Widenings and changes, named openly when decided:** libraries added to part A (D-217); "three checks" of a package become four (D-218, changes D-62, D-163); a destruction makes backups unreadable at once (D-219, changes D-58); a summary of attacks recorded as a fact (D-220, widens D-194); a new Studio warning (D-221). Nothing decided outside the plan. **The consistency check** found no text contradicting part A's decisions; what other components hand to §4 beyond security waits for its part — the receiver of a fault of the system, observability ([C3](3-components/c3-evaluator.md)). **Part A closed.**

### Refusals and errors

Root question: **when something does not succeed, what does whoever caused it learn, what is kept, and who else is told — the same way everywhere?**

#### The inventory, and one catalogue of codes

*(D-223)* **Ten families of outcomes that do not succeed**, gathered from the ten components:

| # | Family | For example | Kept in | Told |
|---|---|---|---|---|
| 1 | A refusal at the door — mechanism ([C6](3-components/c6-doors-in.md#concept-and-boundaries), [C7](3-components/c7-identity.md)) | Not recognised, a rate limit, a size, not readable; a request key used again with other content | The technical log only | The caller — HTTP 401, 429, 413, 400 |
| 2 | A rejection by the write gate ([C4](3-components/c4-write-gate.md#rejections-answers-and-doors)) | A constraint failed; a fact's form wrong; a fence | A rejection record | The writer, with every reason, filtered by the read gate |
| 3 | The gate's other answers ([C4](3-components/c4-write-gate.md#rejections-answers-and-doors)) | The first result for this key; not tried | Nothing new | The writer |
| 4 | A fault of the system ([C3](3-components/c3-evaluator.md), [C4](3-components/c4-write-gate.md#rejections-answers-and-doors)) | A frozen rule not finished; a kept value differing from computing again | Nothing | The writer: "a system error, send again"; **who else is told — part E, observability** |
| 5 | A reading that is not a value ([C3](3-components/c3-evaluator.md), [C12](3-components/c12-read-gate.md), [C6](3-components/c6-doors-in.md#reading-out)) | Not computable; closed to you; not answered; redacted | Nothing | The reader, per cell |
| 6 | A result of sending out ([C11](3-components/c11-doors-out.md#delivering-once)) | Failed; refused by the recipient; outcome unknown; not sent, with its reason; closed | A fact | The responsible person |
| 7 | A firing not carried out ([C5](3-components/c5-reactions-and-clock.md#gathering-and-waking-agents)) | Limit reached; paused | A fact | The responsible person, one line on their list |
| 8 | The module lifecycle ([C10](3-components/c10-module-lifecycle.md)) | Refused at freezing; a package refused at the door | The draft's findings; the technical log | The author or the installer |
| 9 | A warning — not a refusal | The Studio's warnings; the report before installing | Never recorded | The author or the installer |
| 10 | A summary of attacks ([watching attacks](#watching-attacks)) | Over a threshold | A fact | The administrators |

**Four findings:** (A) **codes scattered** — only the write gate had a closed list, published and versioned, and even that was never written out; the reasons of "not sent", "not carried out", freezing, and packages each named their own; (B) **"may I try again?" not the same everywhere** — clear only for a system error and a rate limit, an agent left to guess; (C) **the language of messages** not decided; (D) **who receives a fault of the system** — part E, as planned.

**One catalogue of codes for the whole system** — closed, published, and versioned with the system. Every outcome of every component that does not succeed names a code from it. **A reason from a module's constraint keeps its address, and one from the standard its rule ID** (D-98), each also carrying the mark of [trying again](#the-shape-of-the-catalogue-and-trying-again). *Changes D-98, named openly:* the gate's closed list becomes part of the system's catalogue. *Not chosen:* a catalogue per component — free, but a code could mean two things, with no one place to read.

#### The shape of the catalogue, and trying again

*(D-224)*

1. **Five columns:** the **code** — a fixed name; the names already in use kept, such as `not_there`, `closed`, `not_computable`, `no_address`; its **family** (above); its **component**; its **meaning**, in one sentence; and **may it be tried again**.
2. **Trying again — four values:**

| Value | Meaning | For example |
|---|---|---|
| `as_is` | Send again exactly as it was, with the same request key | A system error; an action not tried |
| `after_wait` | Send again after *N* seconds | A rate limit |
| `after_change` | The sender must change something first | A constraint failed; a wrong form; too large; a question too heavy |
| `person_needed` | Nothing the sender changes will help; a person must act | An approval missing; an agent's workflow limit; closed to you; outcome unknown |

3. **Every reason carries its own mark; an answer as a whole carries the heaviest**, in the order `as_is`, `after_wait`, `after_change`, `person_needed` — so an agent knows at once whether to try again alone or stop and hand it to a person.
4. **The full list of codes is written at the closing of part B**, from the inventory, reviewed by Fareza in the file, and tested in the blind paper test.

#### The language of messages

*(D-225)* Root question: **in which language does a reader learn why something did not succeed?** **Kept:** every label carries a language code, with at most one main label per language (CONCEPT-16, CONCEPT-17); a door's description and the mechanical explanation are in the reader's language (D-195, D-103) — where that language comes from was never decided. Three sources of text: the meaning of a code in the catalogue — the system's; the message of a module's constraint — its author's; a rule of the standard — named by its ID, the standard's text in English.

1. **The reader's language, in order:** **the person's own choice**, then **the organisation's language**, then **English**. The person's choice is a property of their entity, **marked personal** (CONCEPT-20), read by the system only to choose the language of what that person is shown; the organisation's language is a setting. Both in the base module System.
2. **A module's message not in that language:** a language it has is shown, **its language always marked** — never an empty message in silence.
3. **For an agent, the code is what counts**; the text follows the language of the person it acts for.
4. **The system's own texts** — the meanings of codes, the sentence shapes of explanations, the confirmation page: **the codes and their meanings stay the system's; their translations are content**, labels per language in the base module System. **v1 brings Indonesian and English**; a new language is added with no code. **A check at every build: every code of the catalogue has its text in Indonesian and English.** *Not chosen:* translations inside the program — a new language would wait for a release of the system.

## Open

No open question with an ID waits here.

*Answered:* Q-27, the authenticity of module packages — moved here from [§2](2-architecture.md#open) when this file was created (5 Dec 2026) — by D-218 ([Specification](#the-authenticity-of-module-packages)).

### Discussion plan

Agreed by Fareza on 5 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../CLAUDE.md) §8). The standard leaves software, storage, security, and access rights out of its scope (`00-principles.md` §2), so most choices here are the system's. **Security is added** to the topics first planned for this section, since five components handed their security questions here. Security and refusals first, since every other part touches them; performance targets last, since they are mostly decided already.

| Part | Main question | Taken from |
|---|---|---|
| **A. Security** | Who may attack what, and what does the system promise against each? *Its steps (D-217):* 1. the map of attackers — **decided (D-217)**; 2. the authenticity of module packages — **decided (D-218)**; 3. encryption at rest, backups, and raw access by those who run the servers — **decided (D-219)**; 4. watching attacks — failed passkeys and signatures, the technical log — **decided (D-220)**; 5. telling "not there" from "closed" — **decided (D-221)**; 6. **code of others — libraries**, at the level of principles, the tools in §5 — *a widening of the plan, named openly (D-217)* — **decided (D-222)**. **Closed (D-222)**; see [Specification](#security) | Q-27 — answered; the notes from [identity](3-components/c7-identity.md#closing), [the read gate](3-components/c12-read-gate.md#from-the-architecture-discussion), and [the doors in](3-components/c6-doors-in.md#closing) |
| **B. Refusals and errors** | One shape for every refusal and error, across components — what the caller is told, what is recorded, who is told. *Its steps (D-223):* 1. the inventory and one catalogue of codes — **decided (D-223)**; 2. the shape of the catalogue and trying again — **decided (D-224)**; 3. the language of messages — **decided (D-225)**; 4. the closing — the full list of codes, cases, and a consistency check. See [Specification](#refusals-and-errors) | — |
| **C. Personal data** | Erasure, the rights of the person the data is about, how long things are kept — beyond the seams of the kernel (D-42, D-55) | CONCEPT-20 |
| **D. Versions** | The versions of the system, of the module text format, and of the protocol between Unitis | — |
| **E. Observability** | The technical log, health measures, and who sees what | — |
| **F. Performance targets** | Mostly decided in the joint session on storage and speed ([§6](6-implementation.md#reference-loads)); gathered here and checked for gaps | — |
| **Closing** | A blind paper test and a consistency check | — |

**Boundary:** this section decides what crosses components; it does not reopen a component's decision unless a part names it openly as a change.

## Notes

### Duties already decided elsewhere

Gathered for part A when this file was created, so that its discussion starts from them. Not new decisions. The duties for parts B – F are gathered when each part starts.

| Duty | Decided | Where |
|---|---|---|
| Encryption at rest: the disk encrypted by the operating system, no product added; in transit: encrypted connections between machines and to backups; no encryption per person in v1 | D-42, D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 8 |
| Backups copied continuously to a second place, kept at most 30 days | D-153, D-55 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), rows 4 – 5 |
| Every action carries the fingerprint of the one before — a chain, checked on start and on export | D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 2 |
| No personal value in technical logs; no fingerprint over a plain personal value | D-42 | [C1 personal data](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), seam 2 |
| Operators have no login in any organisation; to read meaning, a login the organisation grants, short-lived, recorded as facts | D-176, D-178 | [C7](3-components/c7-identity.md#the-life-of-an-identity), point 7 |
| The vault backed up with the organisation's folder, encrypted by a key of the installation kept apart; tokens kept only as fingerprints; the signing keys of the authorisation server in the vault | D-178 | [C7 closing](3-components/c7-identity.md#closing) |
| A package from any source enters a local store after three checks; its fingerprint proves it whole — *D-218:* four, with the signature | D-24, D-62, D-163 | [C10](3-components/c10-module-lifecycle.md), [the graph's shape](3-components/c2-model-store/02-shape.md) |
| A failed passkey slowed, never locked; a false signature counted per address of origin; a sender never switched off automatically; every failure in the technical log | D-199 | [C6 limits](3-components/c6-doors-in.md#limits-of-mechanism) |
| Only encrypted connections out, with a valid certificate; addresses inside the server's own network refused, opened only by the operator | D-209 | [C11 channels](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call) |

### For part C — personal data

- *From D-220:* whether **the address of origin** (an IP address) kept in the technical log is personal data — under some laws, GDPR among them, it may be — while the technical log must hold no personal values (D-42).

### Handed over by the components

All taken up by part A and removed: identity's — raw access, the encryption of backups, watching failed attempts — by [D-219](#backups-at-rest-and-raw-access) and [D-220](#watching-attacks); the read gate's — the record of releases — by D-219, and "not there" and "closed" by [D-221](#not-there-and-closed), also the doors in's.
