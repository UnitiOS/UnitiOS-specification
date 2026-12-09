# §4 — Cross-cutting

**Status: Done.** Closed 5 Dec 2026 by a blind paper test (D-245). Started 5 Dec 2026, after all ten components closed (D-215). Topics that no one component owns and every component touches: security, refusals and errors, personal data, versions, observability, and performance targets. Its place in the order of work: D-91, after the components, before §5 and §6. *Widened by §6, part E:* two alarms of the operator (D-328, D-331).

## Specification

What is decided here is below. What was already decided of these topics stays where it was decided, each part naming what it kept; the duties gathered for part A were removed at the [closing](#closing-of-the-cross-cutting-section) (D-245).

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
2. **The keys.** **The public key of Community OS comes with every installation** — *changed by D-303:* the root key's, which certifies Community OS's working key ([§5](5-technology.md#specification)). **An organisation's public key is registered in Community OS with its account** (D-39), every organisation having one from its founding (D-176) — *changed by D-313:* **named in its certificate of name**, signed by the key of names, so it is checked offline by the root alone; a key replaced needs a new certificate from the registry; an unregistered organisation has none, its modules never leaving its installation ([§2](2-architecture.md#community-oss-place-and-owner-names), D-312). **An organisation's private signing key lives in the vault** (D-177, D-178), and so moves with a relocation. **Replacing and revoking a key are announced by Community OS**; versions signed by a revoked key are checked again. *Changed by D-307 (§5):* signed by the root, carried by Community OS; checked against Community OS's record of what it froze.
3. **The fourth check.** *D-307 (§5):* the package carries its certificate, and a signature outside its key's purpose is refused. A package enters a local store after **four checks** — the three of D-62 and **the signature** — judged by the module lifecycle (D-163). *Changes "three checks" of D-62 and D-163, named openly.*
   - **A signature checked and wrong: always refused.** No way round it.
   - **A signature that cannot be checked yet** — the home's key not known, for an organisation with no connection: **brought in only by an explicit decision of a person who may install**, recorded, and **checked again when connected**; found false, the administrators are told, as for a version withdrawn (D-62, point 5). *Not chosen:* always refused until checked — an organisation without a connection could install nothing from outside.
   - **Two different versions with the same number, both signed validly by one home: both refused, the administrators told** — the home's key may have leaked.
4. **The weakest point, stated openly:** one key guards every community module. How it is kept is §5's — *decided by D-303:* two levels, the root offline on hardware security keys, so that a leaked working key is revoked with no change to installations; *D-305:* builds for the preview signed by a working key of CI trusted by the preview only.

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
3. **A summary recorded as a fact by the system.** When a threshold is reached, **the system records one summary**: what was attacked — a login, a sender, a client, a package — and how many times, in what span. **At most one summary per kind, per target, per hour** — *D-245:* per hour of the clock —, so an attack that goes on cannot flood the kernel. *D-245:* **a package with a wrong signature is told at the first** — rare, and serious ([closing](#closing-of-the-cross-cutting-section)). **The address of origin is not in the summary**; it stays in the technical log, for the operator — *D-230:* for 30 days ([the address of origin](#the-address-of-origin)). **The thresholds are assumptions**, set with the starting numbers of the limits (D-199) and measured again in the load test; the operator changes them. *A widening of D-194, named openly:* a single refusal at the door stays no testimony; only the summary — the system's testimony of what it saw, as the clock's — is recorded.
4. **Who is told is content.** A kind of action "security summary" and **a default reaction telling the administrators through "e-mail a person"** (D-86) are in the base module System — *changed by D-245:* the kind in System, **the default reaction in the capability layer, with the mapping "e-mail a person"**, since a configuration module never uses a capability module (D-89); without it the summary is still on the administrators' "my list" ([closing](#closing-of-the-cross-cutting-section)) ([base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)); an organisation may change who is told. *D-240:* the one exception — an e-mail the system sends itself when writing is closed ([the boundary between operator and organisation](#the-boundary-between-operator-and-organisation)). *D-239:* each summary also **on the administrators' "my list"** ([what the organisation sees](#what-the-organisation-sees)). *Not chosen:* a notice outside the facts, shown and e-mailed by the mechanism — its recipients decided in code, and nothing left to trace.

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

*(D-222)* Root question: **code of others runs inside the system with all its power — how is it chosen and kept honest?** **Kept:** everything v1 is built from is open source under a permissive licence, and nothing rests on one small vendor (D-120) — *narrowed by D-300:* a licence binding only its own files, for a library used unmodified with no permissive library of the same maturity; the stack of v1 in Rust (D-151). Decided at the level of principles; the tools are §5's.

| # | Principle | Meaning |
|---|---|---|
| 1 | **Few, each with its reason** | Every direct library is in **one list**, with its reason and who maintains it. Rust's standard library first; a new library only where writing it ourselves is clearly riskier or dearer |
| 2 | **Locked and copied** | Exact versions and their fingerprints locked; **their sources copied into our own repository**, so a build rests on no outside server and a new version that was tampered with cannot come in unseen |
| 3 | **Updated on purpose** | No automatic update; every update's changes looked at, and the whole conformance suite passed; the advisories of a database of vulnerabilities checked at every build. *The tools: D-304* ([§5](5-technology.md#specification)) |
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
| 1 | A refusal at the door — mechanism ([C6](3-components/c6-doors-in.md#concept-and-boundaries), [C7](3-components/c7-identity.md)) | Not recognised, a rate limit, a size, not readable; a request key used again with other content | The technical log only | The caller — HTTP 401, 429, 413, 400, 409 |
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

1. *D-279:* **a refusal of an action also names its part at fault** — entity, part given, property —, never a closed value ([C13](3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates)). **Five columns:** the **code** — a fixed name; the names already in use kept, such as `not_there`, `closed`, `not_computable`, `no_address`; its **family** (above); its **component**; its **meaning**, in one sentence; and **may it be tried again**.
2. **Trying again — four values:**

| Value | Meaning | For example |
|---|---|---|
| `as_is` | Send again exactly as it was, with the same request key | A system error; an action not tried |
| `after_wait` | Send again after *N* seconds | A rate limit |
| `after_change` | The sender must change something first | A constraint failed; a wrong form; too large; a question too heavy |
| `person_needed` | Nothing the sender changes will help; a person must act | An approval missing; an agent's workflow limit; closed to you; outcome unknown |

3. **Every reason carries its own mark; an answer as a whole carries the heaviest**, in the order `as_is`, `after_wait`, `after_change`, `person_needed` — so an agent knows at once whether to try again alone or stop and hand it to a person. *Made precise by D-226:* **the heaviest holds within one answer that does not succeed** — one action rejected with several reasons, one freezing with several findings; **a reading carries its marks per cell**, with no mark for the whole, since it succeeded; **a request of several actions carries them per action**.
4. **The full list of codes is written at the closing of part B**, from the inventory, reviewed by Fareza in the file, and tested in the blind paper test.

#### The language of messages

*(D-225)* Root question: **in which language does a reader learn why something did not succeed?** **Kept:** every label carries a language code, with at most one main label per language (CONCEPT-16, CONCEPT-17); a door's description and the mechanical explanation are in the reader's language (D-195, D-103) — where that language comes from was never decided. Three sources of text: the meaning of a code in the catalogue — the system's; the message of a module's constraint — its author's; a rule of the standard — named by its ID, the standard's text in English.

1. **The reader's language, in order:** **the person's own choice**, then **the organisation's language**, then **English**. The person's choice is a property of their entity, **marked personal** (CONCEPT-20), read by the system only to choose the language of what that person is shown; the organisation's language is a setting. Both in the base module System.
2. **A module's message not in that language:** a language it has is shown, **its language always marked** — never an empty message in silence.
3. **For an agent, the code is what counts**; the text follows the language of the person it acts for.
4. **The system's own texts** — the meanings of codes, the sentence shapes of explanations, the confirmation page: **the codes and their meanings stay the system's; their translations are content**, labels per language in the base module System. **v1 brings Indonesian and English**; a new language is added with no code. **A check at every build: every code of the catalogue has its text in Indonesian and English.** *Not chosen:* translations inside the program — a new language would wait for a release of the system.

#### The catalogue of codes

*D-234:* **the catalogue only grows** — a code never removed, renamed, or reused, its meaning and its mark never changed ([versions of the system](#the-versions-of-the-system)).

*(D-226)* Written from [the inventory](#the-inventory-and-one-catalogue-of-codes), in [its shape](#the-shape-of-the-catalogue-and-trying-again). **One code, one meaning**: a code with the same meaning in two families is one code. **The names already in use are kept** — among them the closed list of fence reasons in [the format's agent examples](3-components/c2-model-store/12-module-text-format.md) (D-137, D-201, D-207). Trying again: `as_is`, `after_wait`, `after_change`, `person_needed`. **Only answers to a caller and recorded results are in it**; an error between two components — the kernel refusing an order number the write gate expected, a machine coming back with a lower term number (D-154) — is not.

**At the door, and the system** (families 1, 3, 4)

| Code | Family | Component | Meaning | Try again |
|---|---|---|---|---|
| `not_recognised` | 1 | C7, C6 | No valid login, token, key, signature, or invitation; a token of another organisation; a task's token ended. HTTP 401 | `person_needed` |
| `person_door_only` | 1 | C7, C6 | A door for persons only — "check only" — called by a client that is not a person's own application (D-173) | `person_needed` |
| `slowed` | 1 | C7, C6 | A passkey failed; the wait grows per login and per address of origin (D-199) | `after_wait` |
| `rate_limit` | 1 | C6 | A count over its limit — requests, attempts to write, the load of questions, the waiting room. HTTP 429, with *N* seconds | `after_wait` |
| `held_back` | 1 | C6 | Writing held back after attempts rejected again and again (D-199) | `after_wait` |
| `too_large` | 1 | C6 | A body, a file, the facts of one action, or a message from outside over its size. HTTP 413 | `after_change` |
| `not_readable` | 1 | C6 | The envelope cannot be parsed; a door that does not exist; no request key. HTTP 400 | `after_change` |
| `key_reused` | 1 | C6, C4 | A request key, or the number of a message from outside, used again with other content (D-97, D-207). HTTP 409 | `after_change` |
| `not_tried` | 3 | C4 | Not tried, since an action before it in the request was rejected under "stop" (D-93) | `as_is` |
| `system_error` | 4 | C3, C4 | A fault of the system; nothing recorded (D-102). HTTP 503. *D-240:* the answer carries the request's number | `as_is` |
| `writing_closed` | 4 | C1, C4 | *D-240:* the organisation's kernel closed for writing, its chain having failed its check; opens again only when it passes ([the boundary between operator and organisation](#the-boundary-between-operator-and-organisation)). HTTP 503 | `person_needed` |

**The write gate's own checks** (family 2) — beside a constraint's address and the standard's rule ID (D-98). The limits are one list for workflows and advance approvals alike (D-95).

| Code | Stage | Meaning | Try again |
|---|---|---|---|
| `unknown_action_kind` | 3 | The kind of action named does not exist in the module set | `after_change` |
| `action_not_fitting_kind` | 3 | The action does not fit its kind, or holds steps beyond its procedure (D-159) | `after_change` |
| `file_not_uploaded` | 3 | An attachment not uploaded by this actor within the waiting time (D-196) | `after_change` |
| `no_right_add_facts` | 3 | An action with no kind, from someone without "may add facts directly" (D-196) | `person_needed` |
| `not_in_may_do` | 3 | A kind of action not in the workflow's "may do" (D-83) | `person_needed` |
| `proposal_only` | 3 | A kind the workflow may only propose, called directly (D-83) | `after_change` |
| `own_setting` | 3 | An agent changing, or proposing to change, its own workflow's settings (D-83, D-207) | `person_needed` |
| `setting_not_named` | 3 | A setting the workflow does not name (D-79) | `person_needed` |
| `outside_subject` | 3 | An entity outside the subject of the task, where the workflow limits to it (D-159) | `person_needed` |
| `not_there` | 3 | An entity not there for an agent — closed, or not existing (D-207). `after_change`, since `person_needed` would tell "closed" | `after_change` |
| `task_life` | 3 | The task has ended (D-95, D-215) | `person_needed` |
| `actions_per_task` | 3 | The limit of actions per task | `person_needed` |
| `actions_per_period` | 3 | The limit of actions per period across a workflow's tasks (D-95); also a firing not carried out, "limit reached" (D-191) | `person_needed` |
| `value_per_action` | 3 | The limit of value of one action | `person_needed` |
| `total_per_task` | 3 | The limit of total value per task | `person_needed` |
| `only_for` | 3 | An entity the limit "only for these entities" does not name | `person_needed` |
| `approval_through_agent_door` | 3 | An approval sent through an agent's door (D-26) | `person_needed` |
| `reference_broken` | 4 | A type correction leaves a reference broken (D-56) | `after_change` |
| `approval_missing` | 6 | No approval, or not by the approver named from their own door, or withdrawn, or expired (D-94) | `person_needed` |
| `type_still_used` | special | Retracting a type while a reference or another fact of the entity stays (D-96) | `after_change` |
| `not_previous_value` | special | "Restore the previous value" with a value other than the one before (D-76) | `after_change` |
| `redaction_not_present` | special | A redaction not by a person present (D-55) | `person_needed` |
| `held_by_law` | special | *D-228:* a redaction of a value whose hold for a duty of law is still in force | `person_needed` |
| `cut_overtaken` | special | Another cut has entered since this cut was prepared (D-96) | `after_change` |

**Identity, readings, the clock, sending, reactions** (families 1, 2, 5 – 7)

| Code | Family | Component | Meaning | Try again |
|---|---|---|---|---|
| `confirmation_closed` | 1 | C7 | A confirmation refused: a part of what is confirmed is closed to the person (D-178) | `person_needed` |
| `not_computable` | 5, 6 | C3, C11 | A value not computable, with the standard's reason (CALC-28 – CALC-30); a field of a message so | `person_needed` |
| `closed` | 5, 6 | C12 | Closed to the reader, or to the one who receives a message (D-184) | `person_needed` |
| `too_costly` | 5 | C3 | Not answered: over the limit on cost of a free question or an ad hoc report (D-102) | `after_change` |
| `closed_while_computing` | 5 | C3, C12 | Not answered: a cell whose computing used something closed to the asker (D-102, D-107) | `person_needed` |
| `draft_hole` | 5 | C3 | Not answered: a value of a draft whose formula has a hole, the hole named (D-105) | `after_change` |
| `time_in_future` | 5 | C3 | A question asked at a position after the present (D-101) | `after_change` |
| `clock_backwards` | 2 | C5, C4 | A scenario's clock moved back (D-188) — *D-354:* refused by the write gate, comparing with C5's door 1 | `after_change` |
| `gave_up` | 6 | C11 | Failed: given up after 24 hours of trying (D-211, D-215) | `person_needed` |
| `secret_missing` | 6 | C11, C7 | Failed: a secret missing or wrong (D-57, D-177) | `person_needed` |
| `destination_refused` | 6 | C11 | Failed: the destination is refused, never tried (D-215) | `person_needed` |
| `refused_by_recipient` | 6 | C11 | The recipient refused it — HTTP 4xx other than 429, a redirect, SMTP 5xx (D-211) | `person_needed` |
| `outcome_unknown` | 6 | C11 | It may or may not have arrived, and is not safe to send again (D-208) | `person_needed` |
| `no_address` | 6 | C11 | Not sent: the recipient has no address (D-210) | `person_needed` |
| `ceiling_reached` | 6 | C11 | Not sent: cancelled at the ceiling of the mapping per day (D-213) | `person_needed` |
| `test_kernel_address` | 6 | C11 | Not sent: an address not on the test kernel's list (D-213) | `person_needed` |
| `paused` | 7 | C5 | Not carried out: the module's reactions and workflows are paused (D-192) | `person_needed` |

**The results of sending keep their names** (D-208, D-210, D-215): `sent`; `failed`, its reason `gave_up`, `secret_missing`, or `destination_refused`; `refused_by_recipient`; `outcome_unknown`; `not_sent`, its reason `not_computable`, `no_address`, `ceiling_reached`, or `test_kernel_address`; and `closed`.

**The module lifecycle** (family 8)

| Code | Meaning | Try again |
|---|---|---|
| `refused_at_freezing` | Freezing refused; **every finding names its source** — the standard's rule ID, a mandatory quality rule's address, **the number of a check of the format** (*D-236:* numbered, [the format](3-components/c2-model-store/12-module-text-format.md#the-checks-of-the-format); before, numbered in part D), or a code of the lifecycle below | `after_change` |
| `draft_overtaken` | The draft's base is no longer the latest version (D-164) | `after_change` |
| `expected_by_agent_alone` | An active example whose expected result an agent wrote alone (D-166; refused at stage 5 of the freeze gate, D-165) | `person_needed` |
| `two_contributors` | Two modules contribute to a property marked "at most one contribution" (D-166) | `after_change` |
| `own_workflow_card` | An agent drafting the card of the workflow it runs under (D-205) | `person_needed` |
| `package_refused` | A package fails a check — the fingerprint, the freeze record, the modules used, the signature, or it holds a draft (D-62, D-168, D-218) | `after_change` |
| `form_version_unknown` | *D-235:* a package using a form version this release does not read; names the form, its version, and the first release that reads it | `person_needed` |
| `signature_not_checkable` | The home's key is not known yet: in only by a person's recorded decision (D-218) | `person_needed` |
| `chain_not_ready` | Installing refused: a module of another author has no version using the new one (D-169) | `person_needed` |

**Warnings** (family 9) — never refusals, never recorded, with no mark of trying again (D-98). The Studio's warnings are rules of the Studio module, named by their addresses (D-86).

| Code | Component | Meaning |
|---|---|---|
| `correction_retracted` | C4 | Retracting a correction leaves no value (D-76) |
| `old_gap` | C4 | An old gap in a required property (`form/04` §2.7, D-99) |
| `old_violation` | C4, C10 | A constraint already not met before the action (`form/06` §2.12 step 4) |
| `dead_entry` | C10 | An entry of "may see" no reaction of the set fills (D-201) |

**Left out:** `redacted` — a mark of a value (`form/01` §2.6), not an outcome. The security summary — a kind of action, not an answer (D-220). "The first result for this key" — an outcome already given, not a failure (D-97).

#### Closing of part B

*(D-226)* **The catalogue** above, written from the inventory and reviewed by Fareza: a first draft of 44 codes was checked again across every component, and corrected — the names in use in the format's closed list of fence reasons kept, the two of them missing added, `failed` kept as a result with its reasons, five codes missing added, and **a fourth source of findings at freezing**: the lifecycle's own checks. **58 codes and 4 warnings** — *D-228:* 59, with `held_by_law`; *D-235:* 60, with `form_version_unknown`; *D-240:* 61, with `writing_closed`. The HTTP code of `key_reused`: **409**. Warnings given codes of their own, with no mark of trying again.

**Tested on nine cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | An agent proposes an order to a supplier not there for it, over its value limit, outside the subject of its task | ✓ Three reasons at stage 3; the whole `person_needed`, from the other reasons — "closed" not told |
| 2 | Payments | Stripe sends a webhook again with the same number and other content | ✓ `key_reused`, HTTP 409, on the responsible person's list; Stripe reads the HTTP code, not the mark |
| 3 | Clinic | A lab result for a doctor with no e-mail address | ✓ `not_sent`, reason `no_address`; the responsible person told |
| 4 | Logistics | An agent's question too heavy, some cells closed | ⚠ Found: one mark for the whole would stop the agent where narrowing helps — **marks per cell** |
| 5 | Migration | 1,000 actions through "submit several" with "continue", 30 rejected | ⚠ Found: one mark for the whole would hide 970 recorded — **marks per action** |
| 6 | Agents | An agent over the rate limit whose task has also ended | ✓ The door first, `rate_limit`; after waiting, `task_life` stops it |
| 7 | Finance | The evaluator cannot finish a frozen rule | ✓ `system_error`, `as_is`, sent again with the same key |
| 8 | Studio | The Studio's agent writes examples with expected results; a check of the format fails | ✓ `refused_at_freezing` with two findings; the whole `person_needed` |
| 9 | Language | An Indonesian reader; a module's message only in English | ✓ Shown in English, its language marked |

**Compared with the plan:** the four steps within it (D-223 – D-226). **Changes named openly:** the gate's closed list part of the catalogue (D-223, changes D-98); the checks of the format numbered in part D. **The consistency check:** the code of "not carried out, limit reached" written in [reactions and clock](3-components/c5-reactions-and-clock.md#gathering-and-waking-agents); 409 in [the doors in's answers](3-components/c6-doors-in.md#writing-in); the format's closed list of fence reasons pointed to the catalogue; no other text contradicts part B. **Part B closed.**

### Personal data

#### The inventory

*(D-227)* Root question: **what is already decided about personal data, and where are the holes?** Gathered from every component and the standard. Not new rules; the holes are handed to steps 2 – 4 of [part C](#discussion-plan).

**Already decided:**

| Duty | Decided | Where |
|---|---|---|
| Every property states whether its value is personal (CONCEPT-20, provisional); a property with no mark in a package frozen elsewhere is treated as personal | D-42, D-165 | [C1 personal data](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), [C10](3-components/c10-module-lifecycle.md) |
| Values kept apart from the frame of a fact; redaction destroys the value, the journal and its chain stay whole | D-42, D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 4 |
| A minimal redaction action, following the standard's provisional rules (FACT-21, FACT-23 – FACT-25, `form/01` §2.6): by a person present only, with a reason; also the same values in rejection records, and file contents | D-55 | [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), [C4](3-components/c4-write-gate.md) |
| A redaction reaches derived storage (indexes, search, cards, snapshots), the evaluator's kept values, and proposed facts; it never fires a reaction | D-55, D-109, D-171 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), [C3](3-components/c3-evaluator.md), [C5](3-components/c5-reactions-and-clock.md) |
| Personal properties closed unless named; an agent with no workflow never reads their values | D-25, D-180 | [C12](3-components/c12-read-gate.md#who-reads) |
| The record of releases: who was given which personal value, and when, messages out included; its entries about a person removed with that person's erasure — *changed by D-228:* kept | D-179, D-186 | [C12](3-components/c12-read-gate.md#concept-and-boundaries) |
| "Erase a person" also ends their login | D-172, D-178 | [C7](3-components/c7-identity.md#closing) |
| No personal value in technical logs or in fingerprints — *D-230:* the address of origin the one exception, 30 days | D-42 | [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), seam 2 |
| A test kernel never copies real data | D-40 | [C1 kinds of kernel](3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) |
| Stated openly: backups keep old values at most 30 days; data that has left the system cannot be called back | D-55, D-153, D-219 | [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), [§4 backups](#backups-at-rest-and-raw-access) |

**Holes found**, and the step that takes each:

| # | Hole | Kind | Step |
|---|---|---|---|
| 1 | **The reach of "erase a person"** not defined: only the properties of the person's own entity, or also personal values about them on other entities (a diagnosis on a claim, an address on an order), and free text that names them | Not answered by anyone | 2 |
| 2 | **No exception for a duty of law to keep** — no way to say "not yet erasable", though the law allows it (UU 27/2022, GDPR) | A gap of the system | 2 |
| 3 | **No way to give a person "all data about me"** — the right of access and of a copy | A gap of the system | 2 |
| 4 | **Order at erasure:** the record of releases about the person is removed with the erasure, yet it is what tells where the data was sent, so that its recipients can be told | A contradiction between our own decisions | 2 |
| 5 | **How long things are kept** not set for rejection records, file contents, raw messages kept as evidence, the record of releases, the technical log, and the summaries of attacks | Left for later since D-42; `form/06` §8 question 9 | 3 |
| 6 | **Erasure by time** (former customers after a period) is impossible while a redaction needs a person present | A tension between decisions | 3 |
| 7 | **The address of origin** in the technical log (from D-220) — personal data under some laws | Not answered by anyone | 4 |
| 8 | **Sensitive data** (health, finance), stricter under UU 27/2022; the mark is only yes or no | A hole of the standard, open (`form/04` §8 question 2) | 2 — only whether tiers enter v1 |

**Kept outside part C:** consent and rules per country — content and procedures later, as D-42 decided.

#### The rights of the person the data is about

*(D-228)* Root question: **what may a person ask of the data about them, and how far does it reach?** Takes holes 1 – 4 and 8 of [the inventory](#the-inventory).

1. **The reach of "erase a person": grouped by role.** The mark says that a value is personal, not **whose** it is — an order refers to its customer and its salesperson, and the customer's phone on it is not the salesperson's. The confirmation page shows: (a) the personal properties of the person's own entity, chosen; (b) the personal properties of the entities that refer to the person, **in groups by the property through which they refer** — "Claim, as insured: diagnosis, 12 claims"; "Order, as salesperson: customer's phone, 40 orders" — the confirming person choosing per group, not per fact. Found through the kernel's door "who refers to this entity". **Free text** that names the person: **a limit stated openly**; where the property is searchable, the search's results are shown on the page as a hint. *Not chosen:* the person's own entity alone — values about the person stay on others; a mark of the module author saying whose a value is — a wider format and a heavier burden, kept as a candidate for the standard (CF-50). *D-277:* **a document issued within the reach** — its recipient or subject the person —, its file's content destroyed, its fingerprint kept ([C13](3-components/c13-presentation/07-documents-issued.md#erasing-within-a-document-issued-and-discussion-as-facts)). *D-291:* a hold for a duty of law reaches it as a hold on the document's file and text (point 2).
2. **A hold for a duty of law — content.** A module may state, for a personal property, **"held until a date, for a duty of law"**, the date computed by a formula over the entity — a customer's name on a tax invoice held for a period after the invoice's date. **The write gate refuses a redaction while the hold is in force** (`held_by_law`); the page shows what is held, until when, and why, and erases the rest — *D-245:* **the held values left out of the action**, so that one action, all or nothing (FACT-18), is not refused whole. **Not overridden in v1**: a hold that is wrong is changed in its module. What happens when a hold ends: step 3. Its written form in the module text format: at the closing of part C. A candidate for the standard (CF-51).
3. **"Give a person their data"** — one kind of action, in the base module System: **the same reach as erasure** (point 1), and **the list of who received the person's values**, from the record of releases. The result a file in an open form read by machines, so that it serves moving the data too; **handed to the person who approved it**, as an export is (D-186), and **one entry in the record of releases** ([C12](3-components/c12-read-gate.md#its-doors), door 13); its delivery to the person the data is about a procedure of the organisation. Who may ask and approve: content (Permissions). A person's own application that reads as that person needs no new action.
4. **The record of releases kept at erasure** — *changes D-186, point 8, named openly:* its entries about an erased person are **kept**, since they hold no value — who received, which property, which entity, when — as the frame of a fact stays after a redaction. **The page of "erase a person" shows the recipients** ([C12](3-components/c12-read-gate.md#its-doors), door 14), and the result of the erasure names them, so that the organisation can tell them; telling them is a procedure or content.
5. **Sensitive data in tiers: not in v1.** Read rules and the mark "opened only when named" already let a module close a property more narrowly, and every release of a personal value is recorded. Left to the standard's open question (`form/04` §8 question 2). *Consequence:* a clinic or an insurer relies on its modules' read rules.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Clinic | A patient asks for erasure; a diagnosis on 12 visits | ✓ The group "Visit, as patient" chosen; the diagnoses redacted |
| 2 | Retail | A salesperson who left asks for erasure | ✓ The group "Order, as salesperson" not chosen; the customers' phones untouched |
| 3 | HR | A former employee asks for erasure; payslips held by law | ✓ The payslips held until their date, shown on the page; the rest erased |
| 4 | School | A parent asks for a copy of their child's data | ✓ "Give a person their data" for the child's entity; who may ask is content |
| 5 | Insurance | An insured person asks for erasure; their data was sent to a partner hospital | ✓ The hospital shown among the recipients, named in the result of the erasure |

#### How long things are kept

*(D-229)* Root question: **what is kept for how long, and who sets it?** Takes holes 5 and 6 of [the inventory](#the-inventory), and what happens when a hold for a duty of law ends ([D-228](#the-rights-of-the-person-the-data-is-about), point 2).

**Two kinds of record:**

| Kind | Examples | Rule |
|---|---|---|
| **Testimony and its evidence** | Facts, attached files, rejection records | **Never removed whole**; only **their personal values** are destroyed; the frame stays — the journal, its chain, and "facts are only added" untouched |
| **Records of a mechanism** | The technical log | **Removed whole by age**, under a setting |

**Per record:**

| Record | Rule | Who sets it |
|---|---|---|
| **Facts** | Personal values erased by time through a reaction and a person's confirmation (below) | Content — the organisation's modules |
| **Files**, raw messages kept as evidence among them | **No period of their own**: they follow the facts that refer to them, destroyed with their redaction (D-55); a raw message is kept only where a mapping marks it (D-196) | Following the facts |
| **Rejection records** | After a period, **their personal values destroyed by the system itself**, the frame kept, so that rejections still count. Not a redaction of a fact: no person present needed | A setting of the organisation, **default 1 year** |
| **The record of releases** | **Kept**, since it holds no value and is the proof of "who received my data" (D-228); an organisation may set a period. Its volume measured in the load test ([§6](6-implementation.md)) | A setting of the organisation, **default kept** |
| **The technical log** | Removed whole after a period; *D-230:* its addresses of origin after 30 days ([below](#the-address-of-origin)) | A setting of the installation, by the operator, **default 90 days** |
| **Summaries of attacks** | Facts, so as facts; they never hold the address of origin (D-220) | As facts |
| Backups | At most 30 days (D-55, D-153), already decided | — |

The defaults of 1 year and 90 days are Claude's proposals, agreed by Fareza, not taken from a source.

**Erasure by time** — the person present kept (D-55):

1. **A reaction proposes, a person confirms in groups.** A module's reaction — "the relationship ended more than five years ago" — proposes "erase a person" for every person it finds — *made precise by D-245:* **one proposal per period, naming every person** (once per key and period, D-190), **"erase a person" taking one person or more**; one approval, one action ([closing](#closing-of-the-cross-cutting-section)); **one confirmation page** shows them together — "340 former customers", the groups by role, what is held — and one confirmation erases them. Redaction cannot be undone (FACT-24), so a person's will at that moment is kept. **No new form**: reactions and "erase a person" already exist.
2. **When a hold ends.** The result of an erasure names the values held and until when; **a default reaction in the base module System** proposes the rest of the erasure when that date comes, with the same confirmation.
3. **Stated openly:** if no one confirms, the data stays past its period — a risk of the organisation's procedure; the proposal stays and reminds. *Not chosen:* erasing automatically on the installer's advance approval — one wrong rule could erase thousands of values, never to be restored, unseen, and D-55 would change.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Retail | 340 former customers past five years | ✓ One proposal, one confirmation in groups |
| 2 | HR | A former employee's payslips, their hold ended | ✓ The default reaction proposes the rest of the erasure |
| 3 | Payments | A webhook's raw message kept as evidence | ✓ It follows the payment's facts; with no personal value, kept |
| 4 | Migration | 30,000 rejections from dirty data, with names and phones | ✓ After 1 year their personal values destroyed; the count of rejections kept |
| 5 | Insurance | No one confirms a proposal of erasure for three months | ⚠ The data stays past its period — stated openly; the proposal keeps reminding |

#### The address of origin

*(D-230)* Root question: **may the technical log keep the address of origin, which may be personal data, while it holds no personal values (D-42)?** Takes hole 7 of [the inventory](#the-inventory). The address (an IP address) may be personal data under GDPR, and is treated as such; the counters of the limits in memory live only while they count (D-199), and summaries of attacks never hold it (D-220) — neither changes.

1. **The address kept whole, for a short time.** The address of origin is kept in **a part of the technical log of its own**, read by the operator only, and **removed after 30 days**. **The one exception** to "no personal value in technical logs" — *changes D-42, seam 2, named openly.* The rest of the technical log as [decided](#how-long-things-are-kept): 90 days.
2. **One promise across the system:** **a personal value that erasure cannot reach lives at most 30 days** — in backups (D-153) and in the addresses of origin.
3. *Not chosen:* a keyed fingerprint of the address — the operator could not see an attacker's address to block or report it; a shortened address — one address could not be blocked, and a shortened one may still be personal.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | Stripe's webhooks forged from one address | ✓ Counted per address; the operator sees it |
| 2 | Network | A flood; the operator blocks the address at the firewall | ✓ The whole address there |
| 3 | Law | The police ask for an attacker's address of two months ago | ⚠ Already removed — stated openly: an operator who must keep evidence secures it within 30 days |
| 4 | Identity | Failed passkeys keep a login with an address; the person asks for erasure | ✓ Not reached by erasure; gone within 30 days — stated openly, as backups |
| 5 | Access | A person asks for "all data about me" | ✓ The technical log not included — stated openly: the operator's record, short-lived |

#### Closing of part C

*(D-231)*

1. **The written form of the hold:** a form of the system's own, `hold` — its concept, the properties held, a formula giving the date, and a reason; checked at freezing; **not computable means held**; see [the format](3-components/c2-model-store/12-module-text-format.md#the-hold-for-a-duty-of-law).
2. **A redacted value is read as "redacted" at every *R***, also at one before the redaction. The standard reads at *R* only the facts recorded by *R* (`form/01` §2.5), so its reference calculator returns the value when asked before the redaction, while FACT-25 says it must not be readable by anyone. **FACT-25 first**: the system destroys the value, and a trace rebuilt shows "redacted" ([C3](3-components/c3-evaluator.md)). No conformance case holds a redaction, so none fails. A hole of the standard (CF-53).
3. **The consistency check:** one stale text fixed — the write gate's limit on the keys of rejected attempts, no longer a limit (D-229); the other texts on personal data aligned at each step.

**Tested on six cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | **Conformance** (clinic, 07) | A module of the standard with no personal mark enters as a package; a patient erased | ✓ Its properties treated as personal (D-165), so erasure reaches them; conformance results unchanged |
| 2 | Insurance | An insured person erased: claims held by law, data sent to a hospital | ✓ One page: the groups, what is held, the recipients; when the hold ends, the default reaction proposes the rest |
| 3 | Finance | A report of last year computed again after an erasure | ⚠ Found: the reading at an earlier *R* — point 2 |
| 4 | Agents | An agent asked to erase a customer | ✓ Refused (`redaction_not_present`); it may propose, a person present confirms |
| 5 | Tax | A hold's formula not computable — the invoice's date empty | ✓ Held, its reason on the page |
| 6 | Scenario | A scenario read after a value of the main kernel is redacted | ✓ "Redacted": a scenario is a layer over the main kernel (D-88) |

**Compared with the plan:** the four steps within it (D-227 – D-230). **Changes named openly:** the record of releases kept at erasure (D-228, changes D-186); the address of origin in the technical log (D-230, changes D-42). **Widenings named openly:** the kind of action "give a person their data", the code `held_by_law`, and the form `hold`. **Part C closed.**

### Versions

#### What has a version

*(D-232)* Root question: **when one side changes its version, what keeps working, and who must act?** Gathered from every component and the standard. Not new rules; the holes are handed to steps 2 – 4 of [part D](#discussion-plan).

**Already decided:**

| What | Decided | Where |
|---|---|---|
| **The standard's promise**: a defined result never changes; a later version only relaxes — not computable, a rejection, or a refusal into a result; an implementation states its version and level | [decision 0059](../../uniti-standard/decisions/0059-compatibility-promise.md); PROOF-26, PROOF-27 | The standard |
| **Module versions**: a frozen version never changes, users move when they choose (I-A11); doors named by address, stable across module versions | D-195 | [§2](2-architecture.md#principles-and-invariants), [C6](3-components/c6-doors-in.md) |
| **The module text format**: every document states every form it uses with its version; a form or version not known refused, never guessed; one reader per form version, old readers never edited; the intermediate representation only grows | D-152, D-64 | [the format](3-components/c2-model-store/12-module-text-format.md#the-document), [the graph's shape](3-components/c2-model-store/02-shape.md) |
| **Storage**: every record of the journal carries the version of its format, old records readable for ever; upgrades without stopping, the standby first | D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 7 |
| **Base modules**: new organisations on the latest version, existing ones moving by choice; *an assumption:* a release runs with every configuration version still installed | D-88 | [base modules](3-components/c2-model-store/11-base-modules.md) |
| **Releases of the system** signed | D-222 | [§4 libraries](#code-of-others--libraries) |
| **Export**: the system's own documented format until the standard has one for exchange | D-58 | [C1](3-components/c1-kernel/02-boundaries-and-life-cycle.md) |
| **Between Unitis**: another Uniti an outside system, through mappings; the number of a message in a header; packages signed by their home | D-184, D-209, D-218 | [C11](3-components/c11-doors-out.md), [§4 packages](#the-authenticity-of-module-packages) |

**Holes found**, and the step that takes each:

| # | Hole | Step |
|---|---|---|
| 1 | **How version 2 of a form is born** — when, and what may change | 2 |
| 2 | **A system's form taken into the standard** (a reaction in v0.2, say): two forms of one meaning | 2 |
| 3 | **Numbering the checks of the format**, promised by D-226 | 2 |
| 4 | **The standard relaxing a result** in a later version: a release taking it in would change existing organisations without their choice — against I-A11 | 2 |
| 5 | **No compatibility promise of the system's own**, for its forms and its behaviour across releases | 3 |
| 6 | **The fixed doors and the envelope** (HTTP, MCP) across releases of the system, and revisions of MCP; stability is promised only across module versions | 3 |
| 7 | **Rules of change for the catalogue of codes** — may a code be removed, or its meaning change | 3 |
| 8 | **An old export read by a newer release**, in a relocation; the export has no version of its own | 3 |
| 9 | **The configuration versions a release must run grow without end** — when may an old one retire | 3 |
| 10 | **Two Unitis on different releases** — a package using a form version the other does not know | 4 |

#### The versions of the module text format

*(D-233)* Root question: **when a form or the standard changes, what happens to what is already written?** Takes holes 1 – 4 of [what has a version](#what-has-a-version).

1. **The meaning follows the version the content was written for** — *hole 4.* A relaxing of a later version of the standard (decision 0059) never reaches an organisation without its choice (I-A11): (a) **the rules of a module** follow the version of the standard its document's **form versions** name — a module frozen under v0.1 keeps the meaning of v0.1 for ever, a new version written with the forms of v0.2 has the meaning of v0.2; (b) **the rules over the whole kernel** — the rules of facts, say — follow the version of the standard **the installed version of the base module System names**; an organisation moves when it chooses, as with every base module (D-88). **Every move is an installation, and every installation shows the behaviour-change report first** (D-23). *Not chosen:* every organisation moved at a release — simple, but against I-A11. *Cost:* the evaluator keeps each relaxed behaviour beside the old one, chosen by version — few, each with a decision of the standard of its own. *Consequence:* old meanings run as long as an installed module uses them; their end, [step 3](#discussion-plan).
2. **Version 2 of a form** — *hole 1.* **Every change of what is written in a form is a new version number** — adding an optional part too — since an old reader refuses a part it does not know, and is never made to guess. Old documents stay readable for ever: their readers are never edited (D-64). **The Studio and agents always write the newest version**; older ones are only read. Every version of a form has **its suite of examples as its contract**, tested to the same bar (D-132).
3. **A system's form taken into the standard** — *hole 2.* It enters as **the next version number of the same name** — `reaction` version 2, from the standard's v0.2, say; **a table of sources** in the format names, for every version of every form, where it comes from — the system, or a version of the standard. Documents already written are not rewritten. A meaning that differs makes the intermediate representation grow (D-64).
4. **Numbering the checks** — *hole 3, promised by D-226.* A check of the format is named **by its form and a number** — `reaction.3`; **never reused, never renumbered**; a check removed keeps its number, retired. A rule of the standard keeps its rule ID. Writing the numbers into the format: at [the closing of part D](#closing-of-part-d).

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | **Conformance** | v0.2 replaces one example by a relaxing | ✓ Documents of v0.1 pass the old example, those of v0.2 the new — as 0059 §5 keeps the old example the test of the old version |
| 2 | Finance | The sum of an empty collection relaxed to 0 IDR (as CF-49 proposes) | ✓ The old module stays not computable; its new version computes 0, the change shown in the report before installing |
| 3 | Reactions | The standard takes in the reaction with a part named otherwise | ✓ It enters as version 2, read into the same meaning |
| 4 | Studio | An agent drafts a module | ✓ Written in the newest form versions |
| 5 | Freezing | A check removed in a later release | ✓ Its number retired; an old finding still points to the right meaning |

#### The versions of the system

*(D-234)* Root question: **what may a release of the system change, and what never?** Takes holes 5 – 9 of [what has a version](#what-has-a-version).

1. **The system's own promise** — *hole 5*, stricter than the standard's: **a result fixed by an example of the contract of a form version never changes** in any release — not even relaxed, since a relaxing comes only with a new form version (D-233). **A fault of the system is fixed for every organisation**, named in the release notes, and **an example added**, so that it cannot come back. *Stated openly:* an organisation may see a value change without its choice — by a fault, not by a change of meaning. **Release numbers in three parts**: the third for fixes, the second for additions — new form versions, new doors —, the first kept for a removal, which the system's principles never make; so it may never rise.
2. **The fixed doors only grow** — *hole 6.* The doors not generated from the module set — upload a file, the login pages, the general door — and **the envelope, the answer of a refusal among them** gain optional parts only; no part is removed or renamed; **a client ignores a part it does not know** — for clients outside, the system itself still never guesses. A change that cannot be a growth: **a new door beside the old**, the old kept **at least 12 months**, its answers marked "to be retired" meanwhile. Not against D-195's refusal of `/v3` and `/v4`: that was for the doors of content. **MCP: the newest revision and the one before** are served; a client states its revision when it connects.
3. **The catalogue of codes only grows** — *hole 7.* A code is never removed, renamed, or reused; its meaning and its mark of trying again never change; a code no longer given stays listed, marked so. An agent receiving a code it does not know still knows what to do, by the mark of trying again the answer carries (D-224).
4. **Every export carries the version of its format** — *hole 8.* **Every release reads every version of export ever written** — one reader per version, never edited, as the journal (D-153). **A relocation goes only to the same release or a newer one**; to an older one it is refused, with its reason.
5. **Nothing retired in v1** — *hole 9.* Every reader, every configuration version, and every old meaning of a relaxing kept, since reading the past may need an old module version. **The assumption of D-88 becomes a rule**: a release runs with every configuration version still installed. *Not chosen:* retiring what no organisation uses — leaner, but complex, and the past might not read. **Trigger to look again:** an old meaning blocking a fix of security, or their number becoming a burden to maintain.

**Tested on six cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Retail | A cashier application uses the door "upload a file"; a release adds an optional part | ✓ It keeps working |
| 2 | Agents | An agent receives a new code it does not know | ✓ It acts by the mark of trying again |
| 3 | Relocation | From an installation on release 1.4 to one still on 1.2 | ✓ Refused; the target upgraded first |
| 4 | Finance | A fault of rounding in an edge case no example guards | ⚠ Fixed for all, named in the notes, an example added — stated openly |
| 5 | MCP | A new revision; an agent's client still on the old one | ✓ Served one revision back |
| 6 | Long life | An organisation ten years on the first version of System | ✓ It still runs |

#### Between Unitis

*(D-235)* Root question: **what still works between two Unitis on different releases?** Takes hole 10 of [what has a version](#what-has-a-version). Three paths: **an export and a relocation** — decided by [D-234](#the-versions-of-the-system), forward only; **messages** — their content set by mappings, content, so free of the release; only the protocol's parts depend on it; **module packages** — the hole.

1. **A package using a form version the installation does not read** is refused at admission with **a code of its own, `form_version_unknown`**, naming the form, its version, and **the first release that reads it** — so **the table of sources** ([D-233](#the-versions-of-the-module-text-format)) gains **a column "first release"**. **Community OS shows, for every module version, the release it needs**, so that an organisation knows before trying. *D-245:* an older release cannot know a later release, so **every freeze record names the first release that reads every form version it uses**, and the refusal reads it from the package; **a package holding one version not read is refused whole** ([closing](#closing-of-the-cross-cutting-section)). Its mark: `person_needed` — the operator upgrades the installation. `package_refused` is not widened, since a code's meaning never changes (D-234). *Not chosen:* an author writing "for an older release" — a burden on authors and the Studio, against "always the newest" (D-233).
2. **The protocol of messages between Unitis is a fixed door** (D-234, point 2): the header of the message's number (D-209) and the way of signing (D-175) only grow. **A new way of signing is sent beside the old one, the old kept at least 12 months**, so that a receiver on an older release still checks it.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | **Conformance** | The standard's conformance modules sent as packages to an old installation | ✓ Only forms of version 1: accepted |
| 2 | Community | An organisation on its own server, release 1.2, installs a community module using `reaction` version 2 | ✓ Refused, naming release 1.5; the catalogue showed it before |
| 3 | Supply chain | A supplier in the cloud (1.6) sends orders to a buyer on its own server (1.2) | ✓ Works: the content is set by mappings |
| 4 | Security | The way of signing changed in release 1.7 | ✓ The buyer on 1.2 still checks the old signature for 12 months |
| 5 | A group | A private module from a head office on a newer release to a subsidiary on an older one | ✓ As case 2: refused, with its reason |

#### Closing of part D

*(D-236)*

1. **The checks of the format numbered** — 78, form by form, each with where it is stated ([the format](3-components/c2-model-store/12-module-text-format.md#the-checks-of-the-format)). Only the checks the system adds; a check the standard states keeps its rule ID. Studio warnings and behaviour-change reports refuse nothing, so are not numbered. **Numbers run per form across its versions**: a check new in a later version takes the next number.
2. **The table of sources** written ([the format](3-components/c2-model-store/12-module-text-format.md#the-sources-of-the-form-versions)): every form at version 1 — the standard's from v0.1, the others the system's —, all read from release 1.0.0.
3. **The consistency check:** one hole found — **the form `reading`** (D-198) was missing from the list of forms of version 1, so a document using it would have been refused; added. The other texts on versions aligned at each step.

**Tested on five cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | **Conformance** | v1 states "Uniti Standard v0.1"; the conformance cases use the standard's forms of version 1 | ✓ The table of sources names v0.1 |
| 2 | Freezing | A reaction that gathers without waking a workflow | ✓ Refused, finding `reaction.5` |
| 3 | A new standard | v0.2 takes in the reaction | ✓ A row "reaction 2, the standard v0.2" added; its new checks continue the numbers |
| 4 | Between Unitis | An installation on 1.2 receives a package with `reaction` version 2 | ✓ Refused, naming the first release from the table of sources |
| 5 | Agents | An agent receives the finding `outgoing_mapping.4` | ✓ It knows what to change |

**Compared with the plan:** the four steps within it (D-232 – D-235), and the numbering D-226 handed here. **Changes named openly:** the assumption of D-88 made a rule (D-234). **Widenings named openly:** the code `form_version_unknown` (D-235). **Part D closed.**

### Observability

#### What signals exist

*(D-237)* Root question: **what happens inside the system, who needs to know, and through what?** Gathered from every component. Not new rules; the holes are handed to steps 2 – 4 of [part E](#discussion-plan).

**The operator's side:**

| Signal | Decided |
|---|---|
| The technical log: no personal value but the address of origin (30 days); removed after 90 days | D-42, D-229, D-230 |
| The operator told of floods and of limits reached per address | D-220 |
| **An alarm when the main machine fails**; a person switches to the standby with one command | D-154 |
| The operator sets the thresholds of summaries, the limits of the doors out, and opens a destination refused — the doors out's doors 10 – 12 ([C11](3-components/c11-doors-out.md#its-doors)) | D-209, D-213, D-220 |

**The organisation's side:**

| Signal | Who | Decided |
|---|---|---|
| **A person's list of things to handle**: "told" means on it, grouped per reaction and cause with a count — failures of reactions and of sending among them | The responsible person of a module; the administrators when that login has ended | D-190, D-211 |
| Summaries of attacks, as facts, e-mailed by a default reaction | The administrators | D-220 |
| The health measures of modules (eleven) | Those using the Studio | D-166 |
| The list of conditions that cannot be computed | Through the evaluator | D-104, D-109 |
| The list of firings set off by knowledge later corrected | The responsible person | D-192 |
| The behaviour-change report before installing | The installer | D-23 |
| The record of releases of personal values — the read gate's door 14 ([C12](3-components/c12-read-gate.md#its-doors)) | The administrators | D-186 |
| An operator's raw access to the organisation's folder | The administrators, as a summary | D-219 |

**Holes found**, and the step that takes each:

| # | Hole | Step |
|---|---|---|
| 1 | **A fault of the system has no receiver** — a 503, the evaluator unable to finish, **the journal's chain failing its check on start** (D-153) | 2 (the operator's side), 4 (the organisation's) — *Answered by D-238, D-240* |
| 2 | **The health of the installation has one alarm only** — none for the copy lagging, backups failing to be copied, a disk nearly full, the queue of the doors out growing, or speed against its targets | 2 — *Answered by D-238* |
| 3 | **What the technical log holds is not decided** — only what it must not | 2 — *Answered by D-238* |
| 4 | **The organisation's signals are spread** — the list of things to handle, summaries by e-mail, health in the Studio, conditions not computable elsewhere: must all end on one list? | 3 — *Answered by D-239* |
| 5 | **The organisation does not know the state of the installation** — a copy lagging, an upgrade planned — though it is about their data | 4 — *Answered by D-240* |
| 6 | **Agents as observers** — may an agent read a list of things to handle, to sum it up or help handle it? | 3 — *Answered by D-239* |

#### What the operator sees

*(D-238)* Root question: **how does the operator learn that the installation is unwell, without an outside system?** Takes holes 1 (the operator's side), 2, and 3 of [what signals exist](#what-signals-exist). A small installation on its own server must be watched with no monitoring tool installed (D-120, filter 2).

1. **The health of the installation — one fixed list in v1**, each measure with a threshold; **the thresholds are assumptions**, changed by the operator and measured again in the load test:

| Measure | Starting threshold |
|---|---|
| The main machine and the standby alive and in step | The alarm already decided (D-154) |
| **Time since the last backup copied** | 1 hour |
| **Disk space left** | 15% |
| **The check of the journal's chain on start**, per organisation — *D-243:* on start, in the background within 7 days, and by the standby ([targets for the paths with none](#targets-for-the-paths-with-none)) | A failure is an alarm |
| **The queue of the doors out**: the age of the oldest message waiting ([C11](3-components/c11-doors-out.md#its-doors), door 9) | 1 hour |
| **Faults of the system**, per component | Over a threshold, an alarm |
| **Speed against the targets** ([§6](6-implementation.md#reference-loads)) | Watched |
| The limit of kept values in memory reached (D-150) | Watched |
| **A certificate of encrypted connections near its end** | 14 days |
| *D-328:* **A security release that applies** — from the signed list of releases, fetched once a day ([§6 operations](6-implementation.md#operations); [C11](3-components/c11-doors-out.md#its-doors), door 5) | An alarm |
| *D-331:* **Another installation watched falls silent** — its address of health, a setting of the operator | An alarm |

2. **How the operator learns it.** **Two levels**: an **alarm** — act now —, and **watch** — a trend. **Alarms sent by the system itself**, by e-mail to the operator's addresses in the installation's settings — *D-245:* **through the installation's own sending service**, a setting of the operator ([closing](#closing-of-the-cross-cutting-section)); a webhook may be added as a second way — the doors out's doors 6 and 7 ([C11](3-components/c11-doors-out.md#its-doors)). **A status page, or command, on the server** shows every measure. **An endpoint of metrics in an open standard format** for operators with their own tools — **a choice, never a dependence**.
3. **A chain that fails its check: closed for writing.** It means data damaged or changed outside the system. **That organisation's kernel is closed for writing** — *changed by D-240:* until the chain passes its check again, not until a person decides; reading goes on, marked; the other organisations run on. **Failing closed**: writing on a broken chain would make it worse. How the organisation is told: [the boundary between operator and organisation](#the-boundary-between-operator-and-organisation) (D-240).
4. **What the technical log holds.** **One structured line per event**: the time, the component, the kind of event, the code from [the catalogue](#the-catalogue-of-codes) where there is one, the organisation's number, the request's number, the duration, and a level — error, warning, info. **Never a value or meaning**: an organisation is named by its random number, not its name; the address of origin kept apart (D-230). **Every fault of the system is written there**, with its component and request; over a threshold, an alarm.

**Tested on seven cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Backups | The backups' place unreachable for three hours | ✓ An alarm by e-mail — silent before |
| 2 | Integrity | One organisation's chain fails its check, a disk damaged | ✓ That kernel closed for writing, an alarm; the others run on |
| 3 | Evaluator | Faults (503) rise for one organisation | ✓ The log names the organisation's number and the code; an alarm; no meaning seen |
| 4 | A small business | Its own server, no monitoring tool | ✓ The e-mail alarm and the status command are enough |
| 5 | A large cloud | The operator has its own tools | ✓ The endpoint of metrics |
| 6 | Certificates | A certificate ends in ten days | ✓ An alarm |
| 7 | The alarm's way | The operator's mail server is down | ⚠ The status command still shows it; a webhook a second way — stated openly: the way of an alarm can itself fail |

#### What the organisation sees

*(D-239)* Root question: **how does a person in the organisation learn that something waits for them to act, and where?** Takes holes 4 and 6 of [what signals exist](#what-signals-exist). **Kept:** "told" means on a person's list of things to handle, **"my list"**, grouped per reaction and cause with a count, released like an answer (D-190, D-193); no message is sent about a failure in v1 — an organisation wanting e-mail adds an ordinary reaction (D-190); the summaries of attacks e-mailed by a default reaction (D-220); "send again" a person's act (D-207).

1. **"My list" is the one place for what asks a person to act.** **An item goes on it only when it asks someone to act**, and **every item names how to handle it**. What only informs stays where it is.

| Signal | On "my list"? | Whose |
|---|---|---|
| What is on it already — rejections of the system's actions, "failed", "not sent", firings set off by knowledge later corrected, messages coming in rejected, a message number used again (D-190, D-193, D-197, D-207) | Yes, as decided | The responsible person; the administrators when that login has ended (D-190) |
| **Proposals waiting for approval** | **Yes** | The approver named |
| **Summaries of attacks** (D-220) | **Yes**; the default e-mail stays | The administrators, or whom the organisation names |
| **Conditions of reactions that cannot be computed** (D-104, D-109) | **Yes**, grouped per reaction with a count | The module's responsible person |
| **A module whose reactions and workflows are paused** (D-192) | **Yes**, one standing item while paused | The module's responsible person |
| **A withdrawn or deprecated version still installed** (D-169) | **Yes**, with its replacement | The installer and the administrators |
| The other health measures of modules (D-166) | No — information, in the Studio | — |
| The record of releases (D-186), the behaviour-change report (D-23) | No — views, not tasks | — |

2. **The business's work lists stay apart.** A module's named reading — "the invoices waiting for my approval" (D-195) — is not mixed into "my list": that would need a new mark in the format, a new version of a form (D-233). **Stated openly: two places** — the system's matters on "my list", the business's in the module's named readings. An application or an agent may show both together.
3. **Agents as observers.** **An agent in a conversation may read "my list" of the person it acts for** — to sum it up or suggest steps. **An agent woken by a reaction sees only the items its workflow's sight opens**, as any other fact (D-201). **Handling an item goes through kinds of action as always**; "send again" stays a person's act (D-207), and an approval comes only from a person's own door (D-26).
4. **Telling outside the system stays as decided:** no message about a failure in v1; the one e-mail by default is the summary of attacks (D-190, D-220). An organisation wanting more adds an ordinary reaction.

**Tested on six cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | A manager has 3 proposals waiting and 2 sendings failed | ✓ All on one list |
| 2 | Security | A summary of an attack is recorded | ✓ On the administrators' list; the e-mail sent too |
| 3 | Reactions | A condition cannot be computed for 40 entities | ✓ One line: "cannot be computed (40)" |
| 4 | Modules | The owner withdraws a version still installed | ✓ On the list, its step: "move to version 3" |
| 5 | Agents | "What is on my list?", then the agent tries to send a message again | ✓ The agent sums it up; sending again refused — a person's act |
| 6 | Business | The work list "invoices waiting for approval" | ✓ Stays in its named reading; two places, stated openly |

#### The boundary between operator and organisation

*(D-240)* Root question: **what may cross between the operator and the organisation, without opening the organisation's meaning to the operator?** Takes holes 1 (the organisation's side) and 5 of [what signals exist](#what-signals-exist). **Kept:** operators have no login in any organisation (D-176); the technical log names an organisation by its random number, never a value (D-238); every procedure of an operator on an organisation's folder is told to its administrators (D-219); "my list" holds only what asks a person to act (D-239).

1. **The rule of the boundary: only state and numbers cross, never meaning.** From the operator to the organisation: **the state of the installation that touches it**. From the organisation to the operator: **a request's number**.
2. **A door of the system's own, "the state of the installation"**, readable by every login of the organisation. It shows **only what touches the promises to that organisation**: running normally; backups behind since a time; the standby not in step; **writing closed for this organisation**; an upgrade planned, with its release notes. **Not shown:** the other measures of [the operator's list](#what-the-operator-sees) — disk, certificates, the queue — nor anything of another organisation.
3. **A chain that fails its check — the organisation's side** (D-238, point 3):
   - **every write is refused with the code `writing_closed`**, marked `person_needed`, so an agent stops and hands it to a person;
   - **the head of every answer for reading carries the mark** that writing is closed;
   - **the administrators are told by an e-mail the system sends itself** — *stated openly:* the one exception to "who is told is content" (D-220), since no reaction can record while writing is closed; *D-245:* through the installation's sending service;
   - *D-245:* **while writing is closed, that organisation's reactions and doors out stop** — nothing new decided, nothing sent whose result cannot be recorded; **a message from outside is answered `writing_closed`**, its sender trying again; the mark on reading says the data **may be damaged**; **at reopening, the summary of the operator's procedure is the first action**, so the administrators are told ([closing](#closing-of-the-cross-cutting-section));
   - **writing opens again only when the chain passes its check again** — after the operator switches to the standby or restores from a backup, a procedure told to the administrators (D-219). *D-245:* **switching machines is not a procedure on an organisation's folder**; until a new standby is in step, every organisation's door of the state shows "the standby not in step". **No one may accept a broken chain**: the chain is the proof that testimony was not changed. Where no good copy exists, **what is lost since the last good backup is told to the administrators** — stated openly. *Not chosen:* the administrators accepting the broken chain to go on — sooner at work, but the proof lost for ever.
4. **A fault of the system is not on "my list"**: the organisation cannot act on it. **The answer of a fault carries the request's number**; the organisation gives it to the operator, who finds its line in the technical log, seeing only the organisation's number and the code. The envelope grows by an optional part (D-234).
5. **A notice of the operator** — an upgrade planned on Sunday at 02:00, say — is written by the operator for one organisation or all. **It is shown on the door of the state, and the system e-mails it to the administrators without the operator seeing their addresses or names** — *D-241:* recorded as a fact in each organisation and told by a default reaction — *D-245:* **entered through the operator's tools on the server**, recorded by the system entity; **recorded when writing opens again** if still in its time; the operator learns nothing of who received it, stated openly ([closing](#closing-of-part-e)). Not on "my list": it asks no act.

**Tested on seven cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Integrity | A disk damaged; organisation A's chain fails its check | ✓ Writing refused, reading marked, the administrators e-mailed; the operator switches to the standby, the chain passes, writing opens again |
| 2 | Integrity | The standby damaged too | ⚠ Closed until the operator restores from a backup; what is lost since it told to the administrators — stated openly |
| 3 | Hospital | A fault of the system at night | ✓ The nurse sees the fault with its request's number; the operator finds the line, not the meaning |
| 4 | Many organisations | An upgrade planned | ✓ On the door of the state, e-mailed to the administrators; the operator does not know who received it |
| 5 | Backups | Backups three hours behind | ✓ An alarm for the operator; shown on the door of the state; nothing on "my list" |
| 6 | Agents | An agent tries to write while writing is closed | ✓ Refused, `person_needed`; the agent stops |
| 7 | One installation, many organisations | Organisation A's chain broken | ✓ Organisation B sees nothing and runs on |

#### Closing of part E

*(D-241)*

1. **The notice of an operator is recorded as a fact** — *a gap of D-240, point 5:* how the system e-mails it was not stated, against "who is told is content" (D-220). **A kind of action "operator's notice"** in the base module System, recorded by the system in each organisation it is for — the actor the system entity, as the security summary —, and **a default reaction telling the administrators** through "e-mail a person" (D-86) — *D-245:* the reaction in the capability layer; an organisation may change who is told. **The e-mail sent by the system itself when writing is closed stays the one exception** (D-240, point 3). *Stated openly:* while an organisation's writing is closed, a notice cannot be recorded there; it is shown only on the door of the state. *Not chosen:* the mechanism e-mailing the notice — simpler, but a second exception, with no trace, its recipients set in code.
2. **The e-mail when writing is closed reads the administrators' addresses from the kernel whose chain failed** — *stated openly:* where the damage touches them, it may fail; the door of the state and the operator's alarm still show it. **No copy of the addresses is kept outside the kernel**: it would be personal data in a place not cleaned at erasure (D-42).
3. **The consistency check:** the holes of [the inventory](#what-signals-exist) marked with the decisions that answered them; the texts on observability aligned at each step — the summaries of attacks, the lists of the evaluator and reactions, a withdrawn version, waiting proposals, the doors, the kernel's physical form, the count of codes in the [README](../README.md).

**Tested on six cases** (5 Dec 2026). The standard's conformance cases do not apply: observability is outside its scope (`00-principles.md` §2).

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | A small shop, its own server | Copying backups fails | ✓ The owner, also the operator, e-mailed an alarm; the door of the state shows backups behind |
| 2 | An insurer, at scale | 2,000 conditions cannot be computed after a change of version | ✓ One line on the responsible person's "my list"; health stays in the Studio |
| 3 | A clinic | The chain fails its check | ✓ Writing refused, reading marked, the e-mail sent; writing opens only when the chain passes |
| 4 | A cloud, 300 organisations | An upgrade announced | ✓ Recorded in each organisation, e-mailed by the default reaction; an organisation that changed who is told reaches its own person |
| 5 | An agent in a conversation | "Is there anything I should handle?" | ✓ It reads the list of the person it acts for, and the door of the state |
| 6 | A notice while writing is closed | Organisation A's chain broken when an upgrade is announced | ⚠ Shown only on the door of the state — stated openly |

**Compared with the plan:** the four steps within it (D-237 – D-240). **Changes named openly:** writing opens again only when the chain passes, not when a person decides (D-240, changing D-238). **Widenings named openly:** the code `writing_closed` and the door "the state of the installation" (D-240); the kind of action "operator's notice" (D-241). **Part E closed.**

### Performance targets

#### What targets exist

*(D-242)* Root question: **which paths have a target, which do not, and what is still at risk?** Gathered from [§6](6-implementation.md#targets-and-failure-criteria) and the components. Not new rules; every target is written in §6 ([plan](#discussion-plan)), the holes handed to step 2.

**Decided and in step:**

| What | Where |
|---|---|
| The reference loads — a small organisation, Nusantara, the insurer, 1,000 organisations on one infrastructure | [§6](6-implementation.md#reference-loads) (D-114) |
| The targets per path **of the core** — the kernel, the write gate, the evaluator —, three outcomes, growth, ten failure criteria | [§6](6-implementation.md#targets-and-failure-criteria) (D-115) |
| The read gate: within the targets for reading, met only once measured in the load test | [C12](3-components/c12-read-gate.md#speed) (D-134, D-185) |
| The doors out: at most 5 seconds behind, measured on our side only | [C11](3-components/c11-doors-out.md#limits-and-kinds-of-kernel) (D-213) |
| The thresholds of the operator's health — a backup 1 hour, the queue 1 hour, speed watched | [What the operator sees](#what-the-operator-sees) (D-238): an alarm far past a target, so in step |

**Risks still open, each with its trigger** ([C1 closing](3-components/c1-kernel/06-closing.md)): Nusantara's heavy report, 66 – 74 s against 10 s (D-148); writing one after another in little memory, 42 actions a second (D-150); the insurer's valuation, about 1.4 – 5.8 hours against 1 hour (D-147); the reliability of stack B, designed on paper (D-153, D-154). **Numbers left to implementation**, as decided: the limit "too costly", when hot items are queued, what counts as cheap. Not reopened.

**Holes found** — paths of the components designed since D-115 with no target:

| # | Path | Why it matters |
|---|---|---|
| 1 | **One whole request at the doors in**, with identity's check and the read gate | A person's limit is 1 second, the core given about 200 ms (§6); the rest is unguarded — *answered by D-243* |
| 2 | **A reaction** — from its condition becoming yes, or a tick of the clock, to its action recorded | No promise how soon a reminder fires — *answered by D-243* |
| 3 | **Waking an agent** — from the firing to the agent called, on our side only | No promise — *answered by D-243* |
| 4 | **A message from outside** — the time until its sender is answered | A sender sends again when the answer is slow — *answered by D-243* |
| 5 | **Installing a module version in a large organisation** — the behaviour-change report over 3 million policies, the cut | Possibly heavy, with no bound — *answered by D-243* |
| 6 | **Erasing a person's data, exporting, relocating, restoring from a backup** | No bound — *answered by D-243* |
| 7 | **The chain checked on start, on a very large journal** (D-153) — *answered by D-243* | **May collide** with "recovery after a machine fails ≤ 15 minutes" (D-115): a full check of years of the insurer's journal may take longer. Taken first in step 2 |

#### Targets for the paths with none

*(D-243)* Root question: **what must each path with no target promise, without new numbers where an old one holds?** Takes the seven holes of [what targets exist](#what-targets-exist). **Every number is an assumption, measured in the load test**, and written in [§6](6-implementation.md#targets-and-failure-criteria), its table of targets per path.

1. **The chain checked in the background, not whole on start** — *hole 7; changes D-153, named openly.* A check on start only is also weak: damage to a disk may come at any time, and a machine running for months would hide it for months.
   - **On start:** only **the open segment and the links between segments** are checked — quick.
   - **In the background:** **every closed segment is read and checked again in turn**, the whole chain within a period — **7 days**, an assumption.
   - **The standby checks every record as it receives it.**
   - **An export checks the whole chain**, as decided (D-58).
   - **A failure found any of these ways closes writing**, as decided ([D-238](#what-the-operator-sees), [D-240](#the-boundary-between-operator-and-organisation)).
   
   So recovery stays within 15 minutes, and old damage is found within one period. *Not chosen:* the whole chain checked on every start — easy to grasp, but "recovery ≤ 15 minutes" cannot hold for a large organisation, and damage between two starts stays unseen.
2. **The other paths, in §6**, each following a target already decided where one holds:

| # | Path | Target | From |
|---|---|---|---|
| 1 | One whole request at the doors in | The doors and identity's check **add at most 50 ms** (p99) to the core's target; the read gate counted in the targets for reading | A person's 1 second (§6) |
| 4 | A message from outside | **As 1**: it is writing through a door | — |
| 2 | A reaction | Set off by an action: **≤ 5 seconds**, as the other followers of the stream; set off by time: **the next tick (1 minute) plus 5 seconds** | D-115, D-188 |
| 3 | Waking an agent | **The doors out's target**: ≤ 5 seconds, on our side only | D-213 |
| 5 | Installing a module version | **The cut holds writing ≤ 1 second**, as a hot item; the behaviour-change report computed in the preparation **as a heavy report**: Nusantara ≤ 1 minute, the insurer ≤ 1 hour | D-23, D-109 |
| 6 | Erasing one person's data | **Every derived storage rewritten within 1 hour** | D-55 |
| 6 | Export, relocation, recovery to a point in time | **As rebuilding derived storage**: Nusantara ≤ 1 hour, the insurer ≤ 24 hours | D-115 |

*Stated openly:* **recovery to a point in time may take the insurer up to 24 hours** — rare; when a machine fails, the standby takes over within 15 minutes.

#### Closing of part F

*(D-244)*

1. **What is measured, made consistent** — *found:* §6 said "the core only, not the doors", against the targets for the doors of D-243. **The targets of D-115 are measured on the core; those of D-243 in the load test of the whole system**, the network outside the server not counted ([§6](6-implementation.md#targets-and-failure-criteria)).
2. **The three outcomes hold for the targets of D-243 too** — *found:* they had no failure criteria. Met; missed, at most 3 times slower, tuned; **failed: the mechanism of the component concerned reopened first — never the meaning**.
3. **Erasing a group** — *found:* the retention of 10,000 former customers ending at once (D-229) does not fit "1 hour a person". **A group is rewritten in one pass, within the time of rebuilding derived storage**: Nusantara ≤ 1 hour, the insurer ≤ 24 hours — stated openly.
4. **The consistency check:** the holes of [the inventory](#what-targets-exist) marked answered; the chain's check aligned in the kernel's physical form, the operator's health, and the duties gathered; the components point to §6.

**Tested on seven cases** (5 Dec 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | **Conformance** | A result that differs from the reference calculator, however fast | ✓ A failure — speed never trades correctness (§6, criterion 1) |
| 2 | A small shop | Waking from idle after a weekend | ✓ Only the open segment checked; within 5 seconds |
| 3 | The insurer | The main machine fails | ✓ The standby takes over within 15 minutes, no whole check of the chain |
| 4 | A clinic | A critical lab result; a contract ending on a date | ✓ The reaction within 5 seconds; for the date, the next tick + 5 seconds |
| 5 | Payments | A burst of webhooks at month-end | ✓ The target of writing + 50 ms; a hot item queued ≤ 1 second |
| 6 | The insurer | A new pricing version installed | ✓ The report within 1 hour in the preparation; the cut ≤ 1 second |
| 7 | Retail | The retention of 10,000 former customers ends | ✓ One pass, within the time of rebuilding (point 3) |

**Compared with the plan:** the two steps within it (D-242, D-243). **Changes named openly:** the chain checked in the background, not whole on start (D-243, changing D-153); what is measured (point 1). **No widening.** **Part F closed.**

### Closing of the cross-cutting section

*(D-245)* **A blind paper test** ([appendix](../appendix/cross-cutting-blind-test.md)): nine cases across parts A – F, their expected results approved by Fareza before the run, traced by a fresh session from a copy of the specification and the standard alone. **All nine as expected.** Eighteen groups of holes reported, sorted:

**As designed**, no change: the answer to the one who brings in a package and the summary to the administrators are two things; the thresholds of passkeys left to the load test (D-199, D-220); "redacted" at an earlier *R* stated openly (CF-53); the insurer's report of 1 hour an open risk (D-242); a proposal's expiry stated (D-94); how an organisation asks its operator for an upgrade lies outside the system, in their agreement.

**Texts made precise:** the page of erasure leaves held values out of its action (FACT-18); switching machines is not a procedure on an organisation's folder, every door of the state showing "the standby not in step" until a new one is; an agent that proposed is told through its workflow's summary; "per hour" is per hour of the clock; an MCP answer of several actions is marked as an error when any is rejected.

**Gaps decided:**

1. **The layers kept** — the default reactions telling the administrators of a security summary (D-220) and of an operator's notice (D-241) used the capability mapping "e-mail a person" from System, against "a configuration module never uses a capability module" (D-89). **The kinds stay in System; the default reactions move to the capability layer**, beside that mapping. Without it a security summary is still on the administrators' "my list" (D-239).
2. **The system's own e-mails** — the operator's alarms (D-238) and the e-mail when writing is closed (D-240) — go through **the installation's sending service**, a setting of the operator ([C11](3-components/c11-doors-out.md#its-doors), door 6). The organisation's e-mails go through its own (D-209); with none set, a sending fails and is on "my list".
3. **While writing is closed** (D-240): **that organisation's reactions and doors out stop** — nothing new decided, nothing sent whose result cannot be recorded; they resume from where they were. **A message from outside is answered `writing_closed`**, its sender trying again. **The mark on reading says the data may be damaged.** **At reopening, the summary of the operator's procedure is the first action**, so the administrators are told.
4. **The first release named from the package** — release 1.2 cannot know 1.4 (D-235). **Every freeze record names the first release that reads every form version it uses**, from the table of sources, and the refusal reads it from the package.
5. **Rejection records at erasure** — their values are found **by entity and personal property**, not by an equal value (D-55): a mistyped phone is still the person's.
6. **Erasure by time** (D-229) — **one proposal per period, naming every person** (once per key and period, D-190); **"erase a person" takes one person or more**; one approval, one action.
7. **A package with a wrong signature is told at the first** (D-220): rare, and serious.
8. **The operator's notice** (D-240, D-241) — **entered through the operator's tools on the server**, recorded by the system entity; **recorded when writing opens again** if still in its time; the operator learns nothing of who received it, stated openly.
9. **A package holding one version not read is refused whole** (D-235).
10. **Installing a module version** (D-243) — **the whole preparation as rebuilding derived storage**; the clean-up holds nothing, with no bound.

**The consistency check:** every part closed by its own check (D-222, D-226, D-231, D-236, D-241, D-244); the texts of the gaps aligned in the components — base modules, the format, the module lifecycle, the write gate, the kernel, the doors in and out, reactions, identity — and §6; the notes of this section, used, removed; the open question of §2 answered by D-218 struck from the [README](../README.md). **Compared with the plan:** parts A – F and this closing; the widenings and changes each named in its part. **The cross-cutting section closed.**

## Open

No open question with an ID waits here.

*Answered:* Q-27, the authenticity of module packages — moved here from [§2](2-architecture.md#open) when this file was created (5 Dec 2026) — by D-218 ([Specification](#the-authenticity-of-module-packages)).

### Discussion plan

Agreed by Fareza on 5 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../CLAUDE.md) §8). The standard leaves software, storage, security, and access rights out of its scope (`00-principles.md` §2), so most choices here are the system's. **Security is added** to the topics first planned for this section, since five components handed their security questions here. Security and refusals first, since every other part touches them; performance targets last, since they are mostly decided already.

| Part | Main question | Taken from |
|---|---|---|
| **A. Security** | Who may attack what, and what does the system promise against each? *Its steps (D-217):* 1. the map of attackers — **decided (D-217)**; 2. the authenticity of module packages — **decided (D-218)**; 3. encryption at rest, backups, and raw access by those who run the servers — **decided (D-219)**; 4. watching attacks — failed passkeys and signatures, the technical log — **decided (D-220)**; 5. telling "not there" from "closed" — **decided (D-221)**; 6. **code of others — libraries**, at the level of principles, the tools in §5 — *a widening of the plan, named openly (D-217)* — **decided (D-222)**. **Closed (D-222)**; see [Specification](#security) | Q-27 — answered; the notes from [identity](3-components/c7-identity.md#closing), [the read gate](3-components/c12-read-gate.md), and [the doors in](3-components/c6-doors-in.md#closing) |
| **B. Refusals and errors** | One shape for every refusal and error, across components — what the caller is told, what is recorded, who is told. *Its steps (D-223):* 1. the inventory and one catalogue of codes — **decided (D-223)**; 2. the shape of the catalogue and trying again — **decided (D-224)**; 3. the language of messages — **decided (D-225)**; 4. the closing — the full list of codes, cases, and a consistency check — **closed (D-226)**. See [Specification](#refusals-and-errors) | — |
| **C. Personal data** | Erasure, the rights of the person the data is about, how long things are kept — beyond the seams of the kernel (D-42, D-55). *Its steps (agreed by Fareza, 5 Dec 2026):* 1. the inventory — what is decided, and where the holes are — **decided (D-227)**; 2. the rights of the person the data is about — seeing or exporting, correcting, erasing: what v1 builds, what is a module or a procedure — **decided (D-228)**; 3. how long things are kept — rejection records, file contents, the technical log, the security log: who sets it, and the default — **decided (D-229)**; 4. the address of origin in the technical log — **decided (D-230)**; 5. the closing — cases from several domains and a consistency check — **closed (D-231)**. See [Specification](#personal-data) | CONCEPT-20; the note from D-220 on the address of origin, taken into the [inventory](#the-inventory) |
| **D. Versions** | The versions of the system, of the module text format, and of the protocol between Unitis; *D-226:* **numbering the checks of the format**, which findings at freezing name. *Its steps (agreed by Fareza, 5 Dec 2026):* 1. the inventory — everything that has a version, and the holes — **decided (D-232)**; 2. the versions of the module text format — how a new version of a form is born, old documents, a system's form taken into the standard, and **numbering the checks** — **decided (D-233)**; 3. the versions of the system — releases and upgrading an installation, the formats of storage and export, the doors for clients, the catalogue of codes — **decided (D-234)**; 4. between Unitis — packages and messages when two Unitis differ in version — **decided (D-235)**; 5. the closing — cases from several domains and a consistency check — **closed (D-236)**; see [Specification](#versions). The compatibility promise of the standard ([decision 0059](../../uniti-standard/decisions/0059-compatibility-promise.md)) the starting point | — |
| **E. Observability** | The technical log, health measures, and who sees what. *Its steps (agreed by Fareza, 5 Dec 2026):* 1. the inventory — every signal that exists, who receives what, and the holes — **decided (D-237)**; 2. what the operator sees — the health of the installation, alarms, the technical log, and **the faults of the system** (from D-223) — **decided (D-238)**; 3. what the organisation sees — whether the lists spread across components need one place, and who is told — **decided (D-239)**; 4. the boundary between the two — signals that cross it without opening meaning to the operator — **decided (D-240)**; 5. the closing — cases from several domains and a consistency check — **closed (D-241)**; see [Specification](#observability) | D-223: who receives a fault of the system |
| **F. Performance targets** | Mostly decided in the joint session on storage and speed ([§6](6-implementation.md#reference-loads)); gathered here and checked for gaps. *Its steps (agreed by Fareza, 5 Dec 2026):* 1. the inventory — every target decided, in §6 and in the components, the paths of the components designed since with no target, and the risks still open — **decided (D-242)**; 2. targets for the paths with none — only where needed, every number an assumption measured in the load test — **decided (D-243)**; 3. the closing — cases from several domains and a consistency check — **closed (D-244)**; see [Specification](#performance-targets). **Every target is written in [§6](6-implementation.md#targets-and-failure-criteria)**, in its tables — one fact, one place; this part holds the inventory and the closing, and points there | — |
| **Closing** | A blind paper test and a consistency check — **closed (D-245)**; see [Specification](#closing-of-the-cross-cutting-section) | — |

**Boundary:** this section decides what crosses components; it does not reopen a component's decision unless a part names it openly as a change.

## Notes

None. *The duties gathered for part A and the notes handed over by the components were used by parts A – F and removed at the [closing](#closing-of-the-cross-cutting-section) (D-245).*
