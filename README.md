# System Design — The First System Built on the Uniti Standard

This directory produces one thing: **the specification and implementation guide** for the first system built on the [Uniti Standard](../uniti-standard/README.md) ([D-01](log.md)). Working rules are in [`CLAUDE.md`](CLAUDE.md).

*Status on 6 Dec 2026: §1 and §2 done. **All ten components closed** — the kernel (C1), the graph (C2), the write gate (C4), the evaluator (C3), the module lifecycle (C10), identity (C7), the read gate (C12), reactions and clock (C5), doors in (C6), and doors out (C11), the last closed by D-215 (with D-216 after); the change tracker (C9) withdrawn, its duty in the evaluator (D-109). The review of the boundaries of all components closed (D-110); the joint session on storage and speed closed (D-155), deciding the stack of v1 (D-151); the paper test across the main paths closed (D-158 – D-162). **Done since:** §4 cross-cutting (5 Dec 2026, closed by a blind paper test, D-245); §5 technology (9 Dec 2026, closed by a blind paper test, D-309). **In discussion:** §6 (the clean edition, D-333, and the closing). *Since 6 Dec 2026, topics that may widen the design are explored apart, before they enter the specification: [`explore/`](explore/README.md) — documents, interface, and running.* **The order of work, agreed by Fareza on 6 Dec 2026** — the specification complete before building: (1) running made ready to land; (2) interface — a paper test, its scope in v1; (3) documents — the trace of kinds of document, its scope in v1, whether one layer of presentation with the interface; (4) landing in §1 and §2, new components listed, earlier texts fixed; (5) the new components designed in full, each closed by a paper test, the closed components they touch widened; (5a) one paper test across the main paths, the shell and documents included; (6) §5 technology; (7) §6 implementation. **Steps 1 – 4 done** (running, interface, and documents landed in §1 and §2, D-246 – D-251). **Step 5 done: the new components designed in full** — C13 presentation: parts A – F done (D-252 – D-271); parts A – J done (D-252 – D-283); **the closing done** — P1 – P4 (D-284 – D-291), with its [blind paper test](appendix/presentation-blind-test.md); the change control of §6 decided (D-292, D-293); **step 5a done** — the paper test across the main paths, second run (D-294 – D-298): eight chained stories as expected; founding an organisation by v1's own door (D-295) ([the result](appendix/main-paths-paper-test.md#result-of-the-second-run)); **now, step 6: §5 technology** — started 9 Dec 2026, by [its discussion plan](spec/5-technology.md#discussion-plan); part A, licences, done (D-299, D-300); part B, the shell and documents, done (D-301, D-302); part C, code of others and keys, done (D-303, D-304); part D, running, done (D-305, D-306); **§5 closed** by a blind paper test (D-307 – D-309). **Now, step 7: §6 implementation** — started 9 Dec 2026, by [its discussion plan](spec/6-implementation.md#discussion-plan) (D-310), parts A – F and a closing; part A begun: Community OS a registry and a home, not a parent (D-311), owner names by a signed certificate (D-312 – D-314, D-316), the maintainer's handbook (D-315); the frame and the point of freezing the format of the data (D-317, D-318); the last resort of recovery (D-319); **part A done**; part B done — stages by capability, the core every stage, the eight stages (D-320 – D-322); part C done — one component a folder of crates with one door crate, its manifest, the checker in CI from stage 1 (D-323 – D-325), Q-19 answered; part D done — the outside agent's test and what counts as passing (D-326, D-327), Q-23 answered; part E done — security releases, the review of libraries, backups off the machine, notices to the operator, a second person (D-328 – D-332); part F done — a clean edition made in place, the specification public at a locked version, the environment of Claude Code (D-333 – D-335). **Next:** Q-37 (C2), the clean edition, the closing. *D-278:* communication, a space of work, and an agent runtime outside v1, sketched at C13's closing ([explore](explore/work-and-communication.md)). *Agreed 7 Dec 2026:* what is kept for ever, contracts, security, and scope decided now; numbers, the visual design, exact writings, and heuristics decided at implementation, listed in §6; **the change control of §6 decided after C13, before step 5a**. How the work went, day by day: [`log.md`](log.md#history-of-this-directory); every decision has its line there.*

## Structure

| Place | Contents |
|---|---|
| [`CLAUDE.md`](CLAUDE.md) | Working rules: sources of truth, accuracy, where things go, how the directory may grow |
| [`log.md`](log.md) | One line per decision (D-xx), withdrawn questions, and points settled that must not be revisited |
| [`spec/`](spec/) | **The specification** — one file per section; a component file is created when its discussion starts, and becomes a folder when it outgrows one file |
| [`appendix/`](appendix/) | Supporting analyses that a specification section cites |
| [`test/`](test/README.md) | Short, time-boxed checks allowed by D-03 |
| [`tools/`](tools/README.md) | Scripts that check the directory itself: links, IDs, statuses. Not part of the specification |
| [`standard-findings.md`](standard-findings.md) | Candidate *findings* for the Uniti Standard |
| [`ecosystem.md`](ecosystem.md) | Notes on ownership and value in the ecosystem around modules; not decisions, not part of the specification |
| [`explore/`](explore/README.md) | Topics that may widen or re-evaluate the design, maturing before they enter the specification; not decisions |

## Sections

Statuses: **Not started**, **In discussion**, **Done**. A section is done when it has no open items.

| § | Section | File | Status | Open questions |
|---|---|---|---|---|
| 1 | Scope of v1 — purpose, in and out of scope, the shell, documents, users, when v1 is done | [`spec/1-scope.md`](spec/1-scope.md) | Done; widened by D-246 – D-248, D-251 | — |
| 2 | Architecture — places of content, mechanisms, principles, components and their boundaries, main paths | [`spec/2-architecture.md`](spec/2-architecture.md) | Done; its component questions move to the component files; main paths restated by the review of boundaries (D-110) | — |
| 3 | Components — one file or folder per component | `spec/3-components/` — [C1 kernel](spec/3-components/c1-kernel/README.md), [C2 model store](spec/3-components/c2-model-store/README.md), [C3 evaluator](spec/3-components/c3-evaluator.md), [C4 write gate](spec/3-components/c4-write-gate.md), [C7 identity](spec/3-components/c7-identity.md), [C12 read gate](spec/3-components/c12-read-gate.md), [C5 reactions and clock](spec/3-components/c5-reactions-and-clock.md), [C10 module lifecycle](spec/3-components/c10-module-lifecycle.md), [C6 doors in](spec/3-components/c6-doors-in.md), [C11 doors out](spec/3-components/c11-doors-out.md); [C13 presentation](spec/3-components/c13-presentation/README.md) and [C14 web shell](spec/3-components/c14-web-shell.md) added by D-250 | C1 kernel: parts A–F decided; E–F in the joint session on storage and speed, closed (D-153 – D-155). C2 model store (the graph): parts A–C, E, and F decided and closed — E with the module lifecycle (D-166), F's load and technology in the joint session (D-155), its closing (D-171); part D done as part G of the doors in (D-200 – D-205). C3 evaluator: parts A–H decided and closed (D-108); part I, knowing what changed, added (D-109). C4 write gate: parts A–G decided and closed (D-99). C10 module lifecycle: discussion plan agreed, with the graph's part E as its part D; parts A–F decided and closed (D-163 – D-169). C7 identity: discussion plan agreed, parts A–F and a closing; parts A–F decided and closed (D-172 – D-178). C12 read gate: discussion plan agreed, parts A–G and a closing; parts A–G decided and closed (D-179 – D-186). C5 reactions and clock: discussion plan agreed, parts A–F and a closing; parts A–F decided and closed (D-187 – D-193). C6 doors in: discussion plan agreed, parts A–G and a closing, the graph's part D as its part G; parts A–G decided (D-194 – D-204); the closing: the learning loop traced (D-205), the incoming mapping and the agent workflow entered (D-206), a blind paper test and a consistency check; **closed (D-207)**. C11 doors out: discussion plan agreed (4 Dec 2026), parts A–F and a closing; parts A – F decided (D-208 – D-213); the closing: the outgoing mapping entered (D-214), a blind paper test and a consistency check; **closed (D-215)**; after it, the path of a call from a property (D-216). C13 presentation, with step 5 of the order of work: discussion plan agreed (6 Dec 2026), parts A – J and a closing — the shell, presentation, documents, and the widening of closed components; part A decided (D-252); part B in five steps, decided and done (D-253 – D-257); part C in five steps, C1 – C3 decided (D-258 – D-261); C14 web shell: its file created, designed in part J | — |
| 4 | Cross-cutting — security, refusals and errors, personal data (CONCEPT-20), versions, observability, performance targets | [`spec/4-cross-cutting.md`](spec/4-cross-cutting.md) | Done (parts A – F and the closing: security, D-217 – D-222, Q-27 answered; refusals and errors, D-223 – D-226; personal data, D-227 – D-231; versions, D-232 – D-236; observability, D-237 – D-241; performance targets, D-242 – D-244; closed by a blind paper test, D-245) | — |
| 5 | Technology | [`spec/5-technology.md`](spec/5-technology.md) | **Done** — closed 9 Dec 2026 by a [blind paper test](appendix/technology-blind-test.md) (D-307 – D-309). *Before:* in discussion (the two filters decided, D-120; the module text in JSON, D-127; the stack of v1 — Rust, stack B, stack A the written fallback, D-151; what the PoC leaves, D-156); **step 6 started 9 Dec 2026** — [its discussion plan](spec/5-technology.md#discussion-plan), parts A – D and a closing; part A, licences, done — v1 open source under Apache-2.0 (D-299), the passkey library (D-300); part B, the shell and documents, done — TypeScript and React (D-301), PDF/A by Typst (D-302); part C, code of others and keys, done — the keys in two levels (D-303), the tools (D-304); part D, running, done — two kinds of release (D-305), where v1 runs, CI, the store of files (D-306); the closing — the keys completed (D-307), releases built twice (D-308), its notes (D-309) | — |
| 6 | Implementation — stages, testing, change control | [`spec/6-implementation.md`](spec/6-implementation.md) | In discussion (testing decided, D-03, D-14; the system's forms tested to the same bar, D-132; results of checks kept, D-135; reference loads and targets, D-114, D-115; where the joint session measures, D-124; change control, D-292, D-293); **step 7 started 9 Dec 2026** — [its discussion plan](spec/6-implementation.md#discussion-plan) (D-310), parts A – F and a closing; part A done (D-311 – D-319), Q-38 answered; part B done (D-320 – D-322); part C done (D-323 – D-325), Q-19 answered; part D done (D-326, D-327), Q-23 answered; part E done (D-328 – D-332); part F done (D-333 – D-335) | — |

**Order of work:** §1 → §2 → components, most impact first *(D-91, which replaced D-47 and D-31)*: (1) C1 kernel parts A–D, then C2 model store (the graph) parts A–C — done; (2) C4 write gate, C3 evaluator (C9 change tracker withdrawn, its duty in C3, D-109); a review of the boundaries of all components (agreed by Fareza, 6 Nov 2026) — done (D-110); then C1 parts E–F together with C3 and C2 part F (load, technology) as one session on storage and speed, by [its plan](spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) (D-111), which also decides most of §5 (D-113) — done (D-155); then **a paper test across the main paths** (write, read, reaction, and effect out to its hand-over; [its plan](appendix/main-paths-paper-test.md), D-157); (3) C10 module lifecycle with C2 part E (quality) — done (D-169); then the graph's closing (D-170) — done (D-171); C7 identity — done (D-178); C12 read gate — done (D-186); C5 reactions and clock — done (D-193); C6 doors in, with C2 part D (agents) as its part G — done (D-207); C11 doors out — done (D-215); (4) §4 — done (D-245); §5 — done (D-309); **now:** §6.

## Map of topics

Where each topic is decided: **one main place** per topic. Search [`log.md`](log.md) for the decisions behind it. When a section or a part file is added, it is added here ([`CLAUDE.md`](CLAUDE.md) §5).

**The whole system**

| Topic | Main place |
|---|---|
| Purpose, scope, users, when v1 is done | [§1 Scope](spec/1-scope.md) |
| The shell: its users, what v1 holds and what comes later | [§1](spec/1-scope.md#the-shell) |
| Documents: the four roles, slow in the graph and fast in the kernel, what v1 holds | [§1](spec/1-scope.md#documents) |
| Presentation: one layer, two outputs; views in modules over a generated base; locked style and signals; preferences | [§2](spec/2-architecture.md#presentation) |
| What the shell, presentation, and documents ask of the components — widening to come | [§2](spec/2-architecture.md#widening-to-come) |
| Step 5 — the full design of presentation, the shell, and documents: the discussion plan, parts A – J and a closing; the brakes on scale; where things are recorded | [C13 discussion plan](spec/3-components/c13-presentation/README.md#discussion-plan) |
| The web shell: its role and boundary | [C14](spec/3-components/c14-web-shell.md) |
| Presentation, part A: concept and boundaries — no new crossing or judge, asking as the reader, the page description the one contract; two paths; the four roles of a document as mechanisms | [C13 01 concept](spec/3-components/c13-presentation/01-concept.md) |
| Presentation, part B: the form of a view — B1 the inventory: what a view says and does not, the one formula a condition for showing, the parts of the form, the holes; B2 the form fixed, the content open, the style locked; one rule for every module; the frame; nine patterns, a composed page in place of the dashboard; B3 pointing by address and paths of references, parameters from a closed list of sources, a relative time, a condition for showing with three results, labels by context; B4 named parts, five closed operations of extending, published parts as a promise, open regions joined with them, copying; B5 the written form — `view`, `view_extension`, the example `shows`, numbered checks | [C13 02 form of a view](spec/3-components/c13-presentation/02-form-of-a-view.md) |
| Presentation, part C: text of meaning and formatted text — C1 the inventory: twelve places of text, what text says and does not, its costs, the lowest path, the holes; C2 formatted text — one model, a tree in the graph, the standard's text with the mark "formatted" in the kernel; C3 the clause, the language that holds, a reference between clauses; C4 a rule and its clause — the pointer, the citation, text from outside, review required; C5 import and proof — the numbered checks, the original file an attachment; part C done | [C13 03 text](spec/3-components/c13-presentation/03-text.md) |
| Presentation, part D: the generated base — computed from the model, three patterns, names from model addresses published, personal properties never a column of a generated list | [C13 04 generated base](spec/3-components/c13-presentation/04-generated-base.md) |
| Presentation, part E: composition and life cycle — a view checked at installation against the versions installed, a break refused with three ways out, navigation in the application, preferences pointing to nothing, removal, the door to fetch a package | [C13 05 composition and life cycle](spec/3-components/c13-presentation/05-composition-and-life-cycle.md) |
| Presentation, part F: preferences and locked signals — the base module Presentation, preferences as facts and their layers, the closed list of locked signals, the stale-text signal, the brand, preferences of accessibility | [C13 06 preferences and signals](spec/3-components/c13-presentation/06-preferences-and-signals.md) |
| Presentation, part G: evidence and documents issued — G1 the action "issue" and its reader; G2 evidence — the document, a pointer to a place, the path from a document to facts; G3 erasing within a document issued, discussion as facts | [C13 07 documents issued](spec/3-components/c13-presentation/07-documents-issued.md) |
| Presentation, part H: meeting the gates — a refusal naming its part, the official shell a person's application, a door pushing "changed", the checks of formatted text and pointers, one confirmation for a list of approvals | [C13 08 meeting the gates](spec/3-components/c13-presentation/08-meeting-the-gates.md) |
| Presentation, part I: channels — one page description for the shell and MCP Apps, content in MCP Apps read as the agent's session, the reader's language, notices | [C13 09 channels](spec/3-components/c13-presentation/09-channels.md) |
| Presentation, part J: the design system — the closed vocabulary of v1, inputs per value type, kinds of chart, the locked signals' behaviour, WCAG 2.2 AA, a phone's browser; the visual design through a prototype | [C13 10 design system](spec/3-components/c13-presentation/10-design-system.md) |
| Presentation, closing P1: after v1 — one meaning, several places of keeping; the space of work bound to the same meaning; the guards v1 keeps now | [C13 11 after v1](spec/3-components/c13-presentation/11-after-v1.md) |
| What content can and cannot express in the standard's v0.1 | [§1](spec/1-scope.md#what-content-can-express-in-standard-v01) |
| Principles and invariants — keep, extend, propose; no logic in code | [§2](spec/2-architecture.md#principles-and-invariants) |
| The components and their duties; the boundary review — three tests, each component's role in one sentence | [§2](spec/2-architecture.md#components) |
| Crossings and triggers: three crossings with one judge each, three triggers, seven rules, determinism; the main paths derived — write, read, reaction, an agent's request (not a path of its own), installing, effect out; *D-252:* show a page, issue a document | [§2](spec/2-architecture.md#main-paths) |
| Agents: one universal agent outside v1, its four roles | [§2](spec/2-architecture.md#agents) |
| Approval: at once, later by proposal, in advance | [§2](spec/2-architecture.md#approval) |
| Module lifecycle; Community OS and organisations; the Studio as a meta module | [§2](spec/2-architecture.md#module-lifecycle) |
| Community OS a registry and a home, not a parent; the organisation Uniti; owner names unique by a signed certificate of name, the registry by phase, organisations unregistered; the organisation's key in the certificate | [§2](spec/2-architecture.md#community-oss-place-and-owner-names) |
| Outgoing effects as facts; channels | [§2](spec/2-architecture.md#outgoing-effects-and-outside-systems) |
| Identity across organisations | [§2](spec/2-architecture.md#identity-across-organisations) |
| Migration | [§2](spec/2-architecture.md#migration) |
| Request keys, rejection records, projections, the simulated clock | [§2](spec/2-architecture.md#smaller-boundary-decisions) |
| Handing over to implementation: the clean edition, presenting to outside readers (D-337), how the repository of implementation reaches the specification, the environment of Claude Code | [§6](spec/6-implementation.md#handing-over-to-implementation) |
| Operations: security releases, the review of libraries, backups off the machine, notices to the operator, a second person | [§6](spec/6-implementation.md#operations) |
| The outside agent's test: what is judged, how it runs, what counts as passing | [§6](spec/6-implementation.md#the-outside-agents-test) |
| Component declarations (manifests): one component a folder of crates with one door crate, the manifest, the checker in CI | [§2](spec/2-architecture.md#component-declarations); [§6](spec/6-implementation.md#component-manifests) |
| Testing; the system's conformance suite — its forms tested to the same bar as the standard's; speed and load; looser rules for the joint session; the checks made, kept as a reference | [§6](spec/6-implementation.md#testing); [`test/`](test/README.md) |
| The four reference loads; targets and failure criteria | [§6](spec/6-implementation.md#reference-loads) |
| Implementation, step 7: the discussion plan — the frame, the stages, the component manifests, the outside agent's test, operations, handing over, and a closing | [§6](spec/6-implementation.md#discussion-plan) |
| The order of preparing — accounts, keys, domains (D-338) | [§6](spec/6-implementation.md#stages) |
| The frame of implementation: two environments, four phases; the point of freezing the format of the data and its gates | [§6](spec/6-implementation.md#the-frame-of-implementation) |
| The stages: cut by capability as vertical slices; the core of v1 every stage before freezing; the eight stages, their scope and exit, the rules for every stage | [§6](spec/6-implementation.md#stages) |
| The maintainer's handbook: after implementation, from the system that runs; records of what cannot be made again, made when it is made | [§6](spec/6-implementation.md#the-maintainers-handbook) |
| The paper test across the main paths: goals, paths, method, cases, the holes handed to it | [appendix](appendix/main-paths-paper-test.md) |
| Technology: where each item is decided; the two filters for every choice — licence, and where v1 runs | [§5](spec/5-technology.md#specification) |
| Technology, step 6: the discussion plan — licences, the shell and documents, code of others and keys, running, and a closing | [§5](spec/5-technology.md#discussion-plan) |
| v1's own licence — Apache-2.0, reviewed before v1 is offered outside the team; the passkey library and the narrow exception to the first filter | [§5](spec/5-technology.md#specification) |
| The web shell's technology — TypeScript, React, React Aria; the file of a document issued — PDF/A by Typst, a second renderer | [§5](spec/5-technology.md#specification) |
| The keys in two levels — a root offline, working keys for community modules and releases; the tools that guard libraries | [§5](spec/5-technology.md#specification) |
| Two kinds of release — builds for the preview by CI's key, releases by Fareza; where v1 runs; CI; the store of files with its holders | [§5](spec/5-technology.md#specification) |
| The key of names — held by Fareza until Community OS is live, then in its vault | [§5](spec/5-technology.md#specification) |
| The closing of the technology section: the blind paper test; the keys completed — purpose, certificates, revocation by the root, the list of genuine versions, the root replaced; a release built twice; the notes | [§5](spec/5-technology.md#closing-of-the-technology-section); [appendix](appendix/technology-blind-test.md) |

**The kernel** — [folder](spec/3-components/c1-kernel/README.md)

| Topic | Main place |
|---|---|
| What the kernel is; what may enter; files; a small kernel | [01 concept](spec/3-components/c1-kernel/01-concept.md) |
| One organisation; kinds of kernel (main, test, scenario, example) | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel) |
| Birth, relocation, export, destruction, recovery | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#life-cycle) |
| Personal data and redaction | [02](spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction) |
| The parts of an action and a fact; values; entities | [03 content](spec/3-components/c1-kernel/03-content.md) |
| Reading at two times; corrections and retractions | [03](spec/3-components/c1-kernel/03-content.md#reading-at-two-times) |
| The kernel's doors | [04 doors](spec/3-components/c1-kernel/04-doors.md) |
| Physical form and reliability: the layout per organisation, the journal, the value store, redaction, backup, upgrades, encryption, export, attachments, indexes; replication and the standby | [05 physical form](spec/3-components/c1-kernel/05-physical-form.md) |
| The joint session on storage and speed: principles (three layers, three needs of access, a test of feasibility), parts S1 – S9, looser rules of testing | [README open](spec/3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed) |
| The hypotheses of part S2, path by path; the unit of the storage of truth (a journal per action, a value store) — settled at the closing (D-155) | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s2--hypotheses-to-measure) |
| Reading needs added after S2: work lists, reading one's own writes, search (how far it goes in v1), indexes by action — tested in implementation (D-155) | [README open](spec/3-components/c1-kernel/README.md#reading-needs-added-after-s2) |
| The result of part S3: how deep "custom" goes; the two stacks and their weak points; the graph in memory; the language finalists and the small check; narrowed in part S4 (one stack measured, Rust tried directly) | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s3--two-stacks-to-measure) |
| The result of part S4: the three questions of the session; one prototype, one stack measured; the limits of the bench; the six steps and their budget; Rust tried directly; the three tiers of testing the compiler; synthetic data, the judge, tools | [README open](spec/3-components/c1-kernel/README.md#result-of-part-s4--the-test-bench) |
| Product facts checked for part S3, with their sources | [README notes](spec/3-components/c1-kernel/README.md#product-facts-checked-for-part-s3-13-nov-2026) |
| The closing of the joint session: the three questions answered, the hypotheses settled, the doors changed, the open risks and their triggers, the numbers left to implementation | [06 closing](spec/3-components/c1-kernel/06-closing.md) |

**The graph** — [folder](spec/3-components/c2-model-store/README.md)

| Topic | Main place |
|---|---|
| What the graph is; the boundary with the kernel; its disciplines | [01 concept](spec/3-components/c2-model-store/01-concept.md) |
| Module text — JSON, and the five guards of the format; module store; compiled model; compiler and its language | [02 shape](spec/3-components/c2-model-store/02-shape.md) |
| The format of the module text: its base (D-152); the mark for settings, the kind of action, and the extensions of the rule language (D-161); the read rule (D-181); the reaction (D-193); the incoming mapping and the agent workflow (D-206); the outgoing mapping (D-214) | [12 format](spec/3-components/c2-model-store/12-module-text-format.md) |
| The graph's doors — the 46 concrete doors | [03 doors](spec/3-components/c2-model-store/03-doors.md) |
| Values, units, choice lists | [04](spec/3-components/c2-model-store/04-vocabulary.md#values) |
| Concepts and properties; kinds of action; bridges | [04 vocabulary](spec/3-components/c2-model-store/04-vocabulary.md) |
| Calculation rules, constraints, extensions of the language, the meta view and its vocabulary | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints) |
| The module header; examples as proof, contract, teaching material | [05](spec/3-components/c2-model-store/05-rules-and-examples.md#the-module-as-a-whole-and-its-examples) |
| Settings | [06](spec/3-components/c2-model-store/06-settings.md) |
| Reactions | [07](spec/3-components/c2-model-store/07-reactions.md) |
| Mappings (outside systems, Uniti to Uniti) | [08](spec/3-components/c2-model-store/08-mappings.md) |
| Read rules (who may know what) | [09](spec/3-components/c2-model-store/09-read-rules.md) |
| Agent workflows (an agent's fence and brief) | [10](spec/3-components/c2-model-store/10-agent-workflows.md) |
| Base modules, the application, the birth package | [11](spec/3-components/c2-model-store/11-base-modules.md) |
| The graph's closing: part F item by item; where the module store lives (in [02 shape](spec/3-components/c2-model-store/02-shape.md#module-store)); the load map | [13 closing](spec/3-components/c2-model-store/13-closing.md) |
| Agents reading and building the graph; the learning loop — **part D, done as part G of the doors in (D-91, D-200 – D-205)** | [C6](spec/3-components/c6-doors-in.md#mcp-tools), from MCP tools to the learning loop |

**The write gate** — [file](spec/3-components/c4-write-gate.md)

| Topic | Main place |
|---|---|
| Discussion plan, parts A–G; duties already decided elsewhere; speed target — **closed** | [C4](spec/3-components/c4-write-gate.md#open) |
| What the write gate is and is not; its six disciplines; where an attempt starts | [C4](spec/3-components/c4-write-gate.md#concept-and-boundaries) |
| The seven stages of checking one action; what stops and what is gathered; several actions in one request | [C4](spec/3-components/c4-write-gate.md#checking-one-action) |
| Four kinds of actor, the system among them; agents acting for a person; the proof of approval; one fixed list of limits; a proposal that fails to record | [C4](spec/3-components/c4-write-gate.md#who-acts-and-approval) |
| What the gate checks of agents: tasks, limits as fences, the limit per period, approved proposals and their task | [C4](spec/3-components/c4-write-gate.md#agents-and-workflows-at-the-gate) |
| The closed list of special actions; retracting a type; "find or create" in the gate; merging duplicate entities | [C4](spec/3-components/c4-write-gate.md#special-actions) |
| Order and parallel checking; read sets; hot items; request keys | [C4](spec/3-components/c4-write-gate.md#order-and-actions-at-the-same-time) |
| Rejection records and the three sources of a reason; answers and warnings; "check only"; the gate's doors | [C4](spec/3-components/c4-write-gate.md#rejections-answers-and-doors) |
| The blind test of closing and its eleven fixes | [C4](spec/3-components/c4-write-gate.md#closing) |

**The evaluator** — [file](spec/3-components/c3-evaluator.md)

| Topic | Main place |
|---|---|
| Discussion plan, parts A–I; what goes to the joint session on storage and speed | [C3](spec/3-components/c3-evaluator.md#open) |
| What the evaluator is; what counts as a formula; its eight disciplines; the direction of speed | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| Free questions in v1: five kinds of question, only as answers | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| Its role per capability level, for people, and for agents; its boundaries with other components | [C3](spec/3-components/c3-evaluator.md#concept-and-boundaries) |
| One form of question; lists and reports as tables; comparison at several points; the module set for a past question; what a question may read; the five conditions of free questions | [C3](spec/3-components/c3-evaluator.md#the-questions-that-can-be-asked) |
| The parts of an answer; four outcomes, with "not answered"; new reason kinds; limits on cost, frozen rules never cut; how fresh an answer is | [C3](spec/3-components/c3-evaluator.md#honest-answers) |
| What a trace holds, rebuilt not stored; depth in levels; the formula always visible; five kinds of explanation; from a trace to words; filtering | [C3](spec/3-components/c3-evaluator.md#traces-and-explanations) |
| Yes/no questions: the mapping per user; "plus this action being checked"; "when may this change"; late knowledge | [C3](spec/3-components/c3-evaluator.md#yesno-questions) |
| Anticipating: a future *T*, what-if, a preview with a chosen module set, the impact in numbers; running examples; agents testing their proposals | [C3](spec/3-components/c3-evaluator.md#anticipating-and-testing) |
| What is kept ready: values and timelines for the latest *R*, who chooses, updates per action, four layers of proof; what projections are for, facts rearranged apart from projections, choosing the source; ready lists and "at least as of position *N*" | [C3](spec/3-components/c3-evaluator.md#what-is-kept-ready) |
| The evaluator's doors: two groups of callers, the read gate wrapping the evaluator, reading rights in two layers, the ten doors and their load | [C3](spec/3-components/c3-evaluator.md#the-evaluators-doors) |
| The blind test of closing and its nine fixes; the proof of "when may this change" and the tick of the clock — **closed** | [C3](spec/3-components/c3-evaluator.md#closing) |
| Knowing what changed: why the change tracker was withdrawn; two axes of change; following the order of actions; dependencies in two layers; "still valid?" for the write gate; conditions of reactions as timelines; changes of conditions for C5; three parts inside | [C3](spec/3-components/c3-evaluator.md#knowing-what-changed) |

**The module lifecycle** — [file](spec/3-components/c10-module-lifecycle.md)

| Topic | Main place |
|---|---|
| What the module lifecycle is and is not; its seven disciplines; packages from any source and the birth's installation judged here | [C10](spec/3-components/c10-module-lifecycle.md#concept-and-boundaries) |
| The draft workspace: several drafts and their base; who may start, read, change, and freeze; drafts of another owner's module; the authors recorded; the closed list of draft operations | [C10](spec/3-components/c10-module-lifecycle.md#the-draft-workspace) |
| Freezing: the seven stages of the freeze gate; freezing only from a person's own door; when the personal mark is required | [C10](spec/3-components/c10-module-lifecycle.md#freezing) |
| Quality — the graph's part E: three layers; the health measures; who confirms an expected result; the mark "at most one contribution" | [C10](spec/3-components/c10-module-lifecycle.md#quality) |
| Installing: the three closed steps and one confirmation; what is seen before deciding; the advance approval per module version; an overtaken cut | [C10](spec/3-components/c10-module-lifecycle.md#installing) |
| Modules in and out: the module package and its door; a draft sent home, offers; publishing to Community OS | [C10](spec/3-components/c10-module-lifecycle.md#modules-in-and-out) |
| The closing of the module lifecycle: the blind paper test, the gaps decided, the comparison with the plan | [C10](spec/3-components/c10-module-lifecycle.md#closing) |
| Discussion plan, parts A–F and the closing; the graph's part E (quality) as part D; what is touched only at the boundary | [C10](spec/3-components/c10-module-lifecycle.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C10 notes](spec/3-components/c10-module-lifecycle.md#notes) |

**Identity** — [file](spec/3-components/c7-identity.md)

| Topic | Main place |
|---|---|
| What identity is and is not; its five disciplines; the vault as credentials both ways; personal data in it minimal | [C7](spec/3-components/c7-identity.md#concept-and-boundaries) |
| A person's own door: two levels; the confirmation page and the passkey; bound to what was shown; what v1 builds for it | [C7](spec/3-components/c7-identity.md#a-persons-own-door) |
| Who comes: OAuth as MCP requires; the passkey as the only login; logins per organisation; addresses and routing; kinds of client; the actor by kind of client — answers Q-07 | [C7](spec/3-components/c7-identity.md#who-comes) |
| Agents and outside systems: a chat task as one allowing; one agent entity per client; a woken agent's token; signatures and keys of outside systems | [C7](spec/3-components/c7-identity.md#agents-and-outside-systems) |
| The life of an identity: invitations, several passkeys, lost devices and recovery, leaving and the handover list, erasure, relocation, operator access | [C7](spec/3-components/c7-identity.md#the-life-of-an-identity) |
| The vault: entering and never showing secrets; backup and the installation's key; only secrets entered in v1; replacing a secret | [C7](spec/3-components/c7-identity.md#the-vault) |
| The closing of identity: the blind paper test, the gaps decided — identity's own acts through the write gate, "take over", the confirmation link, relocation, addresses — Q-35 answered, the comparison with the plan | [C7](spec/3-components/c7-identity.md#closing) |
| Discussion plan, parts A–F and the closing; what is touched only at the boundary | [C7](spec/3-components/c7-identity.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C7 notes](spec/3-components/c7-identity.md#notes) |

**Reactions and clock** — [file](spec/3-components/c5-reactions-and-clock.md)

| Topic | Main place |
|---|---|
| What C5 is and is not: not a judge; never runs a formula; decides from the times in the kernel; how far it has run; one per kernel | [C5](spec/3-components/c5-reactions-and-clock.md#concept-and-boundaries) |
| The clock and "now": one clock per kernel; the instant and the tick; a scenario's clock; reactions in a scenario; rights in a scenario | [C5](spec/3-components/c5-reactions-and-clock.md#the-clock-and-now) |
| Deciding what fires: armed again only when no; by cause; fire what is already yes at installing; once per, two forms; the meaning of late; `exists` in a reaction's condition; an example's baseline | [C5](spec/3-components/c5-reactions-and-clock.md#deciding-what-fires) |
| A reaction's own action: the responsible person of a module's reactions; "told"; *since* and *learned*; the reason and the request key; what the consequence is given; the action in an example | [C5](spec/3-components/c5-reactions-and-clock.md#a-reactions-own-action) |
| Gathering and waking agents: the window; who stays; one group one firing; gathering only for agents; an agent at its limit | [C5](spec/3-components/c5-reactions-and-clock.md#gathering-and-waking-agents) |
| Reactions across time: pausing and resuming; a window at a cut; the firing log from the facts; the list of firings on knowledge later corrected | [C5](spec/3-components/c5-reactions-and-clock.md#reactions-across-time) |
| The closing of reactions and clock: the blind paper test, three proposals changed, the gaps decided — late by the day, the position of the change, tasks per period, installing and resuming, a window at a cut, once per key, scenarios, messages to own persons; the form of a reaction | [C5](spec/3-components/c5-reactions-and-clock.md#closing), [format](spec/3-components/c2-model-store/12-module-text-format.md#the-reaction) |
| Discussion plan, parts A–F and the closing; the holes of the reaction's draft per part; what is touched only at the boundary | [C5](spec/3-components/c5-reactions-and-clock.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C5 notes](spec/3-components/c5-reactions-and-clock.md#notes) |

**The read gate** — [file](spec/3-components/c12-read-gate.md)

| Topic | Main place |
|---|---|
| What the read gate is and is not; no judging of reading inside; the closed list of what passes it; seven disciplines; the floor; no hidden reader above the rules; the record of releases of personal values | [C12](spec/3-components/c12-read-gate.md#concept-and-boundaries) |
| Who reads: the reader per way out; an agent in a chat with no workflow; a woken agent; applications serving many persons, public pages | [C12](spec/3-components/c12-read-gate.md#who-reads) |
| The form of a read rule made final: the holes of the draft sorted; the mark "opened only when named"; the reason of a closed answer | [C12](spec/3-components/c12-read-gate.md#the-form-of-a-read-rule) |
| How it judges: the two layers kept; rights judged now; a closing that cannot tell; rules of several concepts | [C12](spec/3-components/c12-read-gate.md#how-it-judges) |
| What is released, and how: lists and counts over what is there, the scope always stated; how what is closed appears — values, entities, references, traces, provenance, files, the schema, search | [C12](spec/3-components/c12-read-gate.md#what-is-released-and-how) |
| Messages out and exports: a group that repeats; the address of a message; the notice "not sent"; the record of releases for messages and exports | [C12](spec/3-components/c12-read-gate.md#messages-out-and-exports) |
| Speed: rules sorted by what they read; kept values; an access path with the same answer; verdicts within one request; the record of releases before the answer leaves; where it is measured | [C12](spec/3-components/c12-read-gate.md#speed) |
| The closing of the read gate: the blind paper test, the gaps decided — narrowing an input, a value shown or used, a past *R*, closings for every reader, notices to own persons, the reader of a message, the record of releases, an agent acting only on what it may see — the comparison with the plan | [C12](spec/3-components/c12-read-gate.md#closing) |
| Discussion plan, parts A–G and the closing; the form of a read rule made final as part C; what is touched only at the boundary | [C12](spec/3-components/c12-read-gate.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C12 notes](spec/3-components/c12-read-gate.md#notes) |

**Doors in (API and MCP)** — [file](spec/3-components/c6-doors-in.md)

| Topic | Main place |
|---|---|
| What the doors in are and are not; the one edge of the network; generated or fixed doors, none by hand; the closed list of refusals at the door; no meaning kept; the one touch of the kernel | [C6](spec/3-components/c6-doors-in.md#concept-and-boundaries) |
| One list of doors, two protocols; doors named by address; stability across versions and the report before installing; hints; the named reading; the MCP library | [C6](spec/3-components/c6-doors-in.md#the-shape-of-the-doors) |
| Writing in: the body of an action; the default valid time; several actions and request keys; answers in both protocols; the general door and its right; files waiting; writing in a scenario | [C6](spec/3-components/c6-doors-in.md#writing-in) |
| Messages from outside: answers to our calls, refusals by the recipient, senders one or many, the match, what the sender is told, formats and NFC, the raw message | [C6](spec/3-components/c6-doors-in.md#messages-from-outside) |
| Reading out: the doors for reading and "what refers to it"; one shape for every cell; the named reading; search; explanation in words; my list, documents, pinning | [C6](spec/3-components/c6-doors-in.md#reading-out) |
| Limits of mechanism: what is counted and per whom; four counts; starting numbers; who changes them; failed passkeys and signatures; what the caller is told | [C6](spec/3-components/c6-doors-in.md#limits-of-mechanism) |
| MCP tools: what an agent's list holds, by caller; the list not the guard; the joint way above a threshold; the tool "my task"; tools only; the list's change; MCP's authorisation checked | [C6](spec/3-components/c6-doors-in.md#mcp-tools) |
| Agents at work: the workflow's holes sorted; limits by person or branch; the limit per period in a chat; acting only on what may be seen; the group through "my task"; stating uncertainty; the door "rejections"; a dead entry | [C6](spec/3-components/c6-doors-in.md#agents-at-work) |
| The form of the model for agents: a map and cards; free questions use every module of the set; errors back to the agent; measures as computed properties; no other names or hints for now; the graph as a semantic layer; the test with language models | [C6](spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents) |
| Building through the Studio: the Studio's agent an ordinary workflow; drafts as map and cards with their holes; no whole module text from an agent; a measure's definition chosen by a person | [C6](spec/3-components/c6-doors-in.md#building-through-the-studio) |
| The learning loop of agents: five ways of learning traced; the doors "corrections" and "repeated questions"; no agent drafting its own fence | [C6](spec/3-components/c6-doors-in.md#the-learning-loop) |
| The closing of the doors in: the blind paper test, a missing entity counted as not there for an agent, a refused message sent again from "my list", the door "corrections" sharpened | [C6](spec/3-components/c6-doors-in.md#closing), [appendix](appendix/doors-in-blind-test.md) |
| The closing of presentation: the blind paper test, the title of an entity, a pointer naming the document, what can really break a view | [C13](spec/3-components/c13-presentation/README.md#discussion-plan); [appendix](appendix/presentation-blind-test.md) |
| Discussion plan, parts A–G and the closing; the graph's part D (agents) as part G; the incoming mapping and the agent workflow brought in; what is touched only at the boundary | [C6](spec/3-components/c6-doors-in.md#discussion-plan) |
| The questions moved here, all answered — the stability of the doors, the MCP tools, the form of the model for agents, the learning loop | [C6 open](spec/3-components/c6-doors-in.md#open) |
| Duties already decided elsewhere; the notes gathered for it and for agents | [C6 notes](spec/3-components/c6-doors-in.md#notes) |

**Doors out** — [file](spec/3-components/c11-doors-out.md)

| Topic | Main place |
|---|---|
| What the doors out are and are not; the one edge outward; their work read from the facts through the evaluator; "once" stated honestly — the mark "safe to send again" and the result "outcome unknown"; no meaning kept; the closed list of refusals | [C11](spec/3-components/c11-doors-out.md#concept-and-boundaries) |
| Channels and the shape of a call: HTTP — methods, bodies, values, headers, the key of the sending; the closed list of ways to prove who calls; e-mail through SMTP; destinations refused, opened only by the operator; limits stated openly | [C11](spec/3-components/c11-doors-out.md#channels-and-the-shape-of-a-call) |
| The outgoing mapping and its content: one property per field, the recipient and its address, a group that repeats, "not sent" and its three reasons, pairs between Unitis written once, the examples, a workflow's summary | [C11](spec/3-components/c11-doors-out.md#the-outgoing-mapping-and-its-content) |
| Delivering once: keys per channel; what comes back, in three states; giving up; the result as a fact, with its fingerprint; order per recipient and entity; sending again as a new decision; going on after a crash | [C11](spec/3-components/c11-doors-out.md#delivering-once) |
| Waking agents: a short check of a real platform; waking as an outgoing mapping about the task; two ways of carrying the permission — a token per task, a key per workflow — and the risk of the second; a platform not reached; a fixed list in a field | [C11](spec/3-components/c11-doors-out.md#waking-agents) |
| Limits, and kinds of kernel: per organisation, per destination, the ceiling per mapping per day; what may leave a test kernel; the load map; the target of 5 seconds on our side | [C11](spec/3-components/c11-doors-out.md#limits-and-kinds-of-kernel) |
| The closing of the doors out: the blind paper test, a destination refused, the order of the checks before a message leaves, the ceiling's day, reads under a key per workflow, the number of a message in a header | [C11](spec/3-components/c11-doors-out.md#closing), [appendix](appendix/doors-out-blind-test.md) |
| Discussion plan, parts A–F and the closing — **closed**; the outgoing mapping brought in; what is touched only at the boundary | [C11](spec/3-components/c11-doors-out.md#discussion-plan) |
| Duties already decided elsewhere; the notes gathered for it | [C11 notes](spec/3-components/c11-doors-out.md#notes) |

**Cross-cutting** — [file](spec/4-cross-cutting.md)

| Topic | Main place |
|---|---|
| Security: the map of attackers — seven attackers, what guards each, what is still open; the limit of a person carrying out what they may see | [§4](spec/4-cross-cutting.md#the-map-of-attackers) |
| The authenticity of module packages: signed by the home; the keys; the fourth check; a signature not yet checkable; two versions with one number; the weakest point | [§4](spec/4-cross-cutting.md#the-authenticity-of-module-packages) |
| Backups at rest and raw access: backups encrypted per organisation, the installation's key in two places, destruction by destroying the key, raw access on a running machine stated openly with two promises | [§4](spec/4-cross-cutting.md#backups-at-rest-and-raw-access) |
| Watching attacks: who is told of what; nothing switched off automatically; a summary recorded as a fact over a threshold; who is told as content | [§4](spec/4-cross-cutting.md#watching-attacks) |
| "Not there" and "closed": guessing by identifier all but impossible; "find or create" by a value the real way; stated openly with four guards, a Studio warning among them | [§4](spec/4-cross-cutting.md#not-there-and-closed) |
| Libraries: five principles — few with reasons, locked and copied, updated on purpose, no cryptography of our own, releases signed; part A compared with the plan and closed | [§4](spec/4-cross-cutting.md#code-of-others--libraries) |
| Refusals and errors: the inventory of ten families, four findings; one catalogue of codes for the whole system | [§4](spec/4-cross-cutting.md#the-inventory-and-one-catalogue-of-codes) |
| The shape of the catalogue: five columns; trying again — four values, the heaviest for an answer; the full list at the closing of part B | [§4](spec/4-cross-cutting.md#the-shape-of-the-catalogue-and-trying-again) |
| The language of messages: the reader's language in order; a module's message in another language marked; for agents the code; the system's own texts translated as content, Indonesian and English in v1 | [§4](spec/4-cross-cutting.md#the-language-of-messages) |
| The catalogue of codes: 58 codes and 4 warnings, by family — 61 since, with `held_by_law`, `form_version_unknown`, and `writing_closed`; the results of sending and their reasons; what is left out; the closing of part B — nine cases, the heaviest mark per answer, per cell, per action | [§4](spec/4-cross-cutting.md#the-catalogue-of-codes) |
| Personal data: the inventory — what is decided, and eight holes handed to steps 2 – 4 | [§4](spec/4-cross-cutting.md#the-inventory) |
| The rights of the person the data is about: the reach of erasure in groups by role; a hold for a duty of law; "give a person their data"; the record of releases kept at erasure; no tiers in v1 | [§4](spec/4-cross-cutting.md#the-rights-of-the-person-the-data-is-about) |
| How long things are kept: two kinds of record; per record, who sets it, and the defaults; erasure by time — a reaction proposes, a person confirms in groups; when a hold ends | [§4](spec/4-cross-cutting.md#how-long-things-are-kept) |
| The address of origin: kept whole apart in the technical log for 30 days, the one exception; a personal value erasure cannot reach lives at most 30 days | [§4](spec/4-cross-cutting.md#the-address-of-origin) |
| The closing of part C: the form `hold`; a redacted value "redacted" at every *R*; six cases; part C closed | [§4](spec/4-cross-cutting.md#closing-of-part-c) |
| Versions: what has a version — the standard's promise, modules, the format, storage, base modules, releases, export, between Unitis; ten holes handed to steps 2 – 4 | [§4](spec/4-cross-cutting.md#what-has-a-version) |
| The versions of the module text format: the meaning follows the version the content was written for; version 2 of a form; a form taken into the standard; numbering the checks | [§4](spec/4-cross-cutting.md#the-versions-of-the-module-text-format) |
| The versions of the system: the system's own promise; release numbers; the fixed doors only grow, MCP one revision back; the catalogue only grows; exports versioned, relocation forward only; nothing retired in v1 | [§4](spec/4-cross-cutting.md#the-versions-of-the-system) |
| Between Unitis: a package with a form version not read refused, naming the first release; the protocol of messages a fixed door, a new signature beside the old | [§4](spec/4-cross-cutting.md#between-unitis) |
| The closing of part D: the checks of the format numbered, the table of sources, `reading` added to the forms; five cases; part D closed | [§4](spec/4-cross-cutting.md#closing-of-part-d) |
| Observability: the signals that exist, on the operator's side and the organisation's; six holes handed to steps 2 – 4 | [§4](spec/4-cross-cutting.md#what-signals-exist) |
| What the operator sees: the health of the installation, nine measures; alarms and watch, by the system itself; a chain that fails closed for writing; what the technical log holds | [§4](spec/4-cross-cutting.md#what-the-operator-sees) |
| What the organisation sees: "my list" the one place for what asks a person to act; business work lists in named readings; agents reading the list | [§4](spec/4-cross-cutting.md#what-the-organisation-sees) |
| The boundary between operator and organisation: only state and numbers cross; the door of the state of the installation; a broken chain on the organisation's side; the operator's notices | [§4](spec/4-cross-cutting.md#the-boundary-between-operator-and-organisation) |
| The closing of part E: the operator's notice recorded as a fact; the e-mail when writing is closed the one exception; six cases | [§4](spec/4-cross-cutting.md#closing-of-part-e) |
| Performance targets: what exists, the open risks, seven paths with no target | [§4](spec/4-cross-cutting.md#what-targets-exist) |
| Targets for the paths with none; the chain checked in the background | [§4](spec/4-cross-cutting.md#targets-for-the-paths-with-none); the numbers in [§6](spec/6-implementation.md#targets-and-failure-criteria) |
| The closing of part F: what is measured; failure for the new targets; erasing a group | [§4](spec/4-cross-cutting.md#closing-of-part-f) |
| The closing of the cross-cutting section: the blind paper test, ten gaps decided — the layers kept, the system's own e-mails, while writing is closed, the first release in the freeze record, erasure by entity and property and by period | [§4](spec/4-cross-cutting.md#closing-of-the-cross-cutting-section); [appendix](appendix/cross-cutting-blind-test.md) |
| Discussion plan, parts A–F and the closing — security added, part A in six steps, closed; part B in four steps, closed; part C in five steps, closed; part D in five steps, closed; part E in five steps; numbering the checks of the format in part D, libraries added | [§4](spec/4-cross-cutting.md#discussion-plan) |
| Duties already decided elsewhere; the notes handed over by the components, all taken up | [§4 notes](spec/4-cross-cutting.md#notes) |

**Outside the specification:** candidate findings for the standard — [`standard-findings.md`](standard-findings.md); ownership and value — [`ecosystem.md`](ecosystem.md); topics that may widen the design — [`explore/`](explore/README.md); paper tests — [`appendix/`](appendix/).

## Related directories

- [`uniti-standard/`](../uniti-standard/README.md) — the standard this system is built on. Where it defines a result, the system follows it; where it is silent or has holes, the system decides and records a candidate finding ([`CLAUDE.md`](CLAUDE.md) §2).
- [`PoC/`](../PoC/README.md) — the closed prototypes: a source of lessons, not a code base.
- [`doc/`](../doc/) — vision documents (PDF).
