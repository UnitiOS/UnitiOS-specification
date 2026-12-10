# The inner technology

*In short:* this file holds the technology v1 is built with, inside the promises of [§5](../spec/5-technology.md). **The stack of v1:** Rust, with the compiler in the same language; **stack B** — a journal of our own with SQLite and DuckDB embedded, one folder per organisation — and stack A, PostgreSQL, the written fallback; the web shell in TypeScript and React; documents made by Typst on the server (D-151, D-301, D-302). No code of the PoC is used (D-156). The libraries are locked, copied, and checked at every build (D-304); v1 runs on an ordinary Linux server, its CI written as plain scripts, installed by pull (D-306).

## The stack of v1

*(D-113)* **Five items of technology** — the language, the storage, how the API and MCP are produced, language-model access, and tooling — make *(D-151)* **the stack of v1**, decided by analysis on the results of the prototype of the joint session on storage and speed ([C1 closing](../spec/3-components/c1-kernel/06-closing.md#closing)).

| Item | Decided |
|---|---|
| 1. Language | **Rust**, tried directly (D-123, D-126): its first gate passed (D-129, [the gate](../test/Q-15-rust-gate/README.md)), and the whole prototype — compiler, write gate, evaluator, kernel — ran in it, correct. The compiler in the same language (D-127) |
| 2. Storage for the kernel (C1) and the model store (C2) | **Stack B** ([C1, physical form](../spec/3-components/c1-kernel/05-physical-form.md#physical-form), D-121, D-125): a journal file of our own; the per-entity index and the value store in SQLite; the two-range cards in DuckDB; all embedded in one program, one folder per organisation; RocksDB in reserve for the index. **Stack A**, PostgreSQL at the centre, **the written fallback**. The graph: structures in memory. The module text: JSON (D-127, [C2, module text](../spec/3-components/c2-model-store/02-shape.md#module-text)) |
| 3. The API and MCP (C6) | **Feasible:** official MCP SDKs exist for Rust. The doors as [§5](../spec/5-technology.md#formats-seen-from-outside) states them; the library `rmcp` if it supports the current revision, otherwise a thin layer of our own — no pressure on the choice of Rust ([C6](../spec/3-components/c6-doors-in.md#the-shape-of-the-doors), D-195) |
| 4. Language-model access | **None in v1:** agents run outside v1 as MCP clients (D-08) |
| 5. Tooling | Rust's standard tools; the detail in [the libraries](#libraries) and [CI](#where-v1-runs-ci-and-the-store-of-files) |

| | |
|---|---|
| **Why B** | The only stack proved in the session: correct, Nusantara's targets met except where the evaluator computes (D-148), recovery after the process is stopped in the middle of writing. One program, easy to install on an organisation's own servers; one folder per organisation fits thousands of small organisations; the least reliance on outside systems |
| **Its risk, written down** | Replication, backup, and moving to the standby machine are assembled by us — in the layer where losing one confirmed action cannot be traded ([§6](../spec/6-targets-and-conformance.md#targets-and-failure-criteria)); SQLite at the scale of terabytes is unproved. Designed on paper in the [physical form](../spec/3-components/c1-kernel/05-physical-form.md) (D-153, D-154); tested in implementation |
| **The trigger for A** | B fails a test of implementation — cutting the power and crashes, replication, or the insurer's scale in full ([the load test of the whole system](3-testing.md#speed-and-load)). Then only the technology of storage is reopened, behind the kernel's doors; nothing above it changes |

Every component is designed, and none asks for what the stack cannot give: the doors in put no pressure on Rust (D-195); identity asked only a question of licence, answered by D-300 (D-309).

## What the PoC leaves

*(D-156)* **What the PoC leaves.**

| | |
|---|---|
| **Code** | **No code of the PoC is used in v1.** The PoC is Python on PostgreSQL; v1 is Rust on stack B (D-151). The first system is built new ([decision 0052](../../uniti-standard/decisions/0052-quick-test-then-lock.md), item 5); its components may be reused only if they follow the standard, and the PoC's kernel does not — its reading rule is not the standard's ([C1, relation to the first design](../spec/3-components/c1-kernel/README.md#relation-to-the-first-kernel-design)) |
| **Lessons** | Kept as a source, each taken up by the component that owns it: the double guard of "only appended" and a correction pointing at the fact it corrects (already in the kernel); refusals as data with a closed list of codes (already in the write gate); the Studio's closed steps, the catalogue, and the health of modules (C10, and the graph's part E); an agent building through the Studio's steps (the graph's part D) |
| **Python kept beside v1** | Not from the PoC: the standard's reference calculator, the translator from the standard's notation (D-127), and the session's judges (D-135) |

## Libraries

*(D-300)* **The passkey library: `webauthn-rs`**, under MPL-2.0 (checked 9 Dec 2026) — the first named exception of [§5](../spec/5-technology.md#the-two-filters).

| | |
|---|---|
| **Why** | The mature library for passkeys in Rust. MPL-2.0 binds only its own files: used unmodified, our duty is to say where its source is. It fits Apache-2.0 and the AGPL alike |
| **Not chosen** | Writing the check of a passkey signature ourselves — against "no cryptography of our own" (D-222): mistakes live in the checks of the protocol, not only in the primitives. `passki`, under Apache-2.0 — young (version 0.3), resting on one small maintainer, against the first filter, in code of security |
| **The rule it adds** | **A narrow exception to the first filter** (D-120): a licence that binds only its own files, for a library used unmodified, with no permissive library of the same maturity, its reason recorded in the list of libraries (D-304) |

*(D-304)* **The tools that guard code of others**, applying the five principles of libraries (D-222; [§4](../spec/4-cross-cutting.md#code-of-others--libraries)).

| # | Decision |
|---|---|
| 1 | **Rust:** versions locked in the lock file; the sources of libraries copied into the repository; **`cargo-deny` at every build** — licences against the first filter and its exception (D-120, D-300), the sources of packages, and the advisories of the RustSec database |
| 2 | **The browser's libraries (npm):** versions locked with their fingerprints; the packages copied into the repository; **install scripts switched off** — the main way of attack in npm; an audit of advisories at every build. The tool chosen at implementation ([its list](2-stages.md#matters-decided-at-implementation)) |
| 3 | **The list of direct libraries** (D-222, principle 1): one file in the repository of implementation. It starts with the libraries already decided — `webauthn-rs` (D-300), SQLite and DuckDB (D-151), the MCP library (D-195), Typst (D-302), React and React Aria (D-301); every other library added at implementation with its reason |
| 4 | **The format of the signature of a release** chosen at implementation ([its list](2-stages.md#matters-decided-at-implementation)), on one condition: **checkable offline with a common tool**, under a working key of D-303 ([§5](../spec/5-technology.md#releases)) |
| 5 | **A new version of a library taken only after a waiting period**, its length at implementation; who reviews an update: [operations](4-operations.md#unitis-own-installations) (D-329, D-309) |
| 6 | **A library patched in an emergency:** only through change control, recorded in the list of libraries with its report to the maintainers, removed when they release the fix; the exception of D-300 holds for it; **not cryptography of our own** (D-222, principle 4: no primitive or protocol written anew). **The process of security releases** — a fix kept private until published, how operators learn of it — in [operations](4-operations.md#unitis-own-installations) (D-292, D-309) |

## The web shell's technology

*(D-301)* **The web shell in the browser: TypeScript and React**, with **React Aria** (Adobe, Apache-2.0) for the behaviour of components — the keyboard, screen readers, the patterns of ARIA. What it promises: [§5](../spec/5-technology.md#the-web-shell).

| | |
|---|---|
| **Why** | The promises already made: WCAG 2.2 AA, the keyboard first, every pattern usable in a phone's browser (D-282, D-283) — the only choice with a mature base for them. The same renderer runs inside MCP Apps, an HTML document in a sandboxed frame ([C13 channels](../spec/3-components/c13-presentation/09-channels.md#channels)). The tools coding agents know best |
| **Not chosen** | Rust compiled for the browser (WebAssembly) — one language for the whole system, but its libraries of accessibility not mature; HTML from the server with little JavaScript — the simplest, but MCP Apps need the renderer inside the frame, and the editor of formatted text and the charts need JavaScript anyway |
| **Accepted openly** | Two languages and two sets of tools — Rust on the server, TypeScript in the browser — joined only through the doors (I-B5). The ecosystem of npm open to attacks on the supply chain: guarded by the principles of libraries (D-222), its tools in D-304 |

## The engine of documents

*(D-302)* **A document issued is made on the server by Typst** (Apache-2.0) used as a Rust library — **a second renderer, of the pattern "a document" only**, not the shell's renderer used again. The file it makes, PDF/A-2b, and its promises: [§5](../spec/5-technology.md#documents-issued).

| | |
|---|---|
| **Why** | One Rust program, no browser on the server. It renders one pattern of a closed vocabulary, so it stays small |
| **Not chosen** | A headless browser printing the shell's page — the look exactly the screen's, but a whole browser run on the server, against "as little reliance on outside systems as possible", heavy on an organisation's own servers, and no PDF/A; a file of HTML as the legal copy — the easiest, but no standard of archiving, printed differently by each reader |
| **Accepted openly** | Typst rests mostly on one small company, against the first filter's "nothing rests on one small vendor" (D-120): taken since it is mature with a large community, a failure touches the look of documents, not security, and it is used behind one boundary, replaceable — **a second named exception**, beside D-300, its reason recorded in the list of libraries (D-309). Typst does not yet make PDF/A and PDF/UA (the standard of an accessible PDF) at once (checked 9 Dec 2026); its PDF is tagged by default — **PDF/UA checked again at implementation**, if the law asks for accessible documents ([its list](2-stages.md#matters-decided-at-implementation)) |

## Where v1 runs, CI, and the store of files

*(D-306)* **Where v1 runs, CI, and the store of files** — landing the plan of [explore: running](../explore/running.md#the-plan) within D-120, D-299, and D-305.

| # | Decision |
|---|---|
| 1 | **Where v1 runs:** an ordinary Linux server; the cloud treated as rented servers (D-120). **The preview** one plain virtual machine — on Google Cloud while its credit lasts; what it holds: [the frame of implementation](2-stages.md#the-frame-of-implementation) (D-309). **Production** two machines, the main and a synchronous standby, and a backup outside both (D-153, D-154). **Free static hosting only for the front page and the documentation**, never the core |
| 2 | **CI:** the repository on GitHub, with **GitHub Actions** — free while the repository is public (D-299): a private repository is costly to work in; CI for public repositories is free ([explore: running](../explore/running.md#cicd)). **The steps of CI written as plain scripts that the workflow calls**, so that CI can move to another service without being written again — as little reliance on outside systems as possible. **CI cannot push to the main branch**, its access to the repository read and publish only (D-309) |
| 3 | **Installing by pull:** the server fetches a new build or release, **checks its signature** (D-305), installs, checks its health, and goes back to the old version on failure; the CI service holds no key to any server |
| 4 | **The store of files** (D-284, guard 3): **files named by their fingerprint, each with a list of its holders**; in v1 two kinds of holder — an action, and the waiting room of 24 hours (D-196); a file removed when no holder remains. **A file is read only through a holder its reader may read**; **redaction destroys the one copy for every holder** (D-309). **A space of work after v1 adds a kind of holder**, the store unchanged; attaching a space's item, and when a deleted chat lets go of its file, belong to the design of the space after v1 ([C13 after v1](../spec/3-components/c13-presentation/11-after-v1.md), D-309) |
