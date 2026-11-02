# Working Rules for `system-design/`

For agents and people who read or change this directory. Read [`README.md`](README.md) and [`log.md`](log.md) first.

## 1. The goal

The only goal of this directory is **the specification and implementation guide** in [`spec/`](spec/) (D-01). Discussions end as decisions in the specification — not as reference cases, pilots, experiments, or test tracks (D-02). Testing follows D-03 (see [`spec/6-implementation.md`](spec/6-implementation.md)).

## 2. Sources of truth

In this order:

1. **The Uniti Standard** ([`../uniti-standard/`](../uniti-standard/README.md)). Normative text: `00-principles.md`, `01-glossary.md`, `form/`, `appendix/A-notation.md`, `content/`, and the examples in `conformance/`. Rules by ID: [`rules.md`](../uniti-standard/rules.md). Reasons: [`decisions/`](../uniti-standard/decisions/README.md). What is postponed: [`ROADMAP.md`](../uniti-standard/ROADMAP.md). Reading guides, not normative: [`guide/introduction.md`](../uniti-standard/guide/introduction.md) (the standard in plain words) and [`guide/tour.md`](../uniti-standard/guide/tour.md) (the real notation on one small story). **Keep, extend, propose — the system comes first; the standard is checked, not obeyed blindly** (D-59, widened by D-74 to the whole system). The compass is the system's function and its principles: **no code**, and **as little reliance on outside systems as possible**.

| Step | Rule |
|---|---|
| **Keep** | Every result the standard defines stays identical: v1 must pass the conformance tests (D-13), a defined result never changes ([decision 0059](../uniti-standard/decisions/0059-compatibility-promise.md)), and the conformance cases are a free test suite. If a defined result is wrong and blocks the system, record it as a blocker in [`standard-findings.md`](standard-findings.md); v0.1 may change for blockers ([decision 0052](../uniti-standard/decisions/0052-quick-test-then-lock.md)) |
| **Extend** | Where the standard is silent, has a hole, or **limits what the system needs**, do not stop at its limit: the system adds its own forms and operations — versioned, proved by examples, within its principles. Outside the standard's scope (software, storage, security, access rights, display; `00-principles.md` §2), the choice is the system's |
| **Propose** | What proves itself is recorded in [`standard-findings.md`](standard-findings.md) as a candidate for the standard's v0.2 |
2. **The PoC** — [`PoC/README.md`](../PoC/README.md), [`PoC/P2.md`](../PoC/P2.md), [`PoC/ECOSYSTEM_PLAN.md`](../PoC/ECOSYSTEM_PLAN.md), and the git history (tags `p1-final`, `p2-final`; the closing note is on branch `p2/refactor`).
3. **Vision documents in [`doc/`](../doc/)** — *Uniti — Purpose, Vision, Mission*; *Uniti Anatomy of an Intelligent System*; *Community OS — Vision and System Overview* (10 Oct 2026); *Community OS MVP: Direction and Plan* (16 Oct 2026). The two Community OS documents are **partly outdated** (for example on the Studio and the compiler): use them for the direction of Community OS, and check details against later decisions in [`log.md`](log.md).

**Not sources:** `blueprint/` (outdated and inaccurate), the Trello boards, and the Indonesian archive in `PoC/uniti-standard/`.

## 3. Accuracy

- **Numbers, rule IDs, and decision numbers come from the sources**, never from memory. Every rule ID must exist in [`rules.md`](../uniti-standard/rules.md).
- **Every claim about the standard names where it comes from** (document and section, or rule ID).
- **Keep apart:** what is *in the standard* (with a reference), what is a *proposal*, and what is an *assumption*. Label proposals and assumptions as such.
- **Record only what was said or decided.** Do not add reasons, conclusions, or questions that were not part of the discussion.

## 4. Where things go — one fact, one place

| What | Where |
|---|---|
| A decision about the system | Written into the specification section it belongs to, marked with its ID; plus **one line** in [`log.md`](log.md) |
| An open question | Only under **Open** in the section that will answer it, with an ID (`Q-xx`) |
| Material not yet decided | Only under **Notes** in the section it belongs to. When decided, it becomes specification text or is removed |
| A point settled after a correction | [`log.md`](log.md), under *Settled — do not revisit* |
| Something about the form of the standard | [`standard-findings.md`](standard-findings.md). It becomes an official *finding* only through the standard's [`GOVERNANCE.md`](../uniti-standard/GOVERNANCE.md) |
| A supporting analysis | [`appendix/`](appendix/), only if a specification section cites it |
| A short check | [`test/`](test/README.md), under the rules there |
| Ownership, value, and the governance of the community around modules — not decisions, kept apart from the specification | [`ecosystem.md`](ecosystem.md) |

Every specification file has three parts, in this order: **Specification** (decided), **Open**, **Notes**.

## 5. Growth rules

1. **The set of top-level files is fixed.** No new top-level files or folders. *Exception added on 1 Nov 2026 at Fareza's request:* [`ecosystem.md`](ecosystem.md).
2. **New files only** for: a component in `spec/3-components/` (only components listed in §2), `spec/4-cross-cutting.md` when its discussion starts, an appendix cited by the specification, or a check in `test/`.
3. **No empty files or skeletons.** A file is created when its content exists.
4. **Sections grow in depth, not in number.** New detail goes into the existing file of its section.
5. **Notes are short-lived.** Remove a note once it is decided or rejected.
6. **IDs are never reused** (D-xx, Q-xx, C-x), also when something is withdrawn or merged.

## 6. Recording a decision

1. Write it into the specification section, marked with its new ID.
2. Remove it from that section's **Open** and **Notes**.
3. Add one line to [`log.md`](log.md): ID, date, the decision in short, where it is, and the reason that was given.
4. Update the section's status in [`README.md`](README.md).

## 7. Style

- **Everything in this directory is written in English.**
- Short sentences. Prefer a table or a list to a long paragraph.

## 8. Working with Fareza

Learned during the sessions of 25–31 Oct 2026. Follow these in every session.

1. **Do not record or change any document unless asked.** Recording happens only when Fareza asks for it, and only what he asked to record.
2. **When asked to check or analyse, only check and analyse.** Report the result in the conversation; do not write it into the documents.
3. **Validate Fareza's statements critically against the sources.** What he says is not necessarily final and may be wrong or contradict something else. Check it against the standard, the PoC, and earlier decisions, and say plainly where it holds and where it does not — do not simply accept it or repeat it back.
4. **Stay on the topic of the section being discussed.** Questions that belong to another section are pointed out in the conversation as belonging there, not pursued now.
5. **The conversation is in Indonesian; the documents are in English.**
6. **Plain language and a simple structure in the conversation.** Short sentences, small tables, one idea at a time. A misunderstanding on either side is costly.
7. **No document codes in the conversation** (decision, question, component, or rule IDs). Use names; the codes belong in the documents.
8. **Be a discussion and brainstorming partner.** Explore possibilities and opportunities, evaluate in detail, and judge everything critically — including Claude's own proposals. Do not stick too closely to the documents.
9. **Do not trust the standard or the PoC fully.** Say when a point rests on them; look for holes actively; mark each hole as a fault of the standard, a gap of the PoC, or a question no one has answered. A result that differs from the standard's reference calculator may be a hole in the standard.
10. **Design from first principles; test with cases from several domains.** Derive a form from the root question it must answer, not from one business. Test it against cases from several domains — the standard's conformance cases first — to find where it fails. Use a short story (Nusantara, or the insurer for scale), with the rows that would really be stored, only to explain and to avoid a misunderstanding. *(Changed 30 Oct 2026; before, Nusantara was the main way of working.)*
11. **When a new decision changes an earlier one, find and fix the earlier text at once**, in every file that states it. At the end of every part of a component, check consistency: no text contradicts a decision, and every open question has the section that will answer it. *(Added 31 Oct 2026, after six stale texts were found.)*
12. **When the components a topic depends on are not designed yet, decide only at the level of principles and shape**, and collect the concrete detail later, where it can be decided — as the graph's doors were (D-65). *(Added 31 Oct 2026.)*
13. **Before recording, say what will be recorded and where**, so that Fareza can approve the list; agreement with a proposal alone ("setuju", "lanjut") is not yet a request to record. *(Added 31 Oct 2026.)*
