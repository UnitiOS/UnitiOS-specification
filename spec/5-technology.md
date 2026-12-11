# §5 — Technology

**Status: Done.**

*In short:* this section holds what the technology of v1 promises to those outside it. **Everything v1 is built from is open source under a permissive licence**, with nothing resting on one small vendor and two named exceptions — the passkey library `webauthn-rs` and Typst, which makes documents issued; **v1 itself is open source under Apache-2.0**; and v1 runs both in the cloud and on an organisation's own servers (D-120, D-299). The formats seen from outside are fixed here: the module text in JSON, the doors as HTTP with JSON and as MCP, a document issued as PDF/A-2b, and a web shell that meets WCAG 2.2 AA under a strict content security policy (D-301, D-302). **Every installation checks one chain of signatures** — a root kept offline and working keys each certified for one purpose — and knows what to do when a key is revoked or replaced (D-303, D-307). Releases are numbered and signed, checkable offline, and an installation learns of a security release by itself (D-234, D-305, D-328).

## Specification

### The two filters

*(D-120)* **Two filters for every choice of technology:**

| Filter | Rule | Why | Its cost |
|---|---|---|---|
| **1. Licence** | Everything v1 is built from — databases, engines, libraries — is **open source under a permissive licence** (such as MIT, Apache 2.0, BSD, the PostgreSQL licence, public domain). Not accepted: licences that put conditions on our own code (GPL, AGPL), "source available" licences, and closed products. And **nothing rests on one small vendor**. **Two named exceptions**, each with its reason recorded in the list of libraries (D-304): a licence that binds only its own files (such as MPL-2.0), for a library used unmodified with no permissive library of the same maturity — **the passkey library `webauthn-rs`, under MPL-2.0**, used unmodified, where its source is stated (D-300); and **Typst**, which makes documents issued, resting mostly on one small company (D-302, D-309) | Permissive parts leave v1's own licence free, either way — it is Apache-2.0 (D-299); an organisation installs v1 on its own servers with no licence to buy; no vendor can change the terms on us — as little reliance on outside systems as possible | Some good products fall out, for example Oracle and CockroachDB |
| **2. Where it runs** | v1 runs **both in the cloud and on an organisation's own servers**: on an ordinary Linux server, with **no service that exists in one cloud only**. The cloud is treated as rented servers. A cloud service may be an optional addition (for example a backup to object storage), never a requirement | The reference loads already assume both: many small organisations on shared infrastructure, and the large insurer on its own ([§6](6-targets-and-conformance.md#reference-loads)). Cloud only was weighed and not chosen: v1 would be done sooner, but the way to large organisations that ask for their own servers would close | Backup, replication, and recovery are designed by us, not taken from a cloud service |

### v1's own licence

*(D-299)* **v1 is open source, under the Apache License 2.0**, from its first public repository.

| | |
|---|---|
| **Why** | The mission of Uniti: *"Keep it open to all. Anyone can inspect it, contribute to it, and adapt it"* (*Uniti — Purpose, Vision, Mission*, mission 04) |
| **What a licence binds** | A version made public binds for ever: every copy taken keeps the licence it came with, even if the repository later closes. A public repository is a release, whoever reads it. A later version may carry another licence |
| **The way stays open** | Code under Apache-2.0 may be taken into a project under the AGPL with no one's permission: moving later versions to the AGPL needs no agreement of contributors. Moving to a closed licence would, and is against the mission |
| **Accepted openly** | The versions released under Apache-2.0 may be used by anyone, also inside closed products or a closed service. Small while v1 is young |
| **The name** | Apache-2.0 grants no right to the name (its section 6), and forbids nothing about it; protecting it — a trademark — is apart from the licence and from this specification (D-309). **Stated openly:** a changed copy may write exports or packages; the system does not judge the software that wrote what it receives — only its chain, fingerprints, and signatures (D-58, D-218) |
| **Reviewed** | **Before v1 is first offered to organisations outside the team** — when Community OS goes live: whether later versions move to the AGPL, so that whoever runs a changed v1 for others must show the change |

### Formats seen from outside

| What | Promise |
|---|---|
| **The module text** | JSON (D-127, [C2, module text](3-components/c2-model-store/02-shape.md#module-text)) |
| **The doors** | HTTP with JSON and a generated OpenAPI document, and MCP, from one list of doors ([C6](3-components/c6-doors-in.md#the-shape-of-the-doors), D-195) |
| **Language-model access** | **None in v1:** agents run outside v1 as MCP clients (D-08) |
| **The web shell** | [Below](#the-web-shell) (D-301) |
| **A document issued** | PDF/A-2b, [below](#documents-issued) (D-302) |

#### The web shell

*(D-301)* **The web shell in the browser** keeps the promises already made: **WCAG 2.2 AA**, the keyboard first, every pattern usable in a phone's browser (D-282, D-283). The same renderer runs inside MCP Apps, an HTML document in a sandboxed frame ([C13 channels](3-components/c13-presentation/09-channels.md#channels)).

| | |
|---|---|
| **Identity's pages** | Login, "allow", confirmation — **meet WCAG 2.2 AA and use the shell's technology**, served apart (D-246); the short life of a confirmation follows WCAG's rule of timing, its length at implementation ([C7](3-components/c7-identity.md#who-comes), D-283, D-309) |
| **In MCP Apps** | Our renderer keeps AA; the frame is the host's; **a person's preferences of accessibility are not applied there** — they are personal, and MCP Apps read as the agent's session — stated openly. D-271's "only the person": not an administrator; the person's agents as D-270, point 3 (D-281, D-309) |
| **A strict content security policy** | The shell, and its renderer in MCP Apps: scripts only from the core, data sent only to the core (D-309) |

#### Documents issued

*(D-302)* **The file of a document issued: PDF/A** — **PDF/A-2b** (D-309) —, the ISO standard for archiving, **made on the server** by **a second renderer, of the pattern "a document" only**, not the shell's renderer used again.

| | |
|---|---|
| **Why** | The legal copy is kept for years — tax invoices ten; PDF/A is made for that. The promise is the same content, not the same pixels (D-272, point 3), so the second renderer may differ in look |
| **Produced again** | **The renderer's version is recorded with the fact of result**; "produced again exactly" holds unless a fault of the system was fixed since (D-234), which is shown (D-309). **Stated openly:** an outside auditor checks a file by its fingerprint; a signature of documents is not in v1 (D-309) |
| **Accessible documents** | Whether a document issued must also be PDF/UA (the standard of an accessible PDF) is [not fixed by this specification](6-targets-and-conformance.md#not-fixed-by-this-specification): it follows what the law asks of accessible documents |

### The chain of signatures

*(D-303)* **The keys that guard everything, in two levels.**

| | |
|---|---|
| **The root key** | **Kept offline**, used rarely: only to certify the working keys and to revoke them. **Every installation trusts the root key**: the public key that comes with every installation is the root's, not Community OS's working key (D-218) |
| **The working keys** | Sign day by day, each certified by the root: **Community OS's key for the community modules, in its vault** (as D-218); **the key of the system's releases**; **the key of names**, signing certificates of name ([§2](2-architecture.md#community-oss-place-and-owner-names), D-312, D-316) — when a key of names is replaced by one in Community OS's vault, the old one is **retired, not revoked**, so the certificates it issued stay valid (D-314); *D-371:* **the key of the home of the base modules**, from the first version: it signs every version of `uniti-base` with its freeze record, and the owner's statements about them (D-218; [C2 base modules](3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)) — **Community OS takes it over as the signer of `uniti-base` when it is built**, and every version signed before stays valid; **a working key for builds of the preview**, trusted by the preview only (D-305) |
| **A working key leaked** | The root revokes it and certifies a new one; installations need no change, those offline included once they receive the statement. Versions under the revoked key checked again (D-218) |
| **Why** | The weakest point of D-218 — one key guarding every community module — **its root** not on a server that is online; the working key of Community OS still is, so its theft is contained by D-307, not prevented (D-309). The common pattern for keys that guard many parties |
| **Not chosen** | One key per purpose — the simplest, but a new key must reach every installation through a release, and those offline are left behind; Sigstore for releases with no long-lived key — no key to leak, but resting on a public service outside and on GitHub's identity, harder to check offline, and for releases only |

*(D-307)* **The rules of the keys.**

| # | Rule |
|---|---|
| 1 | **Every certificate names its purpose** — builds for the preview, releases, community modules, owner names (D-316), *D-371:* the base modules, and statements of recovery ([C7](3-components/c7-identity.md#the-life-of-an-identity), D-319). **An installation refuses a signature outside its key's purpose**: the key for builds of the preview cannot sign a release or a module — *D-376:* save, in the preview alone, the community modules its own tests need, gone with its reset ([§2](2-architecture.md#community-oss-place-and-owner-names)) |
| 2 | **Every package and release carries its certificate**, so it is checked with no connection, by the root alone |
| 3 | **Statements of revoking and replacing a key are signed by the root**, and valid however they arrive — by hand too. Community OS only carries them; it cannot make one |
| 4 | **Community OS's own record of what it froze** — facts in its kernel — **is the list of genuine versions.** After a revocation, the versions under the revoked key are checked against that list and the genuine ones signed again by the new key; **a version validly signed but not in the list raises an alarm** to the operator of Community OS and the administrators who installed it. *D-374:* **Until Community OS exists, the genuine versions of `uniti-base` are listed in the signed list of releases** that every installation fetches (D-328), signed by the key of the home of the base modules; when Community OS takes that key over, the list becomes facts in its kernel |
| 5 | **The root replaced by the root:** while one copy works, the old root signs its successor; **a copy lost means the root replaced at once.** **Both lost — stated openly:** a new root only through a release installed by hand, as the installation's key (D-219) |

*Why:* without them, a key could be used outside its purpose, nothing could be checked offline, forged versions could not be told apart from genuine ones, a lost root had no rule, and the revoker was the very party broken into. *Not chosen:* the design of D-303 alone, its holes accepted as risks — at the weakest point of the system.

### Releases

*(D-234)* **Releases** numbered in three parts — fixes, additions, and a first part kept for a removal the system never makes; signed (D-222); what a release may change: [§4](4-cross-cutting.md#the-versions-of-the-system).

*(D-305)* **Two kinds of release**, each carrying its certificate (D-307):

| Kind | Signed by | Trusted by |
|---|---|---|
| **A build for the preview** — Uniti's installation where builds are tried | **A working key certified by the root for the preview only** | **The preview only** |
| **A release** | **The key of releases** | **Production and every organisation's installation** |

*(D-304)* **The signature of a release is checkable offline with a common tool**, under a working key of D-303.

*(D-380)* **The format: OpenSSH's signatures and certificates.** A build for the preview and a release are signed with an OpenSSH signature (`ssh-keygen -Y sign`), and checked offline with `ssh-keygen -Y verify` and a list of allowed signers that names the root alone.

| | |
|---|---|
| **The root** | An OpenSSH certificate authority: it certifies each working key with an OpenSSH certificate |
| **A certificate's purpose** (D-307, rule 1) | Named twice: as the certificate's principal, and as the namespace its key signs under — one namespace per purpose, for example `uniti-preview-build` and `uniti-release`. A signature checked under another purpose is refused |
| **The certificate travels** | Inside each signature, so that it is checked with no connection, by the root alone (D-307, rule 2) |
| **A statement of revoking or replacing a key** (D-307, rule 3) | Signed by the root itself, under a namespace of its own |
| **The type of key** | One that the hardware security keys hold and OpenSSH reads: Ed25519, or ECDSA P-256 where the hardware holds no Ed25519 — fixed when the keys are made, and written on their sheet |
| *Why* | A tool present on every common system — Linux, macOS, Windows; a purpose built into its certificates; works with hardware security keys; libraries under permissive licences |
| *Not chosen* | OpenPGP — its most mature Rust library under the LGPL, against the first filter (D-120), and a purpose not natural to its keys; X.509 with OpenSSL — purposes built in, but the heaviest to make and to check |

*(D-328)* **Security releases**, as an operator sees them:

| | |
|---|---|
| **A report of a weakness** | Received **through a private way** — the private reporting of weaknesses of the repository's host; since the repository is public, **the fix is made in private until it is released** |
| **The notice** | **Published with the release that fixes it**, never before a fix exists |
| **Operators on their own servers** | **The installation fetches the signed list of releases once a day** — a fetch only, sending no data — through the doors out, as every call outward (C11, [door 5](3-components/c11-doors-out.md#its-doors)). **A security release that applies is an alarm to the operator**, in the list of D-238 ([§4](4-cross-cutting.md#what-the-operator-sees)). The operator may turn the fetch off, for a server with no Internet |

### Watching the installation

*(D-238)* **Watching the installation needs no outside system**: alarms by e-mail from the system itself, a status page or command; **an endpoint of metrics in an open standard format is a choice** for operators with their own tools, never a dependence ([§4](4-cross-cutting.md#what-the-operator-sees)).

### Closing of the technology section

Closed by a blind paper test of nine cases, by a fresh agent with only the specification and the standard ([the test](../appendix/technology-blind-test.md)): every case ended as expected; 39 notes. The holes and gaps it found are decided in the sections above — the rules of the keys (D-307), and *(D-309)* the notes, marked D-309 — and a release built twice (D-308). Found as designed or decided elsewhere: the licence of community content — the standard's open question (`form/02-addresses.md`); the end of a hold — the module's author.

## Open

No open question.

## Notes

- **Growth ("grow far")** — a direction agreed, with no decision of its own: v1 starts on one server, and **no decision may block splitting across many machines later**; one kernel per organisation is already a natural cut for that.
- **Limits from the standard:** it names no software, database, programming language, or storage format (`00-principles.md` §2). Its reference calculator is written in Python, but it is not normative and is deliberately simple; it is no basis for choosing a production language.
- **Not here:** the inner technology of v1 — its language, storage, libraries, hosting, and CI —, who holds which key, and how a release is built: [the implementation guide](../implementation/1-technology.md).
