# §5 — Technology

**Status: Done.** Closed 9 Dec 2026 by a blind paper test (D-307 – D-309). *Before:* in discussion. Filled after §1, §2, and the components, because technology is chosen from what the components need. *Changed by D-113:* most of it is decided in the joint session on storage and speed, part S8 of its [plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed), after measuring — see the Specification below. Decided so far: the two filters for every choice (D-120); the language tried directly, Rust (D-126), its first gate passed (D-129); the format of the module text, JSON (D-127); **the stack of v1** (D-151). *D-156:* what the PoC leaves. *Step 6, 9 Dec 2026:* v1 open source under Apache-2.0 (D-299); the passkey library and the narrow exception to the first filter (D-300); the web shell in TypeScript and React (D-301); a document issued as PDF/A, made by Typst on the server (D-302); the keys in two levels (D-303); the tools that guard libraries (D-304); two kinds of release (D-305); where v1 runs, CI, and the store of files (D-306); the closing — the keys completed (D-307), releases built twice (D-308), its notes (D-309). *Widened by §6, part A:* the key of names (D-314, D-316); *part E:* one root key in sealed custody (D-332).

## Specification

*(D-113)* **Where each item of this section is decided:**

| Item | Where |
|---|---|
| 1. Programming language(s) | The joint session, part S8, after measuring: the speed of the evaluator depends on it, so numbers without it mean little. *Narrowed by D-123, then D-126:* **Rust, tried directly** — its first gate must pass ([`test/Q-15-rust-gate/README.md`](../test/Q-15-rust-gate/README.md)) — **passed 13 Nov 2026** (D-129); an alternative, Go first, only if it fails; S8 confirms. The compiler is written in the same language (D-127). *Before (D-123):* Rust and Go, chosen between by a small check — [C1, result of part S4](3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) |
| 2. Storage for the kernel (C1) and the model store (C2) | The joint session, per layer and need of access (parts S2, S3, S8). *Narrowed by D-121:* two whole stacks — PostgreSQL at the centre, and a journal of our own with embedded engines; the graph is structures in memory — [C1, result of part S3](3-components/c1-kernel/README.md#result-of-part-s3--two-stacks-to-measure). *Changed by D-125:* only the second is measured; the first is the written fallback, and the choice in S8 rests mainly on analysis, the risk written down. *Added by D-127:* the module text is JSON — [C2, module text](3-components/c2-model-store/02-shape.md#module-text) |
| 3. How the API and MCP are produced (C6) | Only checked for feasibility in the joint session; its detail with C6 |
| 4. Language-model access for agents | Closed briefly in the joint session: agents run outside v1 as MCP clients (D-08) |
| 5. Tooling | The joint session, following the language |

*(D-151)* **The stack of v1**, decided in step 6 of the joint session by analysis, on the prototype's results. Answers Q-15.

| Item | Decided |
|---|---|
| 1. Language | **Rust**, confirmed: its gate passed (D-129), and the whole prototype — compiler, write gate, evaluator, kernel — ran in it, correct. The compiler in the same language (D-127) |
| 2. Storage | **Stack B** ([C1, result of part S3](3-components/c1-kernel/README.md#result-of-part-s3--two-stacks-to-measure)): a journal file of our own; the per-entity index and the value store in SQLite; the two-range cards in DuckDB; all embedded in one program, one folder per organisation; RocksDB in reserve for the index. **Stack A**, PostgreSQL at the centre, **the written fallback**. The graph: structures in memory. The module text: JSON (D-127) |
| 3. The API and MCP | **Feasible:** official MCP SDKs exist for Rust. How they are produced is decided with C6. *D-195:* HTTP with JSON and a generated OpenAPI document, and MCP, from one list of doors; the library `rmcp` if it supports the current revision, otherwise a thin layer of our own — no pressure on the choice of Rust ([C6](3-components/c6-doors-in.md#the-shape-of-the-doors)) |
| 4. Language-model access | **None in v1:** agents run outside v1 as MCP clients (D-08) |
| 5. Tooling | Rust's standard tools; the detail in implementation ([§6](6-implementation.md)) |

| | |
|---|---|
| **Why B** | The only stack proved in the session: correct, Nusantara's targets met except where the evaluator computes (D-148), recovery after the process is stopped in the middle of writing. One program, easy to install on an organisation's own servers; one folder per organisation fits thousands of small organisations; the least reliance on outside systems |
| **Its risk, written down** | Replication, backup, and moving to the standby machine are assembled by us — in the layer where losing one confirmed action cannot be traded ([§6](6-implementation.md#targets-and-failure-criteria)); SQLite at the scale of terabytes is unproved. Designed on paper in part S7 — [physical form](3-components/c1-kernel/05-physical-form.md) (D-153, D-154); tested in implementation |
| **The trigger for A** | B fails a test of implementation — cutting the power and crashes, replication, or the insurer's scale in full ([§6](6-implementation.md#testing), stage 3). Then only the technology of storage is reopened, behind the kernel's doors; nothing above it changes |

**Risk accepted openly** *(closed at the closing of step 6, D-309: every component is designed; none asked for what the stack cannot give — the doors in put no pressure on Rust, D-195; identity found only a question of licence, answered by D-300)*: six components are not designed yet (C5, C6, C7, C10, C11, C12), and one of them may ask for something the chosen stack cannot give. Judged by Claude when the change was agreed: **doors in (C6)** may press on the choice — generating the API and MCP from the graph, and a mature MCP library; the others are unlikely to (a scheduler, authentication by common practice, sending exactly once with a transactional database, filtering and module lifecycle resting on the evaluator and the compiler tested in the session).

*(D-156)* **What the PoC leaves** — decided at the closing of the joint session ([C1 closing](3-components/c1-kernel/06-closing.md#closing)). Answers Q-16.

| | |
|---|---|
| **Code** | **No code of the PoC is used in v1.** The PoC is Python on PostgreSQL; v1 is Rust on stack B (D-151). The first system is built new ([decision 0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md), item 5); its components may be reused only if they follow the standard, and the PoC's kernel does not — its reading rule is not the standard's ([C1, relation to the first design](3-components/c1-kernel/README.md#relation-to-the-first-kernel-design)) |
| **Lessons** | Kept as a source, each taken up by the component that owns it: the double guard of "only appended" and a correction pointing at the fact it corrects (already in the kernel); refusals as data with a closed list of codes (already in the write gate); the Studio's closed steps, the catalogue, and the health of modules (C10, and the graph's part E); an agent building through the Studio's steps (the graph's part D) |
| **Python kept beside v1** | Not from the PoC: the standard's reference calculator, the translator from the standard's notation (D-127), and the session's judges (D-135) |

*(D-120)* **Two filters for every choice of technology**, agreed by Fareza on 13 Nov 2026, at the start of part S3 of the joint session:

| Filter | Rule | Why | Its cost |
|---|---|---|---|
| **1. Licence** | Everything v1 is built from — databases, engines, libraries — is **open source under a permissive licence** (such as MIT, Apache 2.0, BSD, the PostgreSQL licence, public domain). Not accepted: licences that put conditions on our own code (GPL, AGPL), "source available" licences, and closed products. And **nothing rests on one small vendor**. *Narrowed by D-300:* a licence that binds only its own files (such as MPL-2.0), for a library used unmodified with no permissive library of the same maturity, its reason recorded | Whether v1 itself is open source could be decided later, either way — *decided by D-299:* Apache-2.0; an organisation installs v1 on its own servers with no licence to buy; no vendor can change the terms on us — as little reliance on outside systems as possible; coding agents know popular open-source tools best | Some good products fall out, for example Oracle and CockroachDB |
| **2. Where it runs** | v1 runs **both in the cloud and on an organisation's own servers** (answers Q-32): on an ordinary Linux server, with **no service that exists in one cloud only**. The cloud is treated as rented servers. A cloud service may be an optional addition (for example a backup to object storage), never a requirement | The reference loads already assume both: many small organisations on shared infrastructure, and the large insurer on its own ([§6](6-implementation.md#reference-loads)). Cloud only was weighed and not chosen: v1 would be done sooner, but the way to large organisations that ask for their own servers would close | Backup, replication, and recovery are designed by us, not taken from a cloud service |

*(D-299)* **v1 is open source, under the Apache License 2.0**, from its first public repository. Decided in part A of step 6; answers Q-33.

| | |
|---|---|
| **Why** | The mission of Uniti: *"Keep it open to all. Anyone can inspect it, contribute to it, and adapt it"* (*Uniti — Purpose, Vision, Mission*, mission 04). A private repository is costly to work in; CI for public repositories is free ([explore: running](../explore/running.md#cicd)) |
| **What a licence binds** | A version made public binds for ever: every copy taken keeps the licence it came with, even if the repository later closes. A public repository is a release, whoever reads it. A later version may carry another licence |
| **The way stays open** | Code under Apache-2.0 may be taken into a project under the AGPL with no one's permission: moving later versions to the AGPL needs no agreement of contributors. Moving to a closed licence would, and is against the mission |
| **Accepted openly** | The versions released under Apache-2.0 may be used by anyone, also inside closed products or a closed service. Small while v1 is young |
| **The name** | Apache-2.0 grants no right to the name (its section 6). *Made precise by D-309:* the licence itself forbids nothing about the name; protecting it — a trademark — is apart from the licence and from this specification. **Stated openly:** a changed copy may write exports or packages; the system does not judge the software that wrote what it receives — only its chain, fingerprints, and signatures (D-58, D-218) |
| **Reviewed** | **Before v1 is first offered to organisations outside the team** — when Community OS goes live: whether later versions move to the AGPL, so that whoever runs a changed v1 for others must show the change |

*(D-300)* **The passkey library: `webauthn-rs`**, under MPL-2.0 (checked 9 Dec 2026). Answers Q-36.

| | |
|---|---|
| **Why** | The mature library for passkeys in Rust. MPL-2.0 binds only its own files: used unmodified, our duty is to say where its source is. It fits Apache-2.0 and the AGPL alike |
| **Not chosen** | Writing the check of a passkey signature ourselves — against "no cryptography of our own" (D-222): mistakes live in the checks of the protocol, not only in the primitives. `passki`, under Apache-2.0 — young (version 0.3), resting on one small maintainer, against the first filter, in code of security |
| **The rule it adds** | **A narrow exception to the first filter** (D-120): a licence that binds only its own files, for a library used unmodified, with no permissive library of the same maturity, its reason recorded in the list of libraries (part C) |

*(D-301)* **The web shell in the browser: TypeScript and React**, with **React Aria** (Adobe, Apache-2.0) for the behaviour of components — the keyboard, screen readers, the patterns of ARIA. Decided in part B of step 6.

| | |
|---|---|
| **Why** | The promises already made: WCAG 2.2 AA, the keyboard first, every pattern usable in a phone's browser (D-282, D-283) — the only choice with a mature base for them. The same renderer runs inside MCP Apps, an HTML document in a sandboxed frame ([C13 channels](3-components/c13-presentation/09-channels.md#channels)). The tools coding agents know best |
| **Not chosen** | Rust compiled for the browser (WebAssembly) — one language for the whole system, but its libraries of accessibility not mature; HTML from the server with little JavaScript — the simplest, but MCP Apps need the renderer inside the frame, and the editor of formatted text and the charts need JavaScript anyway |
| **Accepted openly** | Two languages and two sets of tools — Rust on the server, TypeScript in the browser — joined only through the doors (I-B5). The ecosystem of npm open to attacks on the supply chain: guarded by the principles of libraries (D-222), its tools chosen in part C |

*(D-302)* **The file of a document issued: PDF/A**, the ISO standard for archiving, **made on the server by Typst** (Apache-2.0) used as a Rust library — **a second renderer, of the pattern "a document" only**, not the shell's renderer used again. Decided in part B of step 6.

| | |
|---|---|
| **Why** | The legal copy is kept for years — tax invoices ten; PDF/A is made for that. One Rust program, no browser on the server. The promise is the same content, not the same pixels (D-272, point 3), so the second renderer may differ in look; it renders one pattern of a closed vocabulary, so it stays small |
| **Not chosen** | A headless browser printing the shell's page — the look exactly the screen's, but a whole browser run on the server, against "as little reliance on outside systems as possible", heavy on an organisation's own servers, and no PDF/A; a file of HTML as the legal copy — the easiest, but no standard of archiving, printed differently by each reader |
| **Accepted openly** | Typst rests mostly on one small company, against the first filter's "nothing rests on one small vendor" (D-120): taken since it is mature with a large community, a failure touches the look of documents, not security, and it is used behind one boundary, replaceable. Typst does not yet make PDF/A and PDF/UA (the standard of an accessible PDF) at once (checked 9 Dec 2026); its PDF is tagged by default — **PDF/UA checked again at implementation**, if the law asks for accessible documents ([§6](6-implementation.md#notes)). *D-309:* **a second named exception to "nothing rests on one small vendor"**, beside D-300, its reason recorded in the list of libraries |

*(D-303)* **The keys that guard everything, in two levels.** Decided in part C of step 6. Widens D-218, named openly.

| | |
|---|---|
| **The root key** | **Offline, on two hardware security keys kept in two places** — *D-332:* one of them in a sealed custody, its PIN sealed apart ([§6 operations](6-implementation.md#operations)) —, used rarely: only to certify the working keys and to revoke them. **Every installation trusts the root key** — *changes D-218, point 2:* the public key that comes with every installation is the root's, not Community OS's working key |
| **The working keys** | Sign day by day, each certified by the root: **Community OS's key for the community modules, in its vault** (as D-218); **the key of the system's releases, held by Fareza**; *D-316:* **the key of names**, signing certificates of name ([§2](2-architecture.md#community-oss-place-and-owner-names), D-312) — *D-314:* see below |
| **A working key leaked** | The root revokes it and certifies a new one; installations need no change, those offline included once they receive the statement. Versions under the revoked key checked again (D-218) |
| **Why** | The weakest point of D-218 — one key guarding every community module — **its root** no longer on a server that is online; *made precise by D-309:* the working key of Community OS still is, so its theft is contained by D-307, not prevented. The common pattern for keys that guard many parties |
| **Its cost** | Two hardware security keys; a small ceremony whenever a working key is replaced |
| **Not chosen** | One key per purpose — the simplest, but a new key must reach every installation through a release, and those offline are left behind; Sigstore for releases with no long-lived key — no key to leak, but resting on a public service outside and on GitHub's identity, harder to check offline, and for releases only |

*(D-314)* **Who holds the key of names.** Decided in part A of [§6](6-implementation.md#discussion-plan), with D-312.

| | |
|---|---|
| **Until Community OS is live** | **Held by Fareza, on a hardware security key**, as the key of releases. Few organisations are founded in production then — at first Uniti alone |
| **When Community OS is live** | The root certifies **a new key of names in Community OS's vault**; Fareza's key is **retired, not revoked**, so the certificates it issued stay valid |
| *Not chosen* | The key of names in the vault of the organisation Uniti from the start — easier, but on a server that is online, the weakness that took the root offline (D-303) |

*(D-304)* **The tools that guard code of others** — *decided by Claude*, applying the five principles of libraries (D-222). Decided in part C of step 6.

| # | Decision |
|---|---|
| 1 | **Rust:** versions locked in the lock file; the sources of libraries copied into the repository; **`cargo-deny` at every build** — licences against the first filter and its exception (D-120, D-300), the sources of packages, and the advisories of the RustSec database |
| 2 | **The browser's libraries (npm):** versions locked with their fingerprints; the packages copied into the repository; **install scripts switched off** — the main way of attack in npm; an audit of advisories at every build. The tool chosen at implementation ([§6](6-implementation.md#notes)) |
| 3 | **The list of direct libraries** (D-222, principle 1): one file in the repository of implementation. It starts with the libraries already decided — `webauthn-rs` (D-300), SQLite and DuckDB (D-151), the MCP library (D-195), Typst (D-302), React and React Aria (D-301); every other library added at implementation with its reason |
| 4 | **The format of the signature of a release** chosen at implementation ([§6](6-implementation.md#notes)), on one condition: **checkable offline with a common tool**, under a working key of D-303 |

*(D-305)* **Two kinds of release**, so that the preview is installed by itself while the key of releases stays in Fareza's hands (D-303). Decided in part D of step 6.

| Kind | Signed by | Trusted by |
|---|---|---|
| **A build for the preview** | **A working key of CI**, certified by the root **for the preview only**; made by itself at every merge | **The preview only** — installed by pull within minutes ([explore: running](../explore/running.md#cicd)) |
| **A release** | **Fareza, with the key of releases on a hardware security key** | **Production and every organisation's installation** |

| | |
|---|---|
| **Why** | The working rhythm of the agents and Fareza's supervision through results kept; a CI broken into reaches only the preview, which may be reset; what reaches production and organisations bears only Fareza's signature. One more working key of D-303, of narrow reach |
| **Not chosen** | Every build signed by Fareza — the strictest, but a touch of the hardware key after every build slows the agents' work; the key of releases kept in CI — against D-303: a CI broken into would reach every installation |

*(D-306)* **Where v1 runs, CI, and the store of files** — *decided by Claude*, landing the plan agreed by Fareza on 6 Dec 2026 ([explore: running](../explore/running.md#the-plan)) within D-120, D-299, and D-305. Decided in part D of step 6.

| # | Decision |
|---|---|
| 1 | **Where v1 runs:** an ordinary Linux server; the cloud treated as rented servers (D-120). **The preview** one plain virtual machine — on Google Cloud while its credit lasts. **Production** two machines, the main and a synchronous standby, and a backup outside both (D-153, D-154). **Free static hosting only for the front page and the documentation**, never the core |
| 2 | **CI:** the repository on GitHub, with **GitHub Actions** — free while the repository is public (D-299). **The steps of CI written as plain scripts that the workflow calls**, so that CI can move to another service without being written again — as little reliance on outside systems as possible |
| 3 | **Installing by pull:** the server fetches a new build or release, **checks its signature** (D-305), installs, checks its health, and goes back to the old version on failure; the CI service holds no key to any server |
| 4 | **The store of files** (D-284, guard 3): **files named by their fingerprint, each with a list of its holders**; in v1 two kinds of holder — an action, and the waiting room of 24 hours (D-196); a file removed when no holder remains. **A space of work after v1 adds a kind of holder**, the store unchanged |

### Closing of the technology section

*9 Dec 2026.* A blind paper test of nine cases, by a fresh agent with only the specification and the standard ([the test](../appendix/technology-blind-test.md)): every case ended as expected; 39 notes, the two holes expected among them. Decided by Fareza: D-307, D-308; the rest by Claude: D-309.

*(D-307)* **The keys of D-303 completed.** Changes D-218, points 2 and 3, named openly.

| # | Rule |
|---|---|
| 1 | **Every certificate names its purpose** — builds for the preview, releases, community modules; *D-316:* owner names — *D-319:* and statements of recovery ([C7](3-components/c7-identity.md#the-life-of-an-identity)). **An installation refuses a signature outside its key's purpose**: CI's key cannot sign a release or a module |
| 2 | **Every package and release carries its certificate**, so it is checked with no connection, by the root alone |
| 3 | **Statements of revoking and replacing a key are signed by the root**, and valid however they arrive — by hand too. Community OS only carries them; it cannot make one |
| 4 | **Community OS's own record of what it froze** — facts in its kernel — **is the list of genuine versions.** After a revocation, the versions under the revoked key are checked against that list and the genuine ones signed again by the new key; **a version validly signed but not in the list raises an alarm** to the operator of Community OS and the administrators who installed it |
| 5 | **The root replaced by the root:** while one copy works, the old root signs its successor; **a copy lost means the root replaced at once.** **Both lost — stated openly:** a new root only through a release installed by hand, as the installation's key (D-219) |

*Why:* the holes the test found — a key used outside its purpose, no check offline, forged versions not told apart from genuine ones, no rule for a lost root, and the revoker the very party broken into. *Not chosen:* the design of D-303 alone, its holes accepted as risks — at the weakest point of the system.

*(D-308)* **A release is built twice.** CI builds it; **a second, clean machine apart builds it again from the same source**; **Fareza signs only if the fingerprints of the two are equal.** The build made reproducible in implementation. Builds for the preview stay as D-305.

*Why:* a signature proves where a release comes from, not what it holds; a CI broken into would otherwise reach production with Fareza's signature. Releases are few, and the check is mechanical — supervision through results. *Not chosen:* building only on Fareza's machine — the machine becomes the target, and he runs the builds; signing what CI built, the risk stated — production resting wholly on CI.

*(D-309)* **The notes of the closing** — *decided by Claude*:

| # | Decision | From |
|---|---|---|
| 1 | **Identity's pages** — login, "allow", confirmation — **meet WCAG 2.2 AA and use the shell's technology**, served apart (D-246); the short life of a confirmation follows WCAG's rule of timing, its length at implementation ([C7](3-components/c7-identity.md#who-comes)) | D-283, D-301; note 9, 10 |
| 2 | **In MCP Apps** our renderer keeps AA; the frame is the host's; **a person's preferences of accessibility are not applied there** — they are personal, and MCP Apps read as the agent's session — stated openly. D-271's "only the person" made precise: not an administrator; the person's agents as D-270, point 3 | D-270, D-271, D-281; notes 11, 12 |
| 3 | **A library patched in an emergency:** only through change control, recorded in the list of libraries with its report to the maintainers, removed when they release the fix; the exception of D-300 holds for it; **not cryptography of our own** (D-222, principle 4: no primitive or protocol written anew). **The process of security releases** — a fix kept private until published, how operators learn of it — in [§6 notes](6-implementation.md#notes) | D-222, D-292, D-300; notes 4 – 8 |
| 4 | **A document issued:** the renderer's version recorded with the fact of result; **PDF/A-2b**; "produced again exactly" holds unless a fault of the system was fixed since (D-234), which is shown | D-234, D-272, D-302; notes 14 – 16 |
| 5 | **The browser:** the shell, and its renderer in MCP Apps, under **a strict content security policy** — scripts only from the core, data sent only to the core; **a new version of a library taken only after a waiting period**, its length at implementation; who reviews an update in [§6 notes](6-implementation.md#notes); **CI cannot push to the main branch**, its access to the repository read and publish only | D-222, D-304, D-306; notes 28 – 30, 34 |
| 6 | **Files with several holders:** a file read only through a holder its reader may read; **redaction destroys the one copy for every holder**; attaching a space's item and when a deleted chat lets go of its file, to the design of the space after v1 ([C13 after v1](3-components/c13-presentation/11-after-v1.md)) | D-284, D-306; notes 36 – 39 |
| 7 | **Text made precise:** the name (D-299); a working key still online (D-303); the old risk of six components closed; "TypeScript out" for the core only ([C1](3-components/c1-kernel/README.md)) | Notes 1, 2, 23 |
| 8 | **As designed, or elsewhere:** the licence of community content — the standard's open question (`form/02-addresses.md`); the end of a hold — the module's author; an outside auditor's check of a file — the fingerprint, a signature of documents not in v1; what the preview holds — §6 | Notes 3, 13, 17, 35 |

*(D-234)* **Releases** numbered in three parts — fixes, additions, and a first part kept for a removal the system never makes; signed (D-222); what a release may change: [§4](4-cross-cutting.md#the-versions-of-the-system).

*(D-238)* **Watching the installation needs no outside system**: alarms by e-mail from the system itself, a status page or command; **an endpoint of metrics in an open standard format is a choice** for operators with their own tools, never a dependence ([§4](4-cross-cutting.md#what-the-operator-sees)).

## Open

The five items of the section are decided (D-151); the detail of the API and MCP stays with C6, of tooling with implementation.

No open question: the questions still to answer are the parts of the [discussion plan](#discussion-plan).

*Answered:* Q-32 (where v1 runs), by D-120; Q-15 (language and stack), by D-151; Q-16 (what the PoC leaves), by D-156; Q-33 (is v1 open source), by D-299; Q-36 (the licence of the passkey library), by D-300.

### Discussion plan

Agreed by Fareza on 9 Dec 2026, as step 6 of the order of work. One part at a time, closed with clear decisions, by analysis from the component specifications; a short check in [`test/`](../test/README.md) only when a decision cannot be made otherwise (D-03). What is kept for ever and costly to reverse first; then the largest unknown, since the web shell is live from the first stage; what is closest to implementation last.

| Part | Main question | Taken from |
|---|---|---|
| **A. Licences** | Is v1 open source — now with a cost of CI? Is the passkey library's licence accepted, or the check of a signature written on permissive libraries? — **decided (D-299, D-300); part A done**; see [Specification](#specification) | Q-33; Q-36; [explore: running](../explore/running.md) |
| **B. The shell and documents** | The technology of the web shell in the browser, which no section has decided; the format of the file of a document issued; whether the shell's renderer is used again on the server — **decided (D-301, D-302); part B done**; see [Specification](#specification) | [C14](3-components/c14-web-shell.md); [C13 documents issued](3-components/c13-presentation/07-documents-issued.md); the note from D-252 |
| **C. Code of others and keys** | The list of direct libraries; the tools that lock versions, copy sources, and check advisories; how releases are signed; how the key that signs community modules is kept — **decided (D-303, D-304); part C done**; see [Specification](#specification) | The note from D-222; [§4, the authenticity of module packages](4-cross-cutting.md#the-authenticity-of-module-packages) (D-218) |
| **D. Running** | Where v1 runs — a plain machine, the cloud as rented servers, free static hosting for the front page and documentation only; the tools of CI; the store of files allowing a holder other than an action — **decided (D-305, D-306); part D done**; see [Specification](#specification) | [explore: running](../explore/running.md); the note from D-284 |
| **Closing** | A blind paper test and a consistency check — **closed (D-307 – D-309)**; see [Closing](#closing-of-the-technology-section) | — |

**Boundary:** this section chooses technology for what the components decided; it does not reopen a component's decision unless a part names it openly as a change.

## Notes

- **How decisions are made here:** by analysis, from the component specifications. A short, time-boxed check in [`test/`](../test/README.md) only when a decision cannot be made otherwise (D-03).
- **Growth, as Fareza stated on 10 Nov 2026 ("grow far"),** read by Claude and agreed: v1 starts on one server, and **no decision may block splitting across many machines later**; one kernel per organisation is already a natural cut for that.
- **Limits from the standard:** it names no software, database, programming language, or storage format (`00-principles.md` §2). Its reference calculator is written in Python, but it is not normative and is deliberately simple; it is no basis for choosing a production language.
- **Starting point from the PoC,** measured in *Community OS MVP: Direction and Plan* (pp. 18–19, at commit `369c32b`): strengths — small functions, strong documentation, many tests; gaps — no lockfile and no CI, Windows-only paths in the build file, 29 files using a `sys.path` trick, few types.
