# C7 — Identity

*In short:* identity recognises **who comes** — a person, an agent, an outside system — **and on whose behalf**, and keeps the credentials between the organisation and every party outside it. It decides no rights. A person logs in **only with a passkey**; every act of will — approving, freezing, installing, granting or ending access — is **confirmed on the system's own page with a passkey**, bound to what was shown. Logins live per organisation; an agent works under one task, with a token that ends with it; the vault holds the secrets for outside systems, never shown again. Its place: [§2 Components](../2-architecture.md#components) (D-20); its steps on the paths: [§2 Main paths](../2-architecture.md#main-paths), paths 1 and 2, step 2.

## Specification

Duties of identity decided in other files: [Duties already decided elsewhere](#duties-already-decided-elsewhere).

### Concept and boundaries

*(D-172)* Root question: **who comes, and on whose behalf?** Every request from outside is bound to one entity in the right kernel before any judge acts. Its role in one sentence (D-110): **identity keeps the credentials between the organisation and every party outside it** — both ways: recognising who comes, and proving the organisation to outside parties.

| Identity does | It does not (whose it is) |
|---|---|
| Recognises the client — an agent platform, an application, an outside system — and the person behind it (D-12) | Decide rights: what may be written (content in the Permissions base module, judged by C4, D-21, D-94) or read (C12, D-25, D-110) |
| Routes a request to the right organisation and kernel | Record facts: that a person joined, holds a role, or left is a fact in the kernel, through the write gate |
| Maps a login to an entity in each kernel (D-17) | Decide the kind of actor: whether an entity is a person, an agent, or an outside system is a fact about it in the kernel (`form/01` §2.4; D-94) |
| Marks whether a request comes from a person's own door — see [a person's own door](#a-persons-own-door) | Limit the rate or size of requests: doors in (C6, D-110) |
| Issues and checks the one-time permission of an agent's task (D-26, D-83) | |
| **Keeps the vault**: the secrets for outside systems, per kind of kernel (D-27, D-57) | |

**Five disciplines**

1. **It knows who, never what they may do.** No business rule lives in identity. **Every act that grants or ends access** — inviting, allowing a client, marking a client's kind, ending a login, issuing or revoking a key, entering or removing a secret, granting an operator's login — **is a kind of action of the configuration layer, recorded through the write gate and judged by content** like any action; **identity carries it out only once it is recorded** (D-178). All are confirmations of will on the confirmation page ([a person's own door](#a-persons-own-door), level 1), except allowing a client for oneself, made on the page "allow this client" with a passkey. So **"always at least one administrator who can log in"** is content, and ending the last administrator's login is refused. Identity reads only the facts of its own kinds, whose addresses its declaration names (D-84) — never a business fact such as "left". *D-344:* **identity submits each of its acts and carries it out when the write gate answers "recorded"**; it keeps the position up to which it has carried acts out, and **after a crash catches up** from the evaluator's door "acts of identity" ([C3](c3-evaluator.md#the-evaluators-doors), door 14) — the evaluator stays the one follower of the kernel (D-109). Carrying out an act twice changes nothing.
2. **It is never a source of testimony.** Its store holds only credentials and the map of logins — tokens only as fingerprints (D-178); everything with meaning is in the kernel.
3. **It fails closed.** A request not recognised is refused at the door, for a mechanism ([§2 main paths](../2-architecture.md#main-paths), rule 3).
4. **The system entity has no credential** (D-94), so no party outside can act as the system.
5. **It never depends on Community OS while running** (D-38); it moves with the organisation in a relocation and goes with a destruction (D-58).

**The vault stays in identity.** Secrets are credentials both ways: checking the signature of an incoming message, from Stripe for example, needs a secret from the same vault that doors out use to call outside. Doors out only deliver (D-110) and keep no secrets.

**Watching** failed attempts of passkeys and signatures: [§4](../4-cross-cutting.md#watching-attacks) (D-220).

**Personal data in identity is minimal.** Identity keeps only what authentication needs; a person's name and contacts live in the kernel as properties marked personal (CONCEPT-20, D-42). **Erasing a person's personal data also ends their login, its passkeys removed**, so that personal data does not stay in a second place that redaction cannot reach (seam 2 of [C1](c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction)) — by one kind of action, "erase a person" (D-178; [the life of an identity](#the-life-of-an-identity), point 5).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari records a quotation through a chat agent | ✓ Client: the agent platform; person: Sari; actor: the agent, on behalf of Sari; her rights come from content |
| 2 | Payments | Stripe sends a notice of payment | ✓ Client: an outside system, proved by a signature — checked with a secret from the vault. *Found:* the vault serves the way in too → the vault stays in identity |
| 3 | Subscriptions | A reaction records the monthly invoices | ✓ No login; actor: the system entity, which has no credential |
| 4 | Clinic | A doctor works in two clinics | ✓ Two entities, routed per organisation; two logins, one per organisation (D-174) |
| 5 | Conformance | An example of a module of the standard | ✓ No login; actor and approver as the example states them (D-88) |
| 6 | HR | An employee leaves | ✓ "Left" is a fact in the kernel; ending the login: [the life of an identity](#the-life-of-an-identity), point 4 |

### A person's own door

*(D-173)* Root question: **how does the system know that an act was willed by that person, at that moment — not by software that holds the person's credential?** People reach v1 through clients — agents, applications built by others (D-11), and Uniti's own shell (D-246) — and a button in a client cannot prove that a person pressed it: any client can be driven by software.

**Two levels.** The phrase "a door a person uses directly" covers two different things:

| Level | Acts | What it proves |
|---|---|---|
| **1. Confirmation of will** | Approving a proposal, "at once" included, and giving or withdrawing an advance approval (D-21, D-94); freezing (D-165); installing (D-167); confirming an expected result (D-169); redaction (D-55); merging entities (D-96); approving an export or a destruction, and cancelling a destruction (D-41, D-58); every act of identity that grants or ends access — inviting, marking a client's kind, ending a login, issuing or revoking a key, entering or removing a secret, granting an operator's login — "take over", "erase a person", and a relocation (D-178) | That the person, present at that moment, willed exactly this act |
| **2. A door for persons only** | "Check only" (D-98) | Only that the client is not an agent platform: an application registered as a person's own, not an agent's. Weaker; the risk accepted, since nothing is recorded |

**How a confirmation of will is made**

1. **On a small confirmation page served by the system itself**, never inside a client — the pattern of a login's consent page or a bank's "is this you?". The client that asks — an application or an agent — only hands the person a link to it. **Apart from the shell** (D-246) and from every client: the page confirms and shows no business display; it is served by identity.
2. **Presence proved by a passkey only** — a key on the person's device, used with a touch or a face (WebAuthn, an open standard). A passkey cannot be relayed through a chat, while a code can: an agent may ask "tell me the code" and use it itself. So **no code as a fallback**, by an authenticator application or by e-mail, which would also be one more kind of secret to keep. A person with no device that supports passkeys uses a physical security key.
3. **Bound to the content.** The person logs in with a passkey before anything is shown, then confirms with a second touch bound to the fingerprint of what was shown. **If any part of what is confirmed is closed to them, the confirmation is refused** — no one approves what they cannot see, as a message with a part closed to its recipient is not sent ([§2](../2-architecture.md#main-paths), path 6) (D-178). The page shows exactly what is confirmed, released by the read gate with that person as reader (I-B4; [C12](c12-read-gate.md#its-doors), door 6); the confirmation carries **a fingerprint of what was shown**, is used once, and lives briefly — so "approve" cannot be swapped for another act. The approval is then recorded through the write gate (D-21), the person as actor. *D-354:* **a confirmed act is handed to its owner** — to the write gate, as the approval recorded, as identity submits its own acts (D-344); to the module lifecycle for freezing, installing, and confirming an expected result.
4. **What must be seen is shown on the page**, not only in the client — the behaviour-change report and the list of outgoing effects before installing (D-23), what a redaction erases, "does the condition still hold" (D-85), "would be rejected now" (D-98), and the name of the organisation (D-178) — so that no one confirms what they were never shown.
5. **The system sends no notices of its own.** The system makes the link, which holds no secret — *D-354:* identity makes it, at the request of the client through the doors in, naming the proposal or the act that awaits; the client that asks hands it over, and content may carry it (D-178). Telling an approver that something waits is content — a reaction and the mapping "e-mail a person" (D-86).
6. **A pattern followed, not a protocol adopted:** "a client asks, the person approves on their own device, bound to a message" is the shape of OpenID CIBA; v1 follows its shape without implementing the protocol. **Not adopted:** passkeys used across several domains (related origins — about five names at most, and browsers support them unevenly); an outside identity provider, which would be a large outside system to run, also on an organisation's own servers.
7. **A list of approvals in one confirmation** (D-279, D-280, [C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates)): every item shown, the fingerprint over the whole list. On the page of freezing, the confirmations of review of a changed clause are one confirmation.

**What v1 builds for it:** one small page and one check of a passkey signature. Registering a passkey: [the life of an identity](#the-life-of-an-identity), point 1.

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Purchasing | An agent proposes an order; the manager approves | ✓ The link reaches the manager's phone; the page shows "order of 12 million to supplier X"; a touch confirms. The agent cannot press it |
| 2 | Sales | Sari's agent uses Sari's token to approve its own proposal | ✓ Refused: a token is not enough; the passkey is on Sari's phone |
| 3 | Organisation | An administrator installs application version 8 | ✓ The behaviour-change report is on the page. *Found:* the page grows with the report → point 4 |
| 4 | Clinic | A patient's personal data erased | ✓ The page shows what will be erased |
| 5 | Conformance | An example of a module of the standard | ✓ No confirmation; the approver only named (D-88) |
| 6 | Relocation | An organisation moves from the cloud to its own servers | *Found:* a passkey is bound to a domain name; a new domain means every person registers again → [the life of an identity](#the-life-of-an-identity), point 6 |

### Who comes

*(D-174)* Root question: **how does a request become "this client, this person, this entity, in this kernel"?**

**Fixed from outside** (MCP authorization, revision of 28 Jul 2026; checked 2 Dec 2026, D-200): an MCP server reached over the internet uses OAuth — the agent sends the person to the server's own login page, the person logs in and allows the agent, the agent receives a token; the server publishes metadata naming its authorisation server; registering a client by its document at its own address is preferred, dynamic registration deprecated; an authorisation server of the server's own and issuers per organisation are allowed. Three details for the implementation: the authorisation answer names its issuer, which the client checks (RFC 9207); a token is checked to be meant for this server (resource indicators, RFC 8707); the metadata of the protected resource names the organisation's own authorisation server ([C6](c6-doors-in.md#mcp-tools)). So v1 has an OAuth authorisation server of its own; an outside one is not adopted (D-173, point 6).

1. **The mechanism:** OAuth, as MCP requires, with v1 as its own authorisation server **per organisation**; persons log in with a passkey; outside systems prove themselves by a signature, or a key issued by an administrator. A session resolves to the client, its kind, and the person's login; the login resolves to an entity through the map of the kernel asked.
2. **Persons log in with a passkey only — no password.** Identity keeps no password at all (D-172). **A login through an organisation's own provider (SSO) is not in v1**; it can be added later as another way to the same login page. A passkey is needed for confirmations anyway (D-173).
3. **One small set of pages:** the login page, the page "allow this application or agent", and the confirmation page (D-173). None shows a business display. They stay identity's own, apart from the shell (D-246); they meet WCAG 2.2 AA and use the shell's technology; the short life of a confirmation follows WCAG's rule of timing, its length at implementation (D-309, [§5](../5-technology.md#closing-of-the-technology-section)).
4. **Logins live per organisation**, in its folder — with the vault, they move with a relocation and go with a destruction (D-58); Community OS sees none of them (D-38). **One login per organisation**, mapped to the person's entity in each kernel of that organisation — main and test; a scenario reads with its creator's rights (D-25). **A person in two organisations has two logins**; their device keeps both passkeys.
5. **Every organisation has its own address**: a subdomain by default, or a domain of its own. Requests are routed by the address; **a token is bound to one organisation** and refused at any other. An organisation served under its own domain from the start keeps its passkeys through a relocation ([the life of an identity](#the-life-of-an-identity), point 6). **A passkey's scope is the organisation's address**; **each kernel of the organisation has an address under it** — a test kernel at `test.<organisation address>` — using the same passkeys; **every outside sender has an incoming address of its own**, so the sender is known before its signature is checked, and the mapping is chosen after (D-178).
6. **The kind of a client is set by an administrator, not by the client.** A client not yet known is treated as **an agent platform** — it fails closed; an administrator may mark a client as **a person's own application**, which may then use "check only" (D-173, level 2) — a kind of action recorded through the write gate (D-178). Clients register as MCP allows: by their document, or by an administrator in advance (for a network with no internet). **The official shell is registered as a person's own application from birth** (D-279, [C13 part H](c13-presentation/08-meeting-the-gates.md#meeting-the-gates)).
7. **The actor, by kind of client:**

| Client | Actor | On behalf of |
|---|---|---|
| A person's own application | The person | — |
| An agent platform | The agent entity of that client — see [agents and outside systems](#agents-and-outside-systems) | The person logged in |
| An outside system | Its own entity, recognised by the setting that names it (D-81); it refers to the party it belongs to (D-207, [C6](c6-doors-in.md#closing)) | — |

8. **No request without an identity**, except the pages themselves, the metadata OAuth requires, and incoming messages proved by a signature.
9. **Tokens and kernels** (D-343). **Access tokens are opaque**, kept only as fingerprints. **The shell is an OAuth client like any other** (I-B5), a person's own application (point 6); how it holds its token in the browser follows its security policy ([§5](../5-technology.md#closing-of-the-technology-section), D-309). A person's token holds in every kernel of the organisation where the login is mapped, the kernel chosen by the address; an agent's task token only in the kernel of its task. Each test kernel has an address of its own under the organisation's. **Failed passkeys:** identity counts them per login, the doors in per address of origin; the wait grows, never a lock ([C6](c6-doors-in.md#limits-of-mechanism), D-199). The lives of an invitation and of a person's token, logging out, and how the wait grows: numbers at implementation ([§6](../6-implementation.md#notes)).

**What v1 builds for it:** the pages above, the usual endpoints of an OAuth authorisation server, the check of a passkey — with the library `webauthn-rs` (D-300, [§5](../5-technology.md#specification)) — and a store of logins per organisation. A permissive Rust library exists (`oxide-auth` 0.5, MIT or Apache 2.0); whether it covers OAuth 2.1 is not confirmed — chosen in implementation.

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari connects Claude to Nusantara | ✓ Sent to Nusantara's login page; a passkey; "allow Claude"; the token holds only at Nusantara; actor the agent, on behalf of Sari |
| 2 | Clinic | A doctor works in two clinics | ✓ Two logins at two addresses; a token of clinic A refused at clinic B |
| 3 | Payments | Stripe sends a payment | ✓ The signature checked with a secret from the vault; actor Stripe's entity |
| 4 | Retail | A cashier application made by a developer | ✓ An administrator marks it a person's own application; it may use "check only" |
| 5 | Sales | Sari works in a test kernel | ✓ The same login, mapped to her entity in the test kernel |
| 6 | Organisation | An organisation on its own servers, with no internet | ✓ Agents from outside cannot reach it anyway; clients inside are registered by an administrator in advance |

How a person first registers a passkey: [the life of an identity](#the-life-of-an-identity), point 1. The agent's entity and the permission of a task: [agents and outside systems](#agents-and-outside-systems).

### Agents and outside systems

*(D-175)* Root question: **agents and outside systems are not persons — how are they recognised, and how is their authority bounded in time and by task?**

**Why:** every action of an agent names its task, limits are counted per task, and an agent never opens a task (D-95, point 2). If every MCP session opened a task of its own, an agent could **disconnect and connect again** to receive a new task with its limits back at zero.

1. **A chat task is one allowing.** A person opens a task on the page "allow this client" ([who comes](#who-comes), point 3): the workflow, if any, and how long the task lives, within the workflow's limit "life of a task"; there the person may also give an advance approval for that one task (D-94). **The token lives as long as the task.** Connecting again uses the same task; when it ends, the agent's client sends the person back to that page, as OAuth does anyway. No new mechanism. *Accepted:* a person allows again whenever a task ends — how often is the workflow's setting.
2. **One agent entity per client per organisation** — for example "Claude at Nusantara". It is recorded through the write gate when the client is first allowed; for a woken agent's platform, when the workflow that names it is installed (D-178). Every action names on whose behalf it is done (D-26), so "what did Claude do for Sari" stays readable; the agent has no rights of its own — the person's rights ∩ the workflow (D-83, D-94). **A client is the same client by its identifier** — the address of its document, or the identifier an administrator gave it; the agent entity's name comes from the client's document (D-343). **Who may allow a client is content** in the Permissions base module; its default: every person, for themselves. **The installer's advance approval covers recording the proposals of its workflows**, as their approver of record; approving what is proposed stays a person's act (D-21, D-178).
3. **A woken agent's permission is a token for that one task.** *D-354:* identity issues it **when the doors out deliver the waking** — a new token on each attempt, each ending with the task, so a retry after a crash gets a new one; C11 delivers it with the task, with no business data (D-110); identity keeps it only as a fingerprint (D-178). It holds only for that task, in that organisation, and ends with the task; an action after the task has ended is refused at the door. **A platform that cannot carry such a token into the agent's session** — Claude Managed Agents cannot in one call (D-212) — receives **a key per workflow**, as in point 4b: issued by an administrator from a person's own door, kept as a fingerprint, revocable, **holding only for the open tasks of that workflow** ([C11](c11-doors-out.md#waking-agents)). Every call under such a key names its open task, reads too; an action naming a task that has ended is rejected by the write gate at stage 3, its rejection record kept (D-215, [C11, waking agents](c11-doors-out.md#waking-agents)).
4. **An outside system proves itself in one of two ways:** (a) **a signature** by the sender's own scheme, from **a closed list of schemes** as mechanism — for example an HMAC with a time stamp, as Stripe signs — the scheme a sender uses being a setting of its mapping, the secret in the vault per kind of kernel (D-57); or (b) **a key issued by an administrator** from a person's own door (D-173, level 1), kept only as a fingerprint, revocable. No code for one provider. OAuth between systems is not in v1; it can be added later.

**An ended task reads nothing:** the token lives as long as the task, so once a task has ended its agent cannot come in at all, to read or to act (D-178).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Sales | Sari opens Claude in the morning | ✓ The page: "Claude, workflow sales assistant, 8 hours, quotations up to 5 million"; at noon Claude connects again, the same task |
| 2 | Sales | The agent tries to reset its limits by connecting again | ✓ The same task; a new one only through Sari |
| 3 | Inventory | The reorder reaction wakes the purchasing agent | ✓ The token holds only for its task and ends with it |
| 4 | Payments | Stripe sends a payment to a test kernel | ✓ The signature checked with the test key, kept per kind of kernel |
| 5 | Banking | A bank's API key leaks | ✓ An administrator revokes it from their own door; facts recorded before keep the bank as actor |
| 6 | Sales | Two persons use Claude | ✓ One agent entity; every action names on whose behalf; the rights always that person's ∩ the workflow |

The MCP tools per workflow: [C6](c6-doors-in.md#mcp-tools) (D-200). The credentials to call outside systems: [the vault](#the-vault).

### The life of an identity

*(D-176)* Root question: **how does a person get a login, lose or change a device, and leave — and how do logins go with an organisation that moves or ends?**

1. **Joining by an invitation.** An administrator records the person as an entity through the write gate, as usual, then makes **an invitation**: a link used once, short-lived, bound to that entity, handed over by the administrator or sent through the mapping "e-mail a person" (D-86). The person registers a passkey on the system's page (D-173). **Who may invite is content** in the Permissions base module. **The founder** receives the first invitation when the organisation is founded (D-41, D-88). *D-345:* **the door "found an organisation" is identity's** — it keeps the list of organisations — **a command on the server, run by the operator**, not a page: operators have no login (point 7), and v1 has no signing up (D-318). It asks for a certificate of name or founds unregistered (D-312), adds the organisation to the list, gives birth to its main kernel — *D-354:* it makes the kernel through the kernel's door 9, then asks the module lifecycle's door "the birth of a kernel" (D-353) —, maps the founder, and shows the founder's first invitation to the operator, who hands it over (D-295). *Stated openly:* the operator could use that invitation; the risk is the operator's raw access already stated (point 7), and the founder sees at once if the invitation was used. *Risk accepted:* a link caught by someone else — limited by its short life and single use; an administrator sees that it was used.
2. **Several passkeys per login** — a phone, a laptop, a physical key — allowed and advised, against lock-out. Adding a passkey needs one already registered. **Registering a passkey — from an invitation or added — and revoking one are recorded as facts of identity's own kinds**, through the write gate, the person as actor: so content knows who can log in, and an administrator sees that an invitation was used (D-343). **The person's device receives an opaque handle**; the name it shows is read through the read gate ([C12](c12-read-gate.md#its-doors), door 8), with the person as reader, when the passkey is registered, and never kept by identity (D-343).
3. **All passkeys lost:** an administrator makes a new invitation for the same entity; the old passkeys are revoked. **The last administrator lost:** recovery contacts record a recovery (D-54), and its result is an invitation. The last resort is the registry (D-319) — Community OS is a registry that writes in no kernel (D-311), and operators have no login (point 7):

   | | |
   |---|---|
   | **The last resort** | **A statement of recovery signed by the registry** with the key of names — "invite person X as administrator of organisation Y" — after the registry's official verification of who holds the name. It is **checked offline** at the installation, as a certificate of name (D-312), valid however it arrives. Its result is an invitation, recorded as a fact with its reason |
   | **The guard** | **A waiting period:** every login of the organisation and every recovery contact is told at once, and **any of them may cancel it** within the period; its length decided at implementation ([§6](../6-implementation.md#notes)) |
   | **An unregistered organisation** | **No last resort** — no registry knows it: only its administrators and recovery contacts, stated openly; it exists for trying (D-312) |
   | *Not chosen* | The operator of the installation — in the installation hosted by Uniti, a door behind every organisation there, against point 7; no last resort for any organisation — no door behind, but a small organisation with one administrator could be locked out for ever; a key of its own for statements of recovery — kept for v1 on the key of names, which the root can revoke, the waiting period guarding |
4. **Leaving: an administrator ends the login by an explicit act** on the confirmation page (D-173, level 1) — a kind of action through the write gate (D-178); the last administrator's login cannot be ended; what the person answered for is moved by "take over". The page shows **the handover list** — the approvals the person gave, the work they answer for, the versions they installed, their drafts (D-94, D-169) — computed from facts and released by the read gate ([C12](c12-read-gate.md#its-doors), door 7). *D-354:* **the list is shown, not confirmed**: its closed parts are marked "closed to you", and the confirmation is of ending the login (D-176, D-178). Ending a login also ends every token and every agent's task on that person's behalf. *Not chosen:* ending it automatically from a fact "left" in the kernel — identity would read content (discipline 1), and the handover list would be seen by no one. If the act is forgotten, the person is still closed by content, since their rights end with their role. **The authority of a person who left or was erased:** advance approvals — the installer's among them — stay in force, failing safely by content (D-94, case 5); **a kind of action "take over"** lets a person with the right take over another's advance approval of a module version, or their place as responsible person, with no new version — a confirmation of will. Ending a login, by leaving or by erasure, **always shows the handover list**, and never waits for it to be emptied (D-178).
5. **Erasure:** the kind of action "erase a person" (D-172, D-178) — for one person or more, for erasure by time (D-245, [§4](../4-cross-cutting.md#closing-of-the-cross-cutting-section)) — redacts their personal data and ends their login in the same act, showing the handover list, with its reach in groups by role, what is held by law, and the recipients of the person's values (D-228, [§4](../4-cross-cutting.md#the-rights-of-the-person-the-data-is-about)).
6. **A relocation is a confirmation of will** (D-178). **Under another domain**, every person receives an invitation to register a passkey again — made by the relocation act itself, since no one can log in at the new address before them; the map of logins stays. The vault moves as in [the vault](#the-vault), point 2. Allowing agents again and changing the address at outside systems are the organisation's procedure (I-S4). An organisation is advised to use a domain of its own from the start (D-174, point 5). **A destruction:** logins and the vault go (D-58).
7. **Operator access.** Those who run the servers **have no login in any organisation**. To read meaning they need **a login the organisation grants** — an invitation from an administrator, short-lived, recorded as facts, the login carrying an end (D-178) — so their access is always seen and always by consent. Backups are encrypted per organisation; **on a running machine even encryption does not prevent raw access**, stated openly — every operator's procedure on an organisation's folder is told to its administrators, and the organisation may take its kernel to its own servers (D-219, [§4](../4-cross-cutting.md#backups-at-rest-and-raw-access)).

**Tested on six cases:**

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
2. **Backed up with the organisation's folder, encrypted by a key of the installation kept apart from that folder**; in a relocation, opened with the old installation's key and closed with the new one's while it moves — beside the export, never in it (D-41, D-178). It also holds the signing keys of the authorisation server (D-178), **the organisation's key for signing its private modules** as their home (D-218, [§4](../4-cross-cutting.md#the-authenticity-of-module-packages)), and *D-354:* **the fingerprint key of the doors out, one per kernel**. **Identity signs as the home and computes the fingerprint of what was sent itself** ([its doors](#its-doors), doors 5 and 6); **these keys never leave the vault**. A recovery after a failed disk restores the vault; a copy of the folder taken away does not open the secrets. **Tokens are kept only as fingerprints** and the signing keys of the authorisation server live in the vault, so **a stolen copy of the folder holds no credential that works** (D-178). Backups are encrypted per organisation (D-153, row 8; D-219, [§4](../4-cross-cutting.md#backups-at-rest-and-raw-access)).
3. **Only secrets that are entered, in v1:** API keys, signing keys, the key of a Google service account. **Connections by OAuth outward** — a person pressing "allow Uniti" at Google or Slack — **are not in the core of v1**; they come with the showcase modules, after the core is stable (D-27).
4. **Replacing a secret** takes effect from the next use; no overlap of old and new in v1 — providers such as Stripe give the overlap on their side. **A secret missing or wrong:** C11 records the sending as failed and the responsible person is told (D-22, D-26).

**Tested on six cases:**

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Payments | An administrator enters Stripe's real key in the main kernel and its test key in a test kernel | ✓ One name, two values, never mixed |
| 2 | Studio | The Studio's agent builds a Stripe module and asks for the key | ✓ It cannot; it writes only the name "Stripe key", and an administrator enters the value on the page |
| 3 | Operations | A disk fails; the organisation is recovered | ✓ The vault restored from the backup with the installation's key |
| 4 | Security | A copy of an organisation's folder is stolen | ✓ The secrets cannot be read without the installation's key |
| 5 | Organisation | An organisation exports its data | ✓ No secret goes with it |
| 6 | Spreadsheets | Writing to Google Sheets | ✓ The service account's key entered as a secret; "allow" at Google comes later |

### Closing

*(D-178)* Closed by a blind paper test of eight cases, traced by a fresh agent from the specification alone — an agent's proposal approved after its task ended; a person in two organisations at the wrong organisation's page; an administrator who leaves while answering for a workflow and having installed a version with reactions; a wrong signature, and a right one made with the main kernel's secret sent to a test kernel; "check only" before and after a client is marked; an operator, and a stolen copy of the folder; the erasure of a person with passkeys, an open chat task, and advance approvals; a relocation under a new domain — every outcome as expected. The gaps it found are decided in the sections above, marked D-178.

### Build sheet

*Derived from the sections above and the files they link; no new decision.*

| | |
|---|---|
| **Doors it offers** | Fourteen numbered doors — to the doors in, the doors out, the module lifecycle, clients and people, and the operator: [its doors](#its-doors) |
| **Doors it uses** | **The graph (C2)**, doors 28 – 30: the outside systems and names of secrets a set needs, the workflow of a task, the concepts of actors ([C2 doors](c2-model-store/03-doors.md)). **The read gate (C12)**, doors 6 – 8: what the confirmation page and the handover list show, released with the person as reader, and a passkey's name ([C12](c12-read-gate.md#its-doors)); *D-355:* door 14, the record of releases, for the recipients shown on the page that erases a person (stage 8). **The write gate (C4):** an act confirmed on the page is recorded through it (D-21) — *D-354:* handed to it as the approval recorded. **The evaluator (C3)**, door 14: the acts of identity recorded since its position (D-344). **The kernel (C1)**, door 9: the birth of a main kernel at founding, relocation, destruction ([C1 doors](c1-kernel/04-doors.md#doors)). *D-354:* **The module lifecycle (C10):** its door "the birth of a kernel", after the kernel is made at founding (D-353); a confirmed act of freezing, installing, or confirming an expected result handed to it |
| **What it keeps** | **Per organisation, in its folder:** the logins and their passkeys; the map of logins to entities per kernel; tokens and issued keys only as fingerprints; the vault — secrets per kind of kernel, the signing keys of the authorisation server, the organisation's key for signing its private modules, the fingerprint key of the doors out, one per kernel (D-354) — encrypted by a key of the installation kept outside every organisation's folder and its backups, its own copy recorded on the sheet of keys ([§6](../6-implementation.md#the-maintainers-handbook), D-315; D-343). **Per installation:** the list of organisations, each with its certificate of name or marked unregistered. **Never** a password, nor a name or contact — those are properties in the kernel |
| **Kinds of action it owns** | Of the configuration layer, carried out only once recorded (D-178): invite; register or revoke a passkey (D-343); allow a client; mark a client's kind; end a login; issue or revoke a key; enter or remove a secret; grant an operator's login; take over; erase a person |
| **Codes of refusal** | `not_recognised`, `person_door_only`, `slowed`, `confirmation_closed` ([§4, the catalogue of codes](../4-cross-cutting.md#the-catalogue-of-codes)) |
| **Stages** ([§6](../6-implementation.md#stages)) | *D-343:* **1** — founding, invitations, passkeys, agents' login, marking a client's kind, the confirmation page for one act (D-341), and the vault holding the organisation's key made at founding (D-218); **3** — one confirmation for a list, ending a login, take over; **4** — secrets entered, incoming signatures, issued keys, woken agents' tokens; **5** — certificates of name and statements of recovery; **8** — relocation, erasure, an operator's login. The handover list grows with the stages |
| **Tests** | The cases of every section above, and the eight cases of the [closing](#closing). No example of the standard logs in (D-88) |

#### Its doors

*(D-352)* Derived from the sections above and the texts of their callers; no new decision. Where a text is silent: "not stated".

| # | Door | Callers | Given → answered | First built in stage | From |
|---|---|---|---|---|---|
| | ***To other components*** | | | | |
| 1 | **Recognise a request** | C6, for every request except the pages, the metadata OAuth requires, and messages proved by a signature ([who comes](#who-comes), point 8). Its answer is carried by C6: to the write gate as who acts — received, not established (I-S3; [C1 content](c1-kernel/03-content.md)) — and to the read gate as the reader (D-172) ([§2 main paths](../2-architecture.md#main-paths), paths 1, 2 and 7, step 2); to C6's own limits, the client and the login ([C6](c6-doors-in.md#limits-of-mechanism)) | The request's address — organisation and kernel — and its credential: an access token, or a key issued by an administrator → the organisation, the kernel, the client and its kind, the person's login, the entity that acts, and for an agent its task and on whose behalf (D-343); under a key per workflow, the task the call names, judged open by the write gate and the read gate (D-215). Or `not_recognised`: no valid token or key, a token of another organisation, a task's token ended. The client's kind answers `person_door_only` at a door for persons only — "check only" (D-173, level 2) | 1; keys issued by an administrator and woken agents' tokens, 4 | D-172, D-174, D-175, D-178, D-343 |
| 2 | **Check the signature of a message from outside** | C6, at a sender's incoming address ([C6](c6-doors-in.md#messages-from-outside)) | The incoming address, which names the sender before anything is read, and the message with its headers → the sender's entity as actor; or `not_recognised`. The scheme from a closed list, a setting of the sender's mapping; the secret from the vault, of the kernel's kind (D-57) | 4 | D-174 point 5, D-175 point 4a, D-178 |
| 3 | **A secret for one call** | C11, for every call of an outgoing mapping, and the password of the organisation's sending service ([C11](c11-doors-out.md#channels-and-the-shape-of-a-call)) | The kernel and the name of a secret → its value, for that kernel's kind, used for one call and not kept. None registered for the kernel's kind: C11 records the sending failed, `secret_missing` | 4 | D-57, D-177, D-208, D-209 |
| 4 | **The token of a woken agent's task** | C11, filling the field `task_token` of a wake mapping, way a ([C11](c11-doors-out.md#waking-agents)) | A task opened by a reaction → a token holding only for that task, in its kernel, ending with the task; identity keeps only its fingerprint. *D-354:* **issued when the doors out deliver the waking** — a new token on each attempt, each ending with the task; so a retry after a crash gets a new one | 4 | D-175 point 3, D-178, D-212, D-354 |
| 5 | **The fingerprint of what was sent** | C11, for the result of a message sent ([C11](c11-doors-out.md#delivering-once), point 7) | The message as it left → its fingerprint, made with a key of the kernel's own. *D-355:* **over the canonical form of the released content** — the fields as the decision fixes them, the path and the method, or for e-mail the subject, text, and recipient — **without the token and the headers of transport**, so that a message produced again compares equal. *D-354:* **identity computes the fingerprint**; the key, one per kernel, is kept in the vault ([the vault](#the-vault), point 2) and never handed out | 4 | D-211, D-354, D-355 |
| 6 | **Sign as the home** | C10, for a private module: every frozen version with its freeze record, and the owner's statements "deprecated" and "withdrawn" ([§4](../4-cross-cutting.md#the-authenticity-of-module-packages)) | What is signed → its signature by the organisation's key, kept in the vault ([the vault](#the-vault), point 2). *D-354:* **identity signs; the key never leaves the vault** | 5; the key made at founding, 1 | D-177, D-218, D-313, D-354 |
| | ***To clients and people*** | | | | |
| 7 | **The authorisation server** | Clients — agent platforms, applications, the shell (I-B5) — through C6 | The usual endpoints of an OAuth authorisation server, one per organisation, and the metadata OAuth requires; a client registered by its document or by an administrator in advance → access tokens, opaque, bound to one organisation; the issuer named in the answer (RFC 9207); a token checked to be meant for this server (RFC 8707) | 1 | D-174, D-200, D-343 |
| 8 | **The login page** | People, sent by a client; carried by C6 | A passkey → the person's login; a failed passkey counted per login, the wait growing, `slowed`, never a lock | 1 | D-174, D-178, D-199 |
| 9 | **The page "allow this client"** | People, sent by a client | The client, the workflow if any, the life of the task within the workflow's limit, an advance approval for that one task → the client allowed, a chat task opened — the same task when connecting again — and a token living as long as the task; the agent entity recorded at the first allowing | 1 | D-175 points 1 – 2, D-178 |
| 10 | **Registering a passkey** | People: from an invitation link, or adding one with a passkey already registered | An invitation used once, or a registered passkey → a passkey registered, a fact of identity's own kinds, the person as actor; the device given an opaque handle, its name read through the read gate | 1 | D-176 points 1 – 2, D-343 |
| 11 | **A link to confirm** | The client that asks — the shell, an agent, a card in MCP Apps — hands it to the person ([C14](c14-web-shell.md), [C13 channels](c13-presentation/09-channels.md#channels)); for the acts of level 1 of C4, C10, and the life cycle of C1 | One act, or a list of approvals → a link to the confirmation page, holding no secret. *D-354:* **identity makes it, at the request of the client, through the doors in**, naming the proposal or the act that awaits | 1; for a list, 3 | D-173 point 5, D-178, D-280, D-341, D-354 |
| 12 | **The confirmation page** — a person's own door, level 1 | People. Used for every act of level 1 ([a person's own door](#a-persons-own-door)): approvals checked by C4 ([C4](c4-write-gate.md#who-acts-and-approval)); freezing, installing, and confirming an expected result for C10 ([C10](c10-module-lifecycle.md#freezing)); export, destruction, redaction, merging; identity's own acts | The act or the list, with what must be seen, released by the read gate with the person as reader → after a login, a second touch bound to the fingerprint of what was shown, used once, short-lived; or `confirmation_closed` when a part is closed to the person. An approval is then recorded through the write gate, the person as actor (D-21). *D-354:* **a confirmed act is handed to its owner** — to the write gate, as the approval recorded (as for identity's own acts, D-344); to the module lifecycle for freezing, installing, and confirming an expected result. The handover list on the page that ends a login is shown, not confirmed (D-354) | 1, one act; 3, a list | D-173, D-178, D-279, D-280, D-341, D-354 |
| | ***To the operator and the registry*** | | | | |
| 13 | **Found an organisation** | The operator, a command on the server — not a page | A certificate of name, or none for an organisation founded unregistered → the organisation added to the list, its main kernel born — made through the kernel's door 9, then the module lifecycle's door "the birth of a kernel" (D-353, D-354) —, the founder mapped, the founder's first invitation shown to the operator, who hands it over | 1, unregistered; certificates of name, 5 | D-295, D-312, D-345 |
| 14 | **A statement of recovery** | Valid however it arrives; *D-354:* who brings it in is decided at implementation ([§6, the list](../6-implementation.md#notes)) | A statement signed by the registry with the key of names → checked offline; after a waiting period in which every login and recovery contact is told and any may cancel, an invitation, recorded as a fact with its reason | 5 | D-319 |

**Not doors it offers:** identity's own acts are submitted to the write gate and carried out when recorded, caught up after a crash from the evaluator's door 14 (D-344); what the confirmation page and the handover list show, and the name a passkey shows, are asked of the read gate.

## Open

No open question.

## Notes

### Duties already decided elsewhere

Where duties of identity were decided outside this file. Not new decisions.

| Duty | Where decided |
|---|---|
| Identity recognises the client and the person on whose behalf it acts; the users and their doors; people work through the shell (D-246) | [§1 Users](../1-scope.md#users) (D-11, D-12) |
| Identity kept outside the kernel; it maps a session to the acting entity | [§2 Places of content and mechanisms](../2-architecture.md#places-of-content-and-mechanisms) (D-06) |
| The actor always taken from the login, never from the content of a request; the only exception an example kernel | [§2 Principles](../2-architecture.md#principles-and-invariants), I-S3 (D-21, D-88) |
| Its role and what it also owns: the list of organisations — each added by the door "found an organisation", run by the operator (D-295, [C1](c1-kernel/02-boundaries-and-life-cycle.md)), with its certificate of name or marked unregistered (D-312, [§2](../2-architecture.md#community-oss-place-and-owner-names)) — and routing to the right kernel, the vault, secrets per kind of kernel, the vault and the login map moving with a relocation and going with a destruction | [§2 Components](../2-architecture.md#components) (D-20, D-27, D-57, D-58, D-110) |
| Every organisation keeps its own record of a person; linking across organisations out of v1; one login per organisation (D-174) | [§2 Identity across organisations](../2-architecture.md#identity-across-organisations) (D-17, D-75) |
| Agents: an entity of their own; four roles; one task and a one-time permission per wake-up, the call carrying no business data; **approvals and freezing never through an agent's door** | [§2 Agents](../2-architecture.md#agents) (D-26, D-110, D-165) |
| Approval recorded by the approver from their own login; the proof of approval a closed list, through a door a person uses directly; four kinds of actor | [§2 Approval](../2-architecture.md#approval) (D-21); [C4 who acts](c4-write-gate.md#who-acts-and-approval) (D-94) |
| One organisation = one account = one main kernel; Community OS sees only the account, never people or logins | [C1 boundaries](c1-kernel/02-boundaries-and-life-cycle.md#what-one-organisation-is) (D-38) |
| Secrets per kind of kernel under the same name; the birth of the founder as administrator; recovery contacts; relocation, destruction, operator access | [C1 boundaries and life cycle](c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) (D-41, D-54, D-57, D-58) |
| *Person*, *Agent*, outside system, and the system entity; *Task*; the administrator role and "always at least one administrator"; the founder's login mapped by identity at birth | [C2 base modules](c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package) (D-85, D-88) |
| A chat task is one allowing (D-175); the one-time permission names its workflow and task | [C2 agent workflows](c2-model-store/10-agent-workflows.md#agent-workflows) (D-83) |
| An outside system as the actor of its incoming messages | [C2 mappings](c2-model-store/08-mappings.md#mappings) (D-81) |
| Freezing, installing, and confirming an expected result only from a person's own door | [C10](c10-module-lifecycle.md#freezing) (D-165, D-167, D-169) |
| Authentication by a passkey (D-174); the graph states who someone is and what they may do | [log, settled](../../log.md#settled--do-not-revisit) |

### From the architecture discussion

**Suggestion by Claude, not decided:** a person's record in each kernel can keep **identifiers from outside** — an e-mail address, an account ID, a tax number for an organisation — as ordinary properties. This needs no new mechanism or form, only a content convention, as ordinary systems do. It lets two organisations recognise each other when they exchange data, without sharing internal identifiers; and if v0.2 of the standard, or a digital identity across organisations, comes later, old records can be linked without being changed — which matters because a defined result may never change ([decision 0059](../../../uniti-standard/decisions/0059-compatibility-promise.md)).
