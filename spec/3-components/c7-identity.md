# C7 — Identity

*Component file, started 28 Nov 2026. Its place in the system: [§2 Components](../2-architecture.md#components) (D-20) — recognises who comes (D-110). Its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1 and 2, step 2. Its place in the order of work, before the read gate: D-91, D-170.*

## Specification

What is already decided of identity elsewhere stays where it was decided — [§1 Users](../1-scope.md#users) (D-12), [§2](../2-architecture.md#identity-across-organisations) (D-17, D-26, D-27), and the places listed under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts below take it up.

### Concept and boundaries

*(D-172)* Root question: **who comes, and on whose behalf?** Every request from outside is bound to one entity in the right kernel before any judge acts. Its role in one sentence, sharpened from the boundary review (D-110): **identity keeps the credentials between the organisation and every party outside it** — both ways: recognising who comes, and proving the organisation to outside parties.

| Identity does | It does not (whose it is) |
|---|---|
| Recognises the client — an agent platform, an application, an outside system — and the person behind it (D-12) | Decide rights: what may be written (content in the Permissions base module, judged by C4, D-21, D-94) or read (C12, D-25, D-110) |
| Routes a request to the right organisation and kernel | Record facts: that a person joined, holds a role, or left is a fact in the kernel, through the write gate |
| Maps a login to an entity in each kernel (D-17) | Decide the kind of actor: whether an entity is a person, an agent, or an outside system is a fact about it in the kernel (`form/01` §2.4; D-94) |
| Marks whether a request comes from a person's own door — how, in [part B](#discussion-plan) | Limit the rate or size of requests: doors in (C6, D-110) |
| Issues and checks the one-time permission of an agent's task (D-26, D-83) | |
| **Keeps the vault**: the secrets for outside systems, per kind of kernel (D-27, D-57) | |

**Five disciplines**

1. **It knows who, never what they may do.** No business rule lives in identity. *D-178:* its own acts that grant or end access are kinds of action, judged by the write gate; identity carries them out only once recorded ([Closing](#closing)).
2. **It is never a source of testimony.** Its store holds only credentials and the map of logins — *D-178:* tokens only as fingerprints; everything with meaning is in the kernel.
3. **It fails closed.** A request not recognised is refused at the door, for a mechanism ([§2 main paths](../2-architecture.md#main-paths), rule 3).
4. **The system entity has no credential** (D-94), so no party outside can act as the system.
5. **It never depends on Community OS while running** (D-38); it moves with the organisation in a relocation and goes with a destruction (D-58).

**The vault stays in identity.** Secrets are credentials both ways: checking the signature of an incoming message, from Stripe for example, needs a secret from the same vault that doors out use to call outside. Doors out only deliver (D-110) and keep no secrets. *Answers the note of the boundary review* (7 Nov 2026).

**Personal data in identity is minimal.** Identity keeps only what authentication needs; a person's name and contacts live in the kernel as properties marked personal (CONCEPT-20, D-42). **Erasing a person's personal data also ends their login, its passkeys removed**, so that personal data does not stay in a second place that redaction cannot reach (seam 2 of [C1](c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction)). *D-178:* by one kind of action, "erase a person" ([Closing](#closing)).

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari records a quotation through a chat agent | ✓ Client: the agent platform; person: Sari; actor: the agent, on behalf of Sari; her rights come from content |
| 2 | Payments | Stripe sends a notice of payment | ✓ Client: an outside system, proved by a signature — checked with a secret from the vault. *Found:* the vault serves the way in too → the vault stays in identity |
| 3 | Subscriptions | A reaction records the monthly invoices | ✓ No login; actor: the system entity, which has no credential |
| 4 | Clinic | A doctor works in two clinics | ✓ Two entities, routed per organisation; *changed by D-174:* two logins, one per organisation |
| 5 | Conformance | An example of a module of the standard | ✓ No login; actor and approver as the example states them (D-88) |
| 6 | HR | An employee leaves | ✓ "Left" is a fact in the kernel; whether it ends the login is part E |

### A person's own door

*(D-173)* Root question: **how does the system know that an act was willed by that person, at that moment — not by software that holds the person's credential?** People reach v1 only through agents and applications built by others (D-11), and a button in such an application cannot prove that a person pressed it: the application can be driven by an agent. *Since D-246* people also work through Uniti's own shell — a client too, which software can drive alike, so this holds for it as well.

**Two levels.** The phrase "a door a person uses directly", used by earlier decisions, covers two different things:

| Level | Acts | What it proves |
|---|---|---|
| **1. Confirmation of will** | Approving a proposal, "at once" included, and giving or withdrawing an advance approval (D-21, D-94); freezing (D-165); installing (D-167); confirming an expected result (D-169); redaction (D-55); merging entities (D-96); approving an export or a destruction, and cancelling a destruction (D-41, D-58); *D-178:* every act of identity that grants or ends access — inviting, marking a client's kind, ending a login, issuing or revoking a key, entering or removing a secret, granting an operator's login — "take over", "erase a person", and a relocation | That the person, present at that moment, willed exactly this act |
| **2. A door for persons only** | "Check only" (D-98) | Only that the client is not an agent platform: an application registered as a person's own, not an agent's. Weaker; the risk accepted, since nothing is recorded |

**How a confirmation of will is made**

1. **On a small confirmation page served by the system itself**, never inside a client — the pattern of a login's consent page or a bank's "is this you?". The client that asks — an application or an agent — only hands the person a link to it. **A narrow exception to "people never interact with v1 directly"** ([§1 Users](../1-scope.md#users), D-11), named openly: the page confirms and shows no business display. *Since D-246* people work through the shell, and this page stays apart from it, served by identity.
2. **Presence proved by a passkey only** — a key on the person's device, used with a touch or a face (WebAuthn, an open standard). A passkey cannot be relayed through a chat, while a code can: an agent may ask "tell me the code" and use it itself. So **no code as a fallback**, by an authenticator application or by e-mail, which would also be one more kind of secret to keep. A person with no device that supports passkeys uses a physical security key.
3. **Bound to the content.** *D-178:* the person logs in with a passkey before anything is shown; a part closed to them refuses the confirmation. The page shows exactly what is confirmed, released by the read gate with that person as reader (I-B4); the confirmation carries **a fingerprint of what was shown**, is used once, and lives briefly — so "approve" cannot be swapped for another act. The approval is then recorded through the write gate as before (D-21), the person as actor.
4. **What must be seen is shown on the page**, not only in the client — the behaviour-change report and the list of outgoing effects before installing (D-23), what a redaction erases; *D-178:* also "does the condition still hold" (D-85) and "would be rejected now" (D-98), and the name of the organisation — so that no one confirms what they were never shown.
5. **The system sends no notices of its own.** The link is handed over by the client that asks — *D-178:* the system makes it, and it holds no secret, so content may carry it; telling an approver that something waits is content — a reaction and the mapping "e-mail a person" (D-86).
6. **A pattern followed, not a protocol adopted:** "a client asks, the person approves on their own device, bound to a message" is the shape of OpenID CIBA; v1 follows its shape without implementing the protocol. **Not adopted:** passkeys used across several domains (related origins — about five names at most, and browsers support them unevenly); an outside identity provider, which would be a large outside system to run, also on an organisation's own servers.

**What v1 builds for it:** one small page and one check of a passkey signature. Registering a passkey is part C, with the way of logging in.

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | An agent proposes an order; the manager approves | ✓ The link reaches the manager's phone; the page shows "order of 12 million to supplier X"; a touch confirms. The agent cannot press it |
| 2 | Sales | Sari's agent uses Sari's token to approve its own proposal | ✓ Refused: a token is not enough; the passkey is on Sari's phone |
| 3 | Organisation | An administrator installs application version 8 | ✓ The behaviour-change report is on the page. *Found:* the page grows with the report → point 4 |
| 4 | Clinic | A patient's personal data erased | ✓ The page shows what will be erased |
| 5 | Conformance | An example of a module of the standard | ✓ No confirmation; the approver only named (D-88) |
| 6 | Relocation | An organisation moves from the cloud to its own servers | *Found:* a passkey is bound to a domain name; a new domain means every person registers again → part E |

### Who comes

*(D-174)* Root question: **how does a request become "this client, this person, this entity, in this kernel"?** Answers Q-07.

**Fixed from outside:** the MCP specification requires OAuth for an MCP server reached over the internet — the agent sends the person to the server's own login page, the person logs in and allows the agent, the agent receives a token; the server publishes metadata naming its authorisation server; registering a client by a document at the client's own address is recommended (MCP authorization, 2025-11-25; checked 29 Nov 2026). *Checked again against the revision of 28 Jul 2026 (2 Dec 2026, D-200): the design holds* — registering by the client's document now preferred, dynamic registration deprecated; an authorisation server of the server's own and issuers per organisation allowed. Three details for the implementation: the authorisation answer names its issuer, which the client checks (RFC 9207); a token is checked to be meant for this server (resource indicators, RFC 8707); the metadata of the protected resource names the organisation's own authorisation server ([C6](c6-doors-in.md#mcp-tools)). So v1 has an OAuth authorisation server of its own — an outside one was not adopted (D-173, point 6).

1. **The mechanism:** OAuth, as MCP requires, with v1 as its own authorisation server **per organisation**; persons log in with a passkey; outside systems prove themselves by a signature, or a key issued by an administrator. A session resolves to the client, its kind, and the person's login; the login resolves to an entity through the map of the kernel asked.
2. **Persons log in with a passkey only — no password.** Identity keeps no password at all (D-172). **A login through an organisation's own provider (SSO) is not in v1**; it can be added later as another way to the same login page. A passkey is needed for confirmations anyway (D-173).
3. **One small set of pages:** the login page, the page "allow this application or agent", and the confirmation page (D-173). The narrow exception to D-11 covers all three; none shows a business display. *Since D-246* they stay identity's own, apart from the shell. *D-309:* they meet WCAG 2.2 AA and use the shell's technology; the short life of a confirmation follows WCAG's rule of timing, its length at implementation ([§5](../5-technology.md#closing-of-the-technology-section)).
4. **Logins live per organisation**, in its folder — with the vault, they move with a relocation and go with a destruction (D-58); Community OS sees none of them (D-38). **One login per organisation**, mapped to the person's entity in each kernel of that organisation — main and test; a scenario reads with its creator's rights (D-25). *Changes* "one login may be a different entity in each kernel it enters": **a person in two organisations has two logins**; their device keeps both passkeys.
5. **Every organisation has its own address**: a subdomain by default, or a domain of its own. Requests are routed by the address; **a token is bound to one organisation** and refused at any other. An organisation served under its own domain from the start keeps its passkeys through a relocation (part E). *D-178:* a passkey's scope is the organisation's address; each of its kernels has an address under it; every outside sender has an incoming address of its own.
6. **The kind of a client is set by an administrator, not by the client.** A client not yet known is treated as **an agent platform** — it fails closed; an administrator may mark a client as **a person's own application**, which may then use "check only" (D-173, level 2) — *D-178:* a kind of action recorded through the write gate. Clients register as MCP allows: by their document, or by an administrator in advance (for a network with no internet).
7. **The actor, by kind of client:**

| Client | Actor | On behalf of |
|---|---|---|
| A person's own application | The person | — |
| An agent platform | The agent entity of that client — which entity, in part D | The person logged in |
| An outside system | Its own entity, recognised by the setting that names it (D-81); *D-207:* it refers to the party it belongs to ([C6](c6-doors-in.md#closing)) | — |

8. **No request without an identity**, except the pages themselves, the metadata OAuth requires, and incoming messages proved by a signature.

**What v1 builds for it:** the pages above, the usual endpoints of an OAuth authorisation server, the check of a passkey — *D-300:* with the library `webauthn-rs` ([§5](../5-technology.md#specification)) — and a store of logins per organisation. A permissive Rust library exists (`oxide-auth` 0.5, MIT or Apache 2.0); whether it covers OAuth 2.1 is not confirmed — chosen in implementation.

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari connects Claude to Nusantara | ✓ Sent to Nusantara's login page; a passkey; "allow Claude"; the token holds only at Nusantara; actor the agent, on behalf of Sari |
| 2 | Clinic | A doctor works in two clinics | ✓ Two logins at two addresses; a token of clinic A refused at clinic B |
| 3 | Payments | Stripe sends a payment | ✓ The signature checked with a secret from the vault; actor Stripe's entity |
| 4 | Retail | A cashier application made by a developer | ✓ An administrator marks it a person's own application; it may use "check only" |
| 5 | Sales | Sari works in a test kernel | ✓ The same login, mapped to her entity in the test kernel |
| 6 | Organisation | An organisation on its own servers, with no internet | ✓ Agents from outside cannot reach it anyway; clients inside are registered by an administrator in advance |

Not in this part: how a person first registers a passkey — an invitation, the founder at birth — is part E; the agent's entity and the permission of a task are part D.

### Agents and outside systems

*(D-175)* Root question: **agents and outside systems are not persons — how are they recognised, and how is their authority bounded in time and by task?**

**Found:** every action of an agent names its task, limits are counted per task, and an agent never opens a task (D-95, point 2). If every MCP session opened a task of its own, an agent could **disconnect and connect again** to receive a new task with its limits back at zero.

1. **A chat task is one allowing.** A person opens a task on the page "allow this client" (D-174, point 3): the workflow, if any, and how long the task lives, within the workflow's limit "life of a task"; there the person may also give an advance approval for that one task (D-94). **The token lives as long as the task.** Connecting again uses the same task; when it ends, the agent's client sends the person back to that page, as OAuth does anyway. No new mechanism. *Changes* "every chat session within a workflow opens a task" (D-83, decision 8). *Accepted:* a person allows again whenever a task ends — how often is the workflow's setting.
2. **One agent entity per client per organisation** — for example "Claude at Nusantara". It is recorded through the write gate when the client is first allowed — *D-178:* for a woken agent's platform, when the workflow that names it is installed. Every action names on whose behalf it is done (D-26), so "what did Claude do for Sari" stays readable; the agent has no rights of its own — the person's rights ∩ the workflow (D-83, D-94). **Who may allow a client is content** in the Permissions base module; its default: every person, for themselves.
3. **A woken agent's permission is a token for that one task.** Identity issues it when the reaction's task is opened; C11 delivers it with the task — *D-178:* the token kept only as a fingerprint; its action after the task is refused at the door — with no business data (D-110); it holds only for that task, in that organisation, and ends with the task. The assumption of D-26 stays: if an agent platform cannot carry such a token into the agent's session, the fallback is a wider permission per workflow, with more risk. *Checked by D-212:* Claude Managed Agents cannot in one call; for such a platform identity issues **a key per workflow**, as in point 4b — by an administrator from a person's own door, kept as a fingerprint, revocable — **holding only for the open tasks of that workflow** ([C11](c11-doors-out.md#waking-agents)). *D-215:* every call under such a key names its open task, reads too; an action naming a task that has ended is rejected by the write gate at stage 3, its rejection record kept ([C11 closing](c11-doors-out.md#closing), point 3).
4. **An outside system proves itself in one of two ways:** (a) **a signature** by the sender's own scheme, from **a closed list of schemes** as mechanism — for example an HMAC with a time stamp, as Stripe signs — the scheme a sender uses being a setting of its mapping, the secret in the vault per kind of kernel (D-57); or (b) **a key issued by an administrator** from a person's own door (D-173, level 1), kept only as a fingerprint, revocable. No code for one provider. OAuth between systems is not in v1; it can be added later.

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari opens Claude in the morning | ✓ The page: "Claude, workflow sales assistant, 8 hours, quotations up to 5 million"; at noon Claude connects again, the same task |
| 2 | Sales | The agent tries to reset its limits by connecting again | ✓ The same task; a new one only through Sari |
| 3 | Inventory | The reorder reaction wakes the purchasing agent | ✓ The token holds only for its task and ends with it |
| 4 | Payments | Stripe sends a payment to a test kernel | ✓ The signature checked with the test key, kept per kind of kernel |
| 5 | Banking | A bank's API key leaks | ✓ An administrator revokes it from their own door; facts recorded before keep the bank as actor |
| 6 | Sales | Two persons use Claude | ✓ One agent entity; every action names on whose behalf; the rights always that person's ∩ the workflow |

Not in this part: the MCP tools per workflow — C6 (Q-13, *answered by D-200*, [MCP tools](c6-doors-in.md#mcp-tools)); the credentials to call outside systems — part F. *Q-35, whether an ended task still reads, answered by D-178: it reads nothing* ([Closing](#closing)).

### The life of an identity

*(D-176)* Root question: **how does a person get a login, lose or change a device, and leave — and how do logins go with an organisation that moves or ends?**

**Found:** the kernel's life cycle states that operator access "is an exception and must be visible to the organisation", its detail promised to the kernel's part E (D-41); the joint session on storage and speed did not decide it. A hole no one had answered, placed here.

1. **Joining by an invitation.** An administrator records the person as an entity through the write gate, as usual, then makes **an invitation**: a link used once, short-lived, bound to that entity, handed over by the administrator or sent through the mapping "e-mail a person" (D-86). The person registers a passkey on the system's page (D-173). **Who may invite is content** in the Permissions base module. **The founder** receives the first invitation when the organisation account is made (D-41, D-88) — *D-318, stale text fixed:* from the door "found an organisation" (D-295), not from Community OS. *Risk accepted:* a link caught by someone else — limited by its short life and single use; an administrator sees that it was used.
2. **Several passkeys per login** — a phone, a laptop, a physical key — allowed and advised, against lock-out. Adding a passkey needs one already registered.
3. **All passkeys lost:** an administrator makes a new invitation for the same entity; the old passkeys are revoked. **The last administrator lost:** recovery contacts record a recovery (D-54), and its result is an invitation; Community OS stays the last resort — *made precise by D-319* (§6, part A), since Community OS is a registry that writes in no kernel (D-311) and operators have no login (point 7):

   | | |
   |---|---|
   | **The last resort** | **A statement of recovery signed by the registry** with the key of names — "invite person X as administrator of organisation Y" — after the registry's official verification of who holds the name. It is **checked offline** at the installation, as a certificate of name (D-312), valid however it arrives. Its result is an invitation, recorded as a fact with its reason |
   | **The guard** | **A waiting period:** every login of the organisation and every recovery contact is told at once, and **any of them may cancel it** within the period; its length decided at implementation ([§6](../6-implementation.md#notes)) |
   | **An unregistered organisation** | **No last resort** — no registry knows it: only its administrators and recovery contacts, stated openly; it exists for trying (D-312) |
   | *Not chosen* | The operator of the installation — in the installation hosted by Uniti, a door behind every organisation there, against point 7; no last resort for any organisation — no door behind, but a small organisation with one administrator could be locked out for ever; a key of its own for statements of recovery — kept for v1 on the key of names, which the root can revoke, the waiting period guarding |
4. **Leaving: an administrator ends the login by an explicit act** on the confirmation page (D-173, level 1) — *D-178:* a kind of action through the write gate; the last administrator's login cannot be ended; what the person answered for is moved by "take over". The page shows **the handover list** — the approvals the person gave, the work they answer for, the versions they installed, their drafts (D-94, D-169) — computed from facts and released by the read gate. Ending a login also ends every token and every agent's task on that person's behalf. *Not chosen:* ending it automatically from a fact "left" in the kernel — identity would read content (discipline 1), and the handover list would be seen by no one. If the act is forgotten, the person is still closed by content, since their rights end with their role.
5. **Erasure:** the confirmed erasure of a person's personal data ends their login in the same act (D-172) — *D-178:* the kind "erase a person" — *D-245:* one person or more, for erasure by time [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section) —, showing the handover list — *D-228:* also its reach in groups by role, what is held by law, and the recipients of the person's values ([§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)).
6. **A relocation to another domain:** every person receives an invitation to register a passkey again — *D-178:* made by the relocation act itself; the map of logins stays. An organisation is advised to use a domain of its own from the start (D-174, point 5). **A destruction:** logins and the vault go (D-58).
7. **Operator access.** Those who run the servers **have no login in any organisation**. To read meaning they need **a login the organisation grants** — an invitation from an administrator, short-lived, recorded as facts — *D-178:* the login carrying an end — so their access is always seen and always by consent. Raw access to disks and backups cannot be prevented without encryption: §4 (security). *Made precise by D-219:* backups are encrypted per organisation; **on a running machine even encryption does not prevent raw access**, stated openly — every operator's procedure on an organisation's folder is told to its administrators, and the organisation may take its kernel to its own servers ([§4](../4-cross-cutting.md#backups-at-rest-and-raw-access)).

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Retail | A new employee at a shop | ✓ Recorded, invited, a passkey on their phone |
| 2 | Purchasing | The purchasing manager leaves | ✓ The login ended; the page shows two advance approvals and a workflow they answer for, handed to another person |
| 3 | Clinic | A doctor's phone is lost | ✓ Logs in with the laptop's passkey and revokes the phone's |
| 4 | Organisation | The only administrator dies | ✓ Two of three recovery contacts record a recovery; an invitation for a new administrator |
| 5 | Operations | A cloud operator is asked to look at a wrong report | ✓ An administrator invites the operator for two hours; the access is recorded |
| 6 | Clinic | A patient who also uses the portal asks for erasure | ✓ The erasure ends the login in the same act |

### The vault

*(D-177)* Root question: **secrets for outside systems — API keys, signing keys — must be usable by the machine, yet never leak. How?** **Kept:** the vault is identity's (D-27, D-172); content names a secret, never holds it; secrets per kind of kernel under the same name (D-57); the vault moves with a relocation and goes with a destruction (D-58); secrets never leave in an export (D-41); used by C11 to call out and by identity to check incoming signatures (D-172, D-175).

1. **Entered only on the confirmation page** (D-173, level 1), **never shown again** — not even to an administrator; a secret can only be replaced or removed. So a secret never passes through an agent or an application. Only its name, the kind of kernel, who entered it, and when are recorded as facts — never its value. **Who may enter a secret is content** in the Permissions base module.
2. **Backed up with the organisation's folder, encrypted by a key of the installation kept apart from that folder** — *D-178:* in a relocation, opened with the old key and closed with the new; it also holds the signing keys of the authorisation server — *D-218:* and **the organisation's key for signing its private modules** as their home ([§4](../4-cross-cutting.md#the-authenticity-of-module-packages)). A recovery after a failed disk restores the vault; a copy of the folder taken away does not open the secrets. Encryption of the rest stays as decided (D-153, row 8) — *D-219:* backups encrypted per organisation ([§4](../4-cross-cutting.md#backups-at-rest-and-raw-access)).
3. **Only secrets that are entered, in v1:** API keys, signing keys, the key of a Google service account. **Connections by OAuth outward** — a person pressing "allow Uniti" at Google or Slack — **are not in the core of v1**; they come with the showcase modules, after the core is stable (D-27).
4. **Replacing a secret** takes effect from the next use; no overlap of old and new in v1 — providers such as Stripe give the overlap on their side. **A secret missing or wrong:** C11 records the sending as failed and the responsible person is told (D-22, D-26).

**Tested on six cases** (29 Nov 2026):

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | An administrator enters Stripe's real key in the main kernel and its test key in a test kernel | ✓ One name, two values, never mixed |
| 2 | Studio | The Studio's agent builds a Stripe module and asks for the key | ✓ It cannot; it writes only the name "Stripe key", and an administrator enters the value on the page |
| 3 | Operations | A disk fails; the organisation is recovered | ✓ The vault restored from the backup with the installation's key |
| 4 | Security | A copy of an organisation's folder is stolen | ✓ The secrets cannot be read without the installation's key |
| 5 | Organisation | An organisation exports its data | ✓ No secret goes with it |
| 6 | Spreadsheets | Writing to Google Sheets | ✓ The service account's key entered as a secret; "allow" at Google comes later |

### Closing

*(D-178, 30 Nov 2026)* By the plan's closing: a blind paper test, a consistency check, and a comparison with the plan ([CLAUDE.md](../../CLAUDE.md) §8, rules 11 and 14).

**The blind paper test.** Eight cases, their expected results written before the test and hidden: an agent's proposal approved after its task ended; a person in two organisations at the wrong organisation's page; an administrator who leaves while answering for a workflow and having installed a version with reactions; a wrong signature, and a right one made with the main kernel's secret sent to a test kernel; "check only" before and after a client is marked; an operator, and a stolen copy of the folder; the erasure of a person with passkeys, an open chat task, and advance approvals; a relocation under a new domain. A fresh agent traced them by a copy of the specification with this file's tested cases removed, and the standard's normative text. **Every outcome was the expected one**, and every gap expected was found. It reported **28 findings**; two more texts left behind were found by the consistency check (passwords, where the login is now a passkey).

| Sort | Count | What was done |
|---|---|---|
| **Texts unclear or left behind**, the answer following the decisions | 9, and 2 of the check | Fixed in their places, marked D-178 — among them: a woken agent's action after its task is refused at the door, its token gone, while the gate's check of a live task stays (D-95); "removes" and "ends" a login made one; the list of acts of level 1 completed; "would be rejected now" and "does the condition still hold" shown on the page (D-98, D-85); a relocation is not an export for the vault; passwords in two older texts |
| **Gaps decided** | 14, in 5 groups | Below |
| **Promises** of components not designed | 5 | In their notes: C5 (who is told when a responsible person's login has ended), C6 (failed attempts, the incoming address per sender), C11 (the token of a woken agent's task), C12 (closed parts on the confirmation page and in the handover list); §4 below |

**The gaps decided:**

1. **Identity's own acts are judged by the write gate.** Discipline 1 said identity knows who, never what they may do — yet inviting, allowing a client, marking a client's kind, ending a login, issuing or revoking a key, entering or removing a secret, and granting an operator's login were only "an administrator's" or "content", with no judge named. **Every act that grants or ends access is a kind of action of the configuration layer, recorded through the write gate and judged by content** like any action; **identity carries it out only once it is recorded**. All are confirmations of will on the confirmation page (D-173, level 1), except allowing a client for oneself, made on the page "allow this client" with a passkey. So: **"always at least one administrator who can log in"** is content, and ending the last administrator's login is refused; every grant and end of access is a fact; a login granted to an operator **carries an end**, and identity ends it then; **the erasure of a person is one kind of action, "erase a person"** — it redacts their personal values (D-55) and ends their login in the same act, its passkeys removed. Identity reads only the facts of its own kinds, whose addresses its declaration names (D-84) — never a business fact such as "left" (D-176, point 4).
2. **The authority of a person who left or was erased.** Advance approvals — the installer's among them — stay in force, failing safely by content (D-94, case 5). **A kind of action "take over"**: a person with the right takes over another's advance approval of a module version, or their place as responsible person, with no new version — a confirmation of will. Ending a login, by leaving or by erasure, **always shows the handover list**, and never waits for it to be emptied.
3. **The confirmation link and woken agents.** **The system makes the link**; it names the organisation and what is confirmed, and **holds no secret**, so content may carry it, by e-mail for example (D-173, point 5). The person **logs in with a passkey before anything is shown**, then confirms with a second touch bound to the fingerprint of what was shown. **If any part of what is confirmed is closed to that person, the confirmation is refused** — no one approves what they cannot see, as a message with a part closed to its recipient is not sent (§2 main path 6). **The entity of a woken agent's platform** is recorded when the workflow that names it is installed. **The installer's advance approval covers recording the proposals of its workflows**, as their approver of record; approving what is proposed stays a person's act (D-21).
4. **Relocation and the credentials in identity's store.** **A relocation is a confirmation of will.** The vault is **opened with the old installation's key and closed with the new one's** while it moves; it moves beside the export, never in it (D-41). Under a new domain, **the invitations to register again are made by the relocation act itself**, since no one can log in at the new address before them. Allowing agents again and changing the address at outside systems are the organisation's procedure (I-S4). **Tokens are kept only as fingerprints**; **the signing keys of the authorisation server live in the vault** — so a stolen copy of the folder holds no credential that works.
5. **Addresses.** **A passkey's scope is the organisation's address**; **each kernel of the organisation has an address under it** — a test kernel at `test.<organisation address>` — using the same passkeys. **The confirmation page names the organisation.** **Every outside sender has an incoming address of its own**, so the sender is known before its signature is checked, and the mapping is chosen after.

**Q-35 answered: an ended task reads nothing.** The token lives as long as the task (D-175), so once a task has ended its agent cannot come in at all, to read or to act. The reading "closed", which the draft's two examples expected (D-137).

**Handed to §4 (security):** raw access to disks and backups, the encryption of backups at rest, and watching failed attempts of passkeys and signatures — *moved to §4 when its file was created (5 Dec 2026), and decided there* ([D-219](../4-cross-cutting.md#backups-at-rest-and-raw-access), [D-220](../4-cross-cutting.md#watching-attacks)).

**Compared with the plan:** every decision falls within parts A – F. Named as widening when proposed: none. The kinds of action of gaps 1 and 2 are added to the configuration layer, which may only grow (D-84). **Identity is closed.**

**Widened by C13** ([part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates), D-279, D-280): **one confirmation of will for a list of approvals**, every item shown, the fingerprint over the whole list; the official shell a person's own application from birth; the confirmations of review of a changed clause on the page of freezing.

## Open

No open question.

*Answered:* Q-07 (the authentication mechanism, and how a session is mapped to an acting entity), by D-174; Q-38 (how an owner name is made unique across the ecosystem), by D-312 — a signed certificate of name checked at founding ([§2](../2-architecture.md#community-oss-place-and-owner-names)).

### Discussion plan

Agreed by Fareza on 28 Nov 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../../CLAUDE.md) §8). The standard leaves security, access rights, and how to enter the system out of its scope (`00-principles.md` §2), so the choices here are the system's. **Boundary:** identity recognises who comes; it does not decide what they may do (content in the Permissions base module, judged by C4, D-21, D-94) or what they may read (C12, D-25, D-110); doors carry and never judge (C6, C11, D-110). **Touched only at its boundary:** the MCP tools and how an agent's identity limits them — Q-13, with C6 (*answered by D-200*); whether an ended task still reads — Q-35, C12 (*answered at the closing, D-178*); the authenticity of module packages — Q-27, §4 (security).

Part B was placed right after part A at Fareza's agreement: the safety of every approval, freezing, and installing rests on it.

| Part | Main question |
|---|---|
| **A. Concept, role, and boundaries** | **Decided (D-172)**; see Specification |
| **B. A person's own door** | **Decided (D-173)**; see Specification |
| **C. Who comes** | **Decided (D-174)**; see Specification |
| **D. Agents and outside systems** | **Decided (D-175)**; see Specification |
| **E. The life of an identity** | **Decided (D-176)**; see Specification |
| **F. The vault** | **Decided (D-177)**; see Specification |
| **Closing** | **Done (D-178)**; see [Closing](#closing) |

## Notes

### Duties already decided elsewhere

Gathered when this file was created, so that the discussion starts from them. Not new decisions.

| Duty | Where decided |
|---|---|
| Identity recognises the client and the person on whose behalf it acts; the users and their doors; ~~people never interact with v1 directly~~ — *changed by D-246:* they work through the shell | [§1 Users](../1-scope.md#users) (D-11, D-12) |
| Identity kept outside the kernel; it maps a session to the acting entity | [§2 Places of content and mechanisms](../2-architecture.md#places-of-content-and-mechanisms) (D-06) |
| The actor always taken from the login, never from the content of a request; the only exception an example kernel | [§2 Principles](../2-architecture.md#principles-and-invariants), I-S3 (D-21, D-88) |
| Its role and what it also owns: the list of organisations — *D-295:* an organisation added by the door "found an organisation", run by the operator ([C1](c1-kernel/02-boundaries-and-life-cycle.md)) — *D-312:* with its certificate of name, or marked unregistered ([§2](../2-architecture.md#community-oss-place-and-owner-names)) — and routing to the right kernel, the vault, secrets per kind of kernel, the vault and the login map moving with a relocation and going with a destruction | [§2 Components](../2-architecture.md#components) (D-20, D-27, D-57, D-58, D-110) |
| Every organisation keeps its own record of a person; linking across organisations out of v1 (*one login per organisation since D-174*) | [§2 Identity across organisations](../2-architecture.md#identity-across-organisations) (D-17, D-75) |
| Agents: an entity of their own; four roles; one task and a one-time permission per wake-up, the call carrying no business data; **approvals and freezing never through an agent's door** | [§2 Agents](../2-architecture.md#agents) (D-26, D-110, D-165) |
| Approval recorded by the approver from their own login; the proof of approval a closed list, through a door a person uses directly; four kinds of actor | [§2 Approval](../2-architecture.md#approval) (D-21); [C4 who acts](c4-write-gate.md#who-acts-and-approval) (D-94) |
| One organisation = one account = one main kernel; Community OS sees only the account, never people or logins | [C1 boundaries](c1-kernel/02-boundaries-and-life-cycle.md#what-one-organisation-is) (D-38) |
| Secrets per kind of kernel under the same name; the birth of the founder as administrator; recovery contacts, Community OS as last resort; relocation, destruction, operator access | [C1 boundaries and life cycle](c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) (D-41, D-54, D-57, D-58) |
| *Person*, *Agent*, outside system, and the system entity; *Task*; the administrator role and "always at least one administrator"; the founder's login mapped by identity at birth | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-85, D-88) |
| Every chat session within a workflow opens a task (*changed by D-175:* one allowing, one task); the one-time permission names its workflow and task | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| An outside system as the actor of its incoming messages | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| Freezing, installing, and confirming an expected result only from a person's own door | [C10](c10-module-lifecycle.md#freezing) (D-165, D-167, D-169) |
| Authentication follows common practice (*by a passkey since D-174*); the graph states who someone is and what they may do | [log, settled](../../log.md#settled--do-not-revisit) |

### From the architecture discussion

*Moved from [§2 Notes](../2-architecture.md#notes) when this file was created; what was decided removed at the closing (D-178).*

**Suggestion by Claude, not decided:** a person's record in each kernel can keep **identifiers from outside** — an e-mail address, an account ID, a tax number for an organisation — as ordinary properties. This needs no new mechanism or form, only a content convention, as ordinary systems do. It lets two organisations recognise each other when they exchange data, without sharing internal identifiers; and if v0.2 of the standard, or a digital identity across organisations, comes later, old records can be linked without being changed — which matters because a defined result may never change ([decision 0059](../../../uniti-standard/decisions/0059-compatibility-promise.md)).

- *(D-161)* The promises to this component from [the paper test across the main paths](../../appendix/main-paths-paper-test.md) are kept by parts C – F and the closing (D-174 – D-178).
