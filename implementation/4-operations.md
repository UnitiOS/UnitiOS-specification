# Operations

*In short:* this file holds how Uniti's own installations are run, and who holds which key. The root key is kept offline on two hardware security keys, one in a sealed custody, and the working keys the system's owner holds on a third (D-381); the key of releases is held by the system's owner, *D-371:* as is the key of the home of the base modules until Community OS takes it over, and builds for the preview are signed by a working key of CI (D-303, D-305, D-314). A release is built twice, on CI and on a clean machine apart, and signed only if the two are equal (D-308). Security releases, the review of libraries, backups off the machine, and notices to the operator are carried out as below (D-328 – D-331); a second person guards against the system's owner's absence (D-332), and what cannot be made again is written down when made (D-315).

## Keys and releases

The chain of signatures every installation checks — the root, the working keys, what each may sign, and what an installation does when a key is revoked — is in [§5](../spec/5-technology.md#the-chain-of-signatures) (D-303, D-307). Here is who holds them.

*(D-303)* **Holding the keys.**

| | |
|---|---|
| **The root key** | **Offline, on two hardware security keys kept in two places** — one of them in a sealed custody, its PIN sealed apart ([the second person](#the-second-person), D-332) —, used rarely: only to certify the working keys and to revoke them |
| **The working keys** | **Community OS's key for the community modules, in its vault** (as D-218); **the key of the system's releases, held by the system's owner**; **the key of names** — who holds it: D-314, below; *D-371:* **the key of the home of the base modules** — who holds it: below; **the working key of CI**, for the preview only (D-305) |
| **Its cost** | *D-381:* three hardware security keys; a small ceremony whenever a working key is replaced |

*(D-381)* **Three hardware security keys, the root apart from the working keys.**

| | |
|---|---|
| **Two keys hold the root only** | The same root on both; each used only on a machine kept offline, to certify and to revoke |
| **A third key holds the working keys the system's owner holds** | The key of releases, the key of names (D-314), and the key of the home of the base modules (D-371). It is used day by day, on a machine that is online — from stage 1 for every version of `uniti-base` |
| **If the third key is lost** | The root revokes its working keys and certifies new ones (D-307); it needs no copy |
| *Why* | Were the working keys on a key of the root, the root would be plugged into an online machine at every signing of the base modules — against a root kept offline and used rarely (D-303) |
| *Not chosen* | Two keys, the working keys on one of the root's — one key less, the root weakened |

*(D-314)* **Who holds the key of names**, with D-312.

| | |
|---|---|
| **Until Community OS is live** | **Held by the system's owner, on a hardware security key**, as the key of releases. Few organisations are founded in production then — at first Uniti alone |
| **When Community OS is live** | The root certifies **a new key of names in Community OS's vault**; the key of names the system's owner held is **retired, not revoked**, so the certificates it issued stay valid |
| *Not chosen* | The key of names in the vault of the organisation Uniti from the start — easier, but on a server that is online, the weakness that took the root offline (D-303) |

*(D-371)* **The key of the home of the base modules**, a working key with its own purpose, on the pattern of the key of names (D-316). What it may sign: [§5](../spec/5-technology.md#the-chain-of-signatures).

| | |
|---|---|
| **Made** | **In stage 0**, beside CI's working key; certified by the root for the base modules only; written on the sheet of the keys (D-315) |
| **Until Community OS is built** | **Held by the system's owner, on a hardware security key**, as the key of names (D-314). **From stage 1 it signs every version of `uniti-base`**, frozen at build time with its freeze record — the system's owner named as who froze and who confirmed each expected result ([C2 base modules](../spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)) |
| **When Community OS is built** | **Community OS takes it over as the signer of `uniti-base`**; every version signed before stays valid |
| *Not chosen* | The release's signature, then the base modules frozen again when the kernel of Uniti is born — that kernel cannot sign its own birth package; the base modules as part of the release — exports carrying them with no home's signature |

*(D-305)* **Two kinds of release**, so that the preview is installed by itself while the key of releases stays in the system's owner's hands (D-303). What each is trusted by: [§5](../spec/5-technology.md#releases).

| Kind | Signed by |
|---|---|
| **A build for the preview** | **A working key of CI**, certified by the root **for the preview only**; made by itself at every merge, installed by pull within minutes ([explore: running](../explore/running.md#cicd)). *D-376:* **in stages 1 – 8 it also signs the community modules the preview's tests need**, gone with its reset (D-317) |
| **A release** | **The system's owner, with the key of releases on a hardware security key**, once it is built twice (D-308, below) |

| | |
|---|---|
| **Why** | The working rhythm of the agents and the system's owner's supervision through results kept; a CI broken into reaches only the preview, which may be reset; what reaches production and organisations bears only the system's owner's signature. One more working key of D-303, of narrow reach |
| **Not chosen** | Every build signed by the system's owner — the strictest, but a touch of the hardware key after every build slows the agents' work; the key of releases kept in CI — against D-303: a CI broken into would reach every installation |

*(D-308)* **A release is built twice.** CI builds it; **a second, clean machine apart builds it again from the same source**; **The system's owner signs only if the fingerprints of the two are equal.** The build made reproducible in implementation. Builds for the preview stay as D-305.

*Why:* a signature proves where a release comes from, not what it holds; a CI broken into would otherwise reach production with the system's owner's signature. Releases are few, and the check is mechanical — supervision through results. *Not chosen:* building only on the system's owner's machine — the machine becomes the target, and the system's owner runs the builds; signing what CI built, the risk stated — production resting wholly on CI.

## Uniti's own installations

Root question: **how are the mechanisms already decided — signed releases built twice (D-305, D-308), backups encrypted and copied continuously (D-154, D-219), alarms sent by the system itself (D-238) — carried out for Uniti's own installations, and what happens when the system's owner is away?**

*(D-328)* **Security releases.** What an operator sees — the private way of reporting, the notice, the signed list of releases fetched once a day — is in [§5](../spec/5-technology.md#releases). How a fix is released:

| | |
|---|---|
| **The release** | **An ordinary release of fixes**, built twice and signed by the system's owner (D-308). **No short way**: a short way would itself be a weakness |

*(D-329)* **Who reviews an update of a library.** The system's owner supervises through results, not code, and an agent does not judge its own work, so **a separate session of an agent reviews it**, by a fixed list: why the update, its notes of changes; the libraries it brings in; its licence and scripts of installing; new reach to files, the network, or code not checked as safe; known advisories. **Its report is attached to the request to merge**, and the system's owner approves the merge from the report, as for every change. **The libraries of cryptography and of passkeys are always marked** in the report. It is part of the path of [change control](3-testing.md#change-control) for an update of a library.

*(D-330)* **Backups off the machine.**

- **A store of objects at a provider other than the machines'**, so that one account or one provider in trouble does not take both. The provider and its country chosen and checked in phase 0, before buying ([its list](2-stages.md#matters-decided-at-implementation)).
- **The preview is backed up from phase 2**, since Community OS is built there and its content is real work; before, it may be reset (D-318).
- **Recovery tried once before production** (D-315), **then tried again automatically and regularly** on a machine for the purpose; how often, at implementation.

*(D-331)* **Notices to the operator.** A server wholly down cannot send its own alarm. **Installations may watch each other's address of health**, the addresses a setting of the operator, and **raise an alarm when one falls silent** ([C11](../spec/3-components/c11-doors-out.md#its-doors), door 8) — no outside service; **the preview and production watch each other**. **Alarms reach the system's owner two ways**, e-mail and a webhook to their phone (D-238, point 2; [C11](../spec/3-components/c11-doors-out.md#its-doors), doors 6 – 7), so that an alarm arrives when e-mail is what failed. A silent installation is an alarm in the list of D-238 ([§4](../spec/4-cross-cutting.md#what-the-operator-sees)).

## The second person

*(D-332)* **A second person.** While the system's owner is the only operator and the only holder of the root, their long absence would leave production with no operator and the root unusable. **One of the two hardware keys of the root is kept in a sealed custody** — a place or a person the system's owner trusts — **its PIN sealed apart, with another person**, together with the sheet of the keys (D-315). **No one else holds daily access**, and the key cannot be used without both. Who, and where, are only on the sheet, **never a secret** written there. *Not chosen:* no second person until there is a team — the risk stated openly; a second operator now — full access to one more person from the start.

## The maintainer's handbook

*(D-315)* Root question: **the keys, the vault, the credentials, and the mechanisms must not rest on the system's owner's memory alone — when, and how, are they written down?**

| | |
|---|---|
| **The handbook** | Two layers — **understanding** (how the system works, in plain words) and **doing** (procedures step by step: keys, the vault, backup and recovery, releases, incidents) — **written after implementation, from the system that runs**, not from assumptions |
| **During implementation** | The coding agents are its main users, and **the specification is their understanding**; no handbook is written |
| **The exception** | **What is made during implementation and cannot be made again is recorded when it is made**, as a short sheet, not a book: when a key is made — what was made, where every copy is kept, who knows; **never a secret**; when production starts — how to restore from a backup, **tried at least once** |
| *Not chosen* | Written during the stages — procedures on tools that do not exist yet, written again later; no exception — the keys and recovery only in the system's owner's memory while production runs before v1 is done |
