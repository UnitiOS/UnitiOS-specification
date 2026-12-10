# §5 — Technology

**Status: Done.**

*In short:* this section chooses the technology for what the components decided, through **two filters**: everything v1 is built from is open source under a permissive licence, with nothing resting on one small vendor — two named exceptions —, and v1 runs both in the cloud and on an organisation's own servers. **The stack of v1:** Rust, with the compiler in the same language; **stack B** — a journal of our own with SQLite and DuckDB embedded, one folder per organisation — and stack A, PostgreSQL, the written fallback; the module text in JSON; the web shell in TypeScript and React; a document issued as PDF/A, made by Typst on the server. **v1 itself is open source under Apache-2.0**, and no code of the PoC is used. **The keys are in two levels** — a root offline on hardware security keys, and working keys each certified for one purpose; a release is built twice and signed by the system's owner, while builds for the preview are signed by CI. v1 runs on an ordinary Linux server, its CI written as plain scripts, installed by pull.

## Specification

*(D-113)* **Five items of technology** — the language, the storage, how the API and MCP are produced, language-model access, and tooling — make *(D-151)* **the stack of v1**, decided by analysis on the results of the prototype of the joint session on storage and speed ([C1 closing](3-components/c1-kernel/06-closing.md#closing)).

| Item | Decided |
|---|---|
| 1. Language | **Rust**, tried directly (D-123, D-126): its first gate passed (D-129, [the gate](../test/Q-15-rust-gate/README.md)), and the whole prototype — compiler, write gate, evaluator, kernel — ran in it, correct. The compiler in the same language (D-127) |
| 2. Storage for the kernel (C1) and the model store (C2) | **Stack B** ([C1, physical form](3-components/c1-kernel/05-physical-form.md#physical-form), D-121, D-125): a journal file of our own; the per-entity index and the value store in SQLite; the two-range cards in DuckDB; all embedded in one program, one folder per organisation; RocksDB in reserve for the index. **Stack A**, PostgreSQL at the centre, **the written fallback**. The graph: structures in memory. The module text: JSON (D-127, [C2, module text](3-components/c2-model-store/02-shape.md#module-text)) |
| 3. The API and MCP (C6) | **Feasible:** official MCP SDKs exist for Rust. HTTP with JSON and a generated OpenAPI document, and MCP, from one list of doors; the library `rmcp` if it supports the current revision, otherwise a thin layer of our own — no pressure on the choice of Rust ([C6](3-components/c6-doors-in.md#the-shape-of-the-doors), D-195) |
| 4. Language-model access | **None in v1:** agents run outside v1 as MCP clients (D-08) |
| 5. Tooling | Rust's standard tools; the detail in implementation ([§6](6-implementation.md)) |

| | |
|---|---|
| **Why B** | The only stack proved in the session: correct, Nusantara's targets met except where the evaluator computes (D-148), recovery after the process is stopped in the middle of writing. One program, easy to install on an organisation's own servers; one folder per organisation fits thousands of small organisations; the least reliance on outside systems |
| **Its risk, written down** | Replication, backup, and moving to the standby machine are assembled by us — in the layer where losing one confirmed action cannot be traded ([§6](6-implementation.md#targets-and-failure-criteria)); SQLite at the scale of terabytes is unproved. Designed on paper in the [physical form](3-components/c1-kernel/05-physical-form.md) (D-153, D-154); tested in implementation |
| **The trigger for A** | B fails a test of implementation — cutting the power and crashes, replication, or the insurer's scale in full ([§6](6-implementation.md#testing), stage 3). Then only the technology of storage is reopened, behind the kernel's doors; nothing above it changes |

Every component is designed, and none asks for what the stack cannot give: the doors in put no pressure on Rust (D-195); identity asked only a question of licence, answered by D-300 (D-309).

*(D-156)* **What the PoC leaves.**

| | |
|---|---|
| **Code** | **No code of the PoC is used in v1.** The PoC is Python on PostgreSQL; v1 is Rust on stack B (D-151). The first system is built new ([decision 0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md), item 5); its components may be reused only if they follow the standard, and the PoC's kernel does not — its reading rule is not the standard's ([C1, relation to the first design](3-components/c1-kernel/README.md#relation-to-the-first-kernel-design)) |
| **Lessons** | Kept as a source, each taken up by the component that owns it: the double guard of "only appended" and a correction pointing at the fact it corrects (already in the kernel); refusals as data with a closed list of codes (already in the write gate); the Studio's closed steps, the catalogue, and the health of modules (C10, and the graph's part E); an agent building through the Studio's steps (the graph's part D) |
| **Python kept beside v1** | Not from the PoC: the standard's reference calculator, the translator from the standard's notation (D-127), and the session's judges (D-135) |

*(D-120)* **Two filters for every choice of technology:**

| Filter | Rule | Why | Its cost |
|---|---|---|---|
| **1. Licence** | Everything v1 is built from — databases, engines, libraries — is **open source under a permissive licence** (such as MIT, Apache 2.0, BSD, the PostgreSQL licence, public domain). Not accepted: licences that put conditions on our own code (GPL, AGPL), "source available" licences, and closed products. And **nothing rests on one small vendor**. **Two named exceptions**, each with its reason recorded in the list of libraries (D-304): a licence that binds only its own files (such as MPL-2.0), for a library used unmodified with no permissive library of the same maturity (D-300); and Typst, resting mostly on one small company (D-302, D-309) | Permissive parts leave v1's own licence free, either way — it is Apache-2.0 (D-299); an organisation installs v1 on its own servers with no licence to buy; no vendor can change the terms on us — as little reliance on outside systems as possible; coding agents know popular open-source tools best | Some good products fall out, for example Oracle and CockroachDB |
| **2. Where it runs** | v1 runs **both in the cloud and on an organisation's own servers**: on an ordinary Linux server, with **no service that exists in one cloud only**. The cloud is treated as rented servers. A cloud service may be an optional addition (for example a backup to object storage), never a requirement | The reference loads already assume both: many small organisations on shared infrastructure, and the large insurer on its own ([§6](6-implementation.md#reference-loads)). Cloud only was weighed and not chosen: v1 would be done sooner, but the way to large organisations that ask for their own servers would close | Backup, replication, and recovery are designed by us, not taken from a cloud service |

*(D-299)* **v1 is open source, under the Apache License 2.0**, from its first public repository.

| | |
|---|---|
| **Why** | The mission of Uniti: *"Keep it open to all. Anyone can inspect it, contribute to it, and adapt it"* (*Uniti — Purpose, Vision, Mission*, mission 04). A private repository is costly to work in; CI for public repositories is free ([explore: running](../explore/running.md#cicd)) |
| **What a licence binds** | A version made public binds for ever: every copy taken keeps the licence it came with, even if the repository later closes. A public repository is a release, whoever reads it. A later version may carry another licence |
| **The way stays open** | Code under Apache-2.0 may be taken into a project under the AGPL with no one's permission: moving later versions to the AGPL needs no agreement of contributors. Moving to a closed licence would, and is against the mission |
| **Accepted openly** | The versions released under Apache-2.0 may be used by anyone, also inside closed products or a closed service. Small while v1 is young |
| **The name** | Apache-2.0 grants no right to the name (its section 6), and forbids nothing about it; protecting it — a trademark — is apart from the licence and from this specification (D-309). **Stated openly:** a changed copy may write exports or packages; the system does not judge the software that wrote what it receives — only its chain, fingerprints, and signatures (D-58, D-218) |
| **Reviewed** | **Before v1 is first offered to organisations outside the team** — when Community OS goes live: whether later versions move to the AGPL, so that whoever runs a changed v1 for others must show the change |

*(D-300)* **The passkey library: `webauthn-rs`**, under MPL-2.0 (checked 9 Dec 2026).

| | |
|---|---|
| **Why** | The mature library for passkeys in Rust. MPL-2.0 binds only its own files: used unmodified, our duty is to say where its source is. It fits Apache-2.0 and the AGPL alike |
| **Not chosen** | Writing the check of a passkey signature ourselves — against "no cryptography of our own" (D-222): mistakes live in the checks of the protocol, not only in the primitives. `passki`, under Apache-2.0 — young (version 0.3), resting on one small maintainer, against the first filter, in code of security |
| **The rule it adds** | **A narrow exception to the first filter** (D-120): a licence that binds only its own files, for a library used unmodified, with no permissive library of the same maturity, its reason recorded in the list of libraries (D-304) |

*(D-301)* **The web shell in the browser: TypeScript and React**, with **React Aria** (Adobe, Apache-2.0) for the behaviour of components — the keyboard, screen readers, the patterns of ARIA.

| | |
|---|---|
| **Why** | The promises already made: WCAG 2.2 AA, the keyboard first, every pattern usable in a phone's browser (D-282, D-283) — the only choice with a mature base for them. The same renderer runs inside MCP Apps, an HTML document in a sandboxed frame ([C13 channels](3-components/c13-presentation/09-channels.md#channels)). The tools coding agents know best |
| **Not chosen** | Rust compiled for the browser (WebAssembly) — one language for the whole system, but its libraries of accessibility not mature; HTML from the server with little JavaScript — the simplest, but MCP Apps need the renderer inside the frame, and the editor of formatted text and the charts need JavaScript anyway |
| **Accepted openly** | Two languages and two sets of tools — Rust on the server, TypeScript in the browser — joined only through the doors (I-B5). The ecosystem of npm open to attacks on the supply chain: guarded by the principles of libraries (D-222), its tools in D-304 |
| **Identity's pages** | Login, "allow", confirmation — **meet WCAG 2.2 AA and use the shell's technology**, served apart (D-246); the short life of a confirmation follows WCAG's rule of timing, its length at implementation ([C7](3-components/c7-identity.md#who-comes), D-283, D-309) |
| **In MCP Apps** | Our renderer keeps AA; the frame is the host's; **a person's preferences of accessibility are not applied there** — they are personal, and MCP Apps read as the agent's session — stated openly. D-271's "only the person": not an administrator; the person's agents as D-270, point 3 (D-281, D-309) |
| **A strict content security policy** | The shell, and its renderer in MCP Apps: scripts only from the core, data sent only to the core (D-309) |

*(D-302)* **The file of a document issued: PDF/A** — **PDF/A-2b** (D-309) —, the ISO standard for archiving, **made on the server by Typst** (Apache-2.0) used as a Rust library — **a second renderer, of the pattern "a document" only**, not the shell's renderer used again.

| | |
|---|---|
| **Why** | The legal copy is kept for years — tax invoices ten; PDF/A is made for that. One Rust program, no browser on the server. The promise is the same content, not the same pixels (D-272, point 3), so the second renderer may differ in look; it renders one pattern of a closed vocabulary, so it stays small |
| **Produced again** | **The renderer's version is recorded with the fact of result**; "produced again exactly" holds unless a fault of the system was fixed since (D-234), which is shown (D-309). **Stated openly:** an outside auditor checks a file by its fingerprint; a signature of documents is not in v1 (D-309) |
| **Not chosen** | A headless browser printing the shell's page — the look exactly the screen's, but a whole browser run on the server, against "as little reliance on outside systems as possible", heavy on an organisation's own servers, and no PDF/A; a file of HTML as the legal copy — the easiest, but no standard of archiving, printed differently by each reader |
| **Accepted openly** | Typst rests mostly on one small company, against the first filter's "nothing rests on one small vendor" (D-120): taken since it is mature with a large community, a failure touches the look of documents, not security, and it is used behind one boundary, replaceable — **a second named exception**, beside D-300, its reason recorded in the list of libraries (D-309). Typst does not yet make PDF/A and PDF/UA (the standard of an accessible PDF) at once (checked 9 Dec 2026); its PDF is tagged by default — **PDF/UA checked again at implementation**, if the law asks for accessible documents ([§6](6-implementation.md#notes)) |

*(D-303)* **The keys that guard everything, in two levels.**

| | |
|---|---|
| **The root key** | **Offline, on two hardware security keys kept in two places** — one of them in a sealed custody, its PIN sealed apart ([§6 operations](6-implementation.md#operations), D-332) —, used rarely: only to certify the working keys and to revoke them. **Every installation trusts the root key**: the public key that comes with every installation is the root's, not Community OS's working key (D-218) |
| **The working keys** | Sign day by day, each certified by the root: **Community OS's key for the community modules, in its vault** (as D-218); **the key of the system's releases, held by the system's owner**; **the key of names**, signing certificates of name ([§2](2-architecture.md#community-oss-place-and-owner-names), D-312, D-316) — who holds it: D-314, below; **the working key of CI**, for the preview only (D-305) |
| **A working key leaked** | The root revokes it and certifies a new one; installations need no change, those offline included once they receive the statement. Versions under the revoked key checked again (D-218) |
| **Why** | The weakest point of D-218 — one key guarding every community module — **its root** not on a server that is online; the working key of Community OS still is, so its theft is contained by D-307, not prevented (D-309). The common pattern for keys that guard many parties |
| **Its cost** | Two hardware security keys; a small ceremony whenever a working key is replaced |
| **Not chosen** | One key per purpose — the simplest, but a new key must reach every installation through a release, and those offline are left behind; Sigstore for releases with no long-lived key — no key to leak, but resting on a public service outside and on GitHub's identity, harder to check offline, and for releases only |

*(D-307)* **The rules of the keys.**

| # | Rule |
|---|---|
| 1 | **Every certificate names its purpose** — builds for the preview, releases, community modules, owner names (D-316), and statements of recovery ([C7](3-components/c7-identity.md#the-life-of-an-identity), D-319). **An installation refuses a signature outside its key's purpose**: CI's key cannot sign a release or a module |
| 2 | **Every package and release carries its certificate**, so it is checked with no connection, by the root alone |
| 3 | **Statements of revoking and replacing a key are signed by the root**, and valid however they arrive — by hand too. Community OS only carries them; it cannot make one |
| 4 | **Community OS's own record of what it froze** — facts in its kernel — **is the list of genuine versions.** After a revocation, the versions under the revoked key are checked against that list and the genuine ones signed again by the new key; **a version validly signed but not in the list raises an alarm** to the operator of Community OS and the administrators who installed it |
| 5 | **The root replaced by the root:** while one copy works, the old root signs its successor; **a copy lost means the root replaced at once.** **Both lost — stated openly:** a new root only through a release installed by hand, as the installation's key (D-219) |

*Why:* without them, a key could be used outside its purpose, nothing could be checked offline, forged versions could not be told apart from genuine ones, a lost root had no rule, and the revoker was the very party broken into. *Not chosen:* the design of D-303 alone, its holes accepted as risks — at the weakest point of the system.

*(D-314)* **Who holds the key of names**, with D-312.

| | |
|---|---|
| **Until Community OS is live** | **Held by the system's owner, on a hardware security key**, as the key of releases. Few organisations are founded in production then — at first Uniti alone |
| **When Community OS is live** | The root certifies **a new key of names in Community OS's vault**; the key of names the system's owner held is **retired, not revoked**, so the certificates it issued stay valid |
| *Not chosen* | The key of names in the vault of the organisation Uniti from the start — easier, but on a server that is online, the weakness that took the root offline (D-303) |

*(D-304)* **The tools that guard code of others**, applying the five principles of libraries (D-222).

| # | Decision |
|---|---|
| 1 | **Rust:** versions locked in the lock file; the sources of libraries copied into the repository; **`cargo-deny` at every build** — licences against the first filter and its exception (D-120, D-300), the sources of packages, and the advisories of the RustSec database |
| 2 | **The browser's libraries (npm):** versions locked with their fingerprints; the packages copied into the repository; **install scripts switched off** — the main way of attack in npm; an audit of advisories at every build. The tool chosen at implementation ([§6](6-implementation.md#notes)) |
| 3 | **The list of direct libraries** (D-222, principle 1): one file in the repository of implementation. It starts with the libraries already decided — `webauthn-rs` (D-300), SQLite and DuckDB (D-151), the MCP library (D-195), Typst (D-302), React and React Aria (D-301); every other library added at implementation with its reason |
| 4 | **The format of the signature of a release** chosen at implementation ([§6](6-implementation.md#notes)), on one condition: **checkable offline with a common tool**, under a working key of D-303 |
| 5 | **A new version of a library taken only after a waiting period**, its length at implementation; who reviews an update in [§6 notes](6-implementation.md#notes) (D-309) |
| 6 | **A library patched in an emergency:** only through change control, recorded in the list of libraries with its report to the maintainers, removed when they release the fix; the exception of D-300 holds for it; **not cryptography of our own** (D-222, principle 4: no primitive or protocol written anew). **The process of security releases** — a fix kept private until published, how operators learn of it — in [§6 notes](6-implementation.md#notes) (D-292, D-309) |

*(D-305)* **Two kinds of release**, so that the preview is installed by itself while the key of releases stays in the system's owner's hands (D-303).

| Kind | Signed by | Trusted by |
|---|---|---|
| **A build for the preview** | **A working key of CI**, certified by the root **for the preview only**; made by itself at every merge | **The preview only** — installed by pull within minutes ([explore: running](../explore/running.md#cicd)) |
| **A release** | **The system's owner, with the key of releases on a hardware security key**, once it is built twice (D-308, below) | **Production and every organisation's installation** |

| | |
|---|---|
| **Why** | The working rhythm of the agents and the system's owner's supervision through results kept; a CI broken into reaches only the preview, which may be reset; what reaches production and organisations bears only the system's owner's signature. One more working key of D-303, of narrow reach |
| **Not chosen** | Every build signed by the system's owner — the strictest, but a touch of the hardware key after every build slows the agents' work; the key of releases kept in CI — against D-303: a CI broken into would reach every installation |

*(D-308)* **A release is built twice.** CI builds it; **a second, clean machine apart builds it again from the same source**; **The system's owner signs only if the fingerprints of the two are equal.** The build made reproducible in implementation. Builds for the preview stay as D-305.

*Why:* a signature proves where a release comes from, not what it holds; a CI broken into would otherwise reach production with the system's owner's signature. Releases are few, and the check is mechanical — supervision through results. *Not chosen:* building only on the system's owner's machine — the machine becomes the target, and the system's owner runs the builds; signing what CI built, the risk stated — production resting wholly on CI.

*(D-234)* **Releases** numbered in three parts — fixes, additions, and a first part kept for a removal the system never makes; signed (D-222); what a release may change: [§4](4-cross-cutting.md#the-versions-of-the-system).

*(D-306)* **Where v1 runs, CI, and the store of files** — landing the plan of [explore: running](../explore/running.md#the-plan) within D-120, D-299, and D-305.

| # | Decision |
|---|---|
| 1 | **Where v1 runs:** an ordinary Linux server; the cloud treated as rented servers (D-120). **The preview** one plain virtual machine — on Google Cloud while its credit lasts; what it holds: [§6](6-implementation.md) (D-309). **Production** two machines, the main and a synchronous standby, and a backup outside both (D-153, D-154). **Free static hosting only for the front page and the documentation**, never the core |
| 2 | **CI:** the repository on GitHub, with **GitHub Actions** — free while the repository is public (D-299). **The steps of CI written as plain scripts that the workflow calls**, so that CI can move to another service without being written again — as little reliance on outside systems as possible. **CI cannot push to the main branch**, its access to the repository read and publish only (D-309) |
| 3 | **Installing by pull:** the server fetches a new build or release, **checks its signature** (D-305), installs, checks its health, and goes back to the old version on failure; the CI service holds no key to any server |
| 4 | **The store of files** (D-284, guard 3): **files named by their fingerprint, each with a list of its holders**; in v1 two kinds of holder — an action, and the waiting room of 24 hours (D-196); a file removed when no holder remains. **A file is read only through a holder its reader may read**; **redaction destroys the one copy for every holder** (D-309). **A space of work after v1 adds a kind of holder**, the store unchanged; attaching a space's item, and when a deleted chat lets go of its file, belong to the design of the space after v1 ([C13 after v1](3-components/c13-presentation/11-after-v1.md), D-309) |

*(D-238)* **Watching the installation needs no outside system**: alarms by e-mail from the system itself, a status page or command; **an endpoint of metrics in an open standard format is a choice** for operators with their own tools, never a dependence ([§4](4-cross-cutting.md#what-the-operator-sees)).

### Closing of the technology section

Closed by a blind paper test of nine cases, by a fresh agent with only the specification and the standard ([the test](../appendix/technology-blind-test.md)): every case ended as expected; 39 notes. The holes and gaps it found are decided in the sections above — the rules of the keys (D-307), a release built twice (D-308), and *(D-309)* the notes, marked D-309. Found as designed or decided elsewhere: the licence of community content — the standard's open question (`form/02-addresses.md`); the end of a hold — the module's author.

## Open

No open question.

## Notes

- **Growth ("grow far")** — a direction agreed, with no decision of its own: v1 starts on one server, and **no decision may block splitting across many machines later**; one kernel per organisation is already a natural cut for that.
- **Limits from the standard:** it names no software, database, programming language, or storage format (`00-principles.md` §2). Its reference calculator is written in Python, but it is not normative and is deliberately simple; it is no basis for choosing a production language.
