# Documents — Their Place in the System's Core

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 5 – 6 Dec 2026.*

**Status: partly landed** (6 Dec 2026). **Landed in the specification:** documents in the system's core — the four roles, what is slow in the graph and what is fast in the kernel, the ambition staged, what v1 holds ([§1 Documents](../spec/1-scope.md#documents), D-248); one layer of presentation ([§2 Presentation](../spec/2-architecture.md#presentation), D-249); no component of its own, the widening of components ([§2](../spec/2-architecture.md#widening-to-come), D-250). **Kept here, for the full design in step 5:** the gaps found, the tensions still open, the prior work, the trace and its findings, the outline, and the ten cases. Removed when step 5 has taken them; git keeps the history.

## Gaps found

Found by Claude on 5 Dec 2026, reading the decisions above.

1. **The content of a document is out of the system's reach.** [§1](../spec/1-scope.md) says a document is *"an entity with metadata and text"*; nothing decides where that text comes from, who extracts it, whether it is a fact, or whether it can be searched.
2. **No way to find a document by its content.** "What does the leave procedure say about X?" works only if an agent already knows which document, fetches it whole, and reads it. It does not work over thousands. The graph is enough as a semantic layer for meaning in the model, not for meaning inside free text (D-202).
3. **Provenance stops at the whole file.** A fact taken from a document points to the whole file, not to the page or the part where it stands.
4. **The path from a document to facts has no named form.** It works, but was never tested as a document case.
5. **Documents that arrive on their own** — an invoice by e-mail, a file in a shared folder — have no door. The doors in take JSON, web forms, and CSV.
6. **Personal data inside free text and files.** "Erase a person" does not reach free text — a limit stated openly (D-228). Keeping a document's text would widen it.
7. **Copies outside.** An outside agent that builds its own index of meaning from the files it fetches takes data out of the reach of the read gate and of redaction. Nothing says anything about that.

## Tensions still open

For the full design; the others were answered by the landing (D-248 – D-250).

1. **Not formalising too much.** There must always be a lowest path: a document that is only text in sections, with no slots and no rules.
2. **The grain of change.** Not every keystroke becomes a fact. When an edit becomes testimony must be decided.
3. **The way over.** Organisations will keep word processors for years: importing (a document → sections and proposed facts) and exporting are required.
4. **Formatted text and the standard.** The standard's value types are a closed list of seven, with no rich text (VALUE-1, VALUE-3; [`form/03-values.md`](../../uniti-standard/form/03-values.md) §2.1): an extension of the system's own, to be shaped so that it can be proposed.

## What is left to land

| Where | What | When |
|---|---|---|
| The components widened ([§2](../spec/2-architecture.md#widening-to-come)) and C13 | Parts A – G of [the outline](#the-outline-of-the-full-design-for-step-5) | Step 5 |
| [§5 technology](../spec/5-technology.md) | The format of a file issued — PDF or self-contained HTML | Step 6 |
| [§6 implementation](../spec/6-targets-and-conformance.md) | In which stage | Step 7 |
| [`standard-findings.md`](../standard-findings.md) | Formatted text, perhaps the form of a clause, once they prove themselves | After step 5 |

## Step 3a — prior work

*Surveyed by Claude on 6 Dec 2026; agreed by Fareza.*

| Work | How it works | Role it proves | The lesson for the system |
|---|---|---|---|
| **Akoma Ntoso** (OASIS LegalDocML, a standard for legal and legislative documents) | Every part of a document has a stable identifier by a naming convention (`eId`); when parts are renumbered, the earlier identifier is kept (`wId`) | 3. A source of meaning | **A clause's address is not its number.** "Clause 4.2" is a label that can change, not an identity — the same principle as the standard's: a number such as "PLG-001" is a property, not an identifier. A rule pointing to a clause's number would break when the clauses are renumbered |
| **Catala** (Inria; used to rewrite the computation of French income tax from its legal texts) | Code is written **beside the legal text** it implements; its structure follows the way law is written: **a general rule, then exceptions** | 3. A source of meaning | **The bridge between text and logic works for real tax law.** The difference: Catala is code written by programmers; the system has no code and is built by agents. **A question for 3b:** law is written as "a general rule, unless…" — can the standard's language of formulas state that shape cleanly? |
| **Accord Project** (Linux Foundation, Apache 2.0) | A contract template is **text + a data model + logic**; the variables in the text are checked against the data model before use; the result can be turned into other formats | 2. A view issued | **The shape of a template is proved:** text with slots pointing to the model, checked by a compiler. The difference: Accord writes its logic in TypeScript; in the system the logic stays in the module's computed properties and a template only places their results — this confirms "a template does not compute" |
| **Coda, Notion, Microsoft Loop** | Documents holding tables, formulas, and live data | 2. A view; 4. Work in progress | They show **a large demand** for one document holding text and data. But **the document itself becomes the source of truth**: data lives in its tables; Notion's synced databases are copies of rows. So a number in a shared document either **changes in silence** (live) or **goes stale** (a copy). The two times answer both: **live by default, frozen when issued, produced again exactly** |
| **Ricardian contracts** (an older idea from finance) | A contract readable by people and machines at once, **identified by its hash**, and signed | 1. Evidence; 2. A view issued | Already in line with the design: evidence is named by its fingerprint, and an issued document is frozen with its fingerprint |

**Conclusions:**

- **Every role is proved by at least one mature work:** evidence by Ricardian contracts, a view issued by Accord, a source of meaning by Akoma Ntoso and Catala.
- **No work holds all four roles in one system**, with two times, approval, and no code. That is the position particular to Uniti.
- **Two findings carried to 3b:**
  1. **A clause's address does not depend on its number.** Renumbering must not break the link from a rule to its clause.
  2. **The shape "a general rule, unless…".** Whether the standard's language of formulas states it cleanly is to be tested — in case 9 (the regulation) and case 2 (the procedure). If not, it may be a candidate finding for the standard.

**Limits of the sources.** Catala and Accord are taken from their projects' documentation; the state of the French tax project in 2026 could not be confirmed. The comparison of Coda, Notion, and Loop rests mostly on vendors' writing, used only as a picture of demand, not as technical fact. A link for LegalRuleML, named in the plan, was not confirmed.

**Sources:** [Akoma Ntoso naming convention](https://docs.oasis-open.org/legaldocml/akn-nc/v1.0/akn-nc-v1.0.html); [Akoma Ntoso, `eId` and `wId`](https://docs.oasis-open.org/legaldocml/akn-core/v1.0/os/part2-specs/os-part2-specs_xsd_Attribute_Group_idreq.html); [Catala (Microsoft Research)](https://www.microsoft.com/en-us/research/publication/catala-a-programming-language-for-the-law/); [Catala on GitHub](https://github.com/catalalang/catala); [Catala and the French tax code (Northwestern)](https://news.law.northwestern.edu/news/sarah-lawsky-worked-on-a-tax-law-code-that-the-french-government-deemed-officially-awesome/); [Accord, TemplateMark](https://www.mintlify.com/accordproject/template-playground/concepts/templatemark); [Accord, Cicero template library](https://github.com/accordproject/cicero-template-library); [Coda vs Microsoft Loop](https://coda.io/blog/tool-consolidation/coda-vs-microsoft-loop); [Coda vs Notion](https://www.zapier.com/blog/coda-vs-notion).

## Step 3b — the trace

*Traced by Claude on 6 Dec 2026 against the standard and the decisions; agreed by Fareza.* Six cases hold as expected; four give findings that change the thesis's shape, not its direction.

| # | Document | Expected | Found |
|---|---|---|---|
| 1 | An insurance policy | A view issued + a source of meaning | ✓, **sharpened.** Two things: **the policy's data** (insured, sum, period, premium) are facts; **the policy wording** belongs to the product, not to one policy, and changes rarely, as logic does. The issued document = the facts at (*T*, *R*) + the wording of the version in force at issue. Produced again exactly, since every fact records the version of the module used ([`form/01-facts.md`](../../uniti-standard/form/01-facts.md) §2) |
| 2 | A procedure for claims | A source of meaning | ✓ Steps that can be formalised become kinds of action, workflows, and constraints; steps of judgement stay text. **Where its text lives** — finding B |
| 3 | A memo requesting a purchase | Gone as a document | ✓ **Fully:** a kind of action, a proposal, an approval, the reason as text, the quotation attached. Nothing left |
| 4 | Minutes of a meeting | Work in progress; the discussion expires | **Partly wrong.** Decisions and follow-ups become facts. But **facts are never removed whole**, only their personal values ([§4, how long things are kept](../spec/4-cross-cutting.md#how-long-things-are-kept)): a discussion recorded as facts never expires. And in many organisations **approved minutes are a formal record**: draft minutes (work) → approved minutes (a view issued, frozen) |
| 5 | A monthly report with commentary | A view issued | ✓, **two findings:** a template holds **three kinds of content** — fixed text, computed values, and **prose written by a person for that issue**; prose needs paragraphs, lists, and emphasis, beyond plain text (finding D). **Commentary can go stale:** "sales fell 12% because…" was written for the numbers then; if they are later corrected, it no longer fits (finding E) |
| 6 | A signed supplier contract | Evidence + a source of meaning | ✓, **sharpened.** Its terms ("pay within 30 days", "a 1% penalty") are **not rules but facts** on the contract's entity, each pointing to its place in the file; the rule is general and in the module: "due date = invoice date + the contract's terms of payment". A truly special clause with no property in the module stays text for a person's judgement |
| 7 | A lab result in PDF | Evidence | ✓ Extraction into proposed facts, then approved. **A pointer to a place in the file is stable**, since the file is named by its fingerprint and never changes. Redaction already reaches the file's content (D-55) |
| 8 | A letter rejecting a claim | A view issued | ✓ **and shows the value of role 3:** the rule that rejected points to the policy's clause, so the letter **cites the clause by itself** — "under clause 4.2 of your policy". Frozen when sent, as evidence of what was told. Sending a file with a message is not in v1 |
| 9 | A regulator's circular | A source of meaning from outside | ✓ Its text is owned outside, versioned; a change calls for review of the rules pointing to the clauses changed. "A general rule, unless…" — finding H |
| 10 | A guide for contributing + a discussion of a module | A source of meaning + work in progress | **Answered, and not work in progress.** A discussion of a module is not temporary: it is **the record of why** the module took its shape. So it is **ordinary facts** in a module of Community OS — a concept "comment": author, time, text, reply to, about which module. No forum system in the core |

**Findings:**

| | Finding | Consequence |
|---|---|---|
| **A** | **Role 3 splits in two:** general text (procedures, policy wording, regulations) becomes **rules**; the terms of one case (one contract, one policy) become **facts** pointing to their place in the file | Contracts and policies are simpler than expected: facts and evidence |
| **B** | **General text of meaning lives in the graph, with the module, not in the kernel:** a rule may not refer to a particular entity, since an entity's identifier has no meaning ([`appendix/A-notation.md`](../../uniti-standard/appendix/A-notation.md) §2.3); and a module is installed by many organisations, so a rule cannot point to one organisation's kernel. It also fits Fareza's observation: a procedure changes rarely, as logic does | "The kind in the graph, the content in the kernel" to be refined as **"what is slow in the graph, what is fast in the kernel"** — for 3c. **A clause's address = the module's address + a stable name of the clause; its number is only a label** — the first finding of 3a answered |
| **C** | **Role 4 splits in two:** a private draft must be able to disappear, so it **must not be facts** — a space outside testimony, as the drafts of modules are; a shared discussion is a record of reasons, so it is facts, kept. This fills the gap "keeps context and reasons" | For 3c: a space of work outside the kernel |
| **D** | **A template holds three kinds of content**, and prose needs text richer than plain text | A form of the system's own; perhaps a candidate for the standard |
| **E** | **A signal "the numbers have changed since this text was written"** | Joins the locked signals of the [interface](interface.md) |
| **F** | **A pointer to a place in a file** = the file's fingerprint + a place (page, range of text, area); stable, since the file never changes | A small form, cheap |
| **G** | **The explanation carries the pointer to the clause** into the issued document | Roles 2 and 3 meet: the particular value |
| **H** | **"A general rule, unless…":** **inside one module it holds**, with `if … then … else` and helpers, each helper with its own address, so each can point to its clause ([`form/06-calculation-rules.md`](../../uniti-standard/form/06-calculation-rules.md) §2.2, §2.5). **Across modules it does not:** contributions are combined only in ways that do not depend on order ([§2.11](../../uniti-standard/form/06-calculation-rules.md)), so another module cannot override a value; for yes/no conditions, `all_match` and `any_match` suffice | **Not a blocker**: the owner of a rule must review and change its own module anyway. **Not a finding for the standard now**, watched only (Claude's recommendation, agreed) — the second finding of 3a answered |
| **I** | **A document may change roles:** draft minutes → approved minutes; a contract drafted inside (a view) → signed (evidence) | A life cycle: work → issued → evidence |

**No fifth role found** — also checked: a blank form, slides, correspondence, a spreadsheet of scenarios; each fits a role. **Two roles split in two instead** (findings A and C).

## Step 3d — one layer, and the outline of the full design

*Proposed by Claude on 6 Dec 2026; agreed by Fareza.*

### One layer of presentation, two outputs

| | **A. One layer — chosen** | B. Two layers |
|---|---|---|
| Shape | A document is **one more page pattern** — "a document": a flowing page of sections, formatted text, and slots by address; "issue" is **one more channel** beside the shell and MCP Apps | A form of templates of its own, its own vocabulary and life cycle |
| For | One form, one life cycle, one rule "no logic", one vocabulary; locked styling makes issued documents consistent; **producing at (*T*, *R*) the interface must already do**, for the signal "computed as of position *X*" | Each tuned apart |
| Against | The pattern "a document" has needs of its own (below) | Everything twice; the same rules kept in two places |

This is also what keeps templates in v1 at small cost, the condition of [3c](../spec/1-scope.md#documents).

**The needs of the pattern "a document":**

| Need | Answer |
|---|---|
| **"Produced again exactly"** while the shell's style may change in a new version | **What is exact is the content** — data, text, the template's version — not the pixels; **the legal copy is the file frozen at issue** |
| **Prose for one issue** (a report's commentary) | **A field of the action "issue"**, through the existing pattern of a form: the prose is a fact, with an author and a time, and the stale-text signal compares positions |
| **Letterhead, the organisation's identity** | The narrow parameter of brand (logo, one accent colour) suffices; an address block and a signature block are content, not style |
| **Official forms with a required layout** (for example a government's) | **Not in v1**, stated openly |
| **Locked signals in an issued document** | "As of position *X*" is printed; the rest — such as a value not computable in a letter — decided in the design |
| **Data leaving to an outside party** at issue | Written in the existing record of releases ([§4](../spec/4-cross-cutting.md), D-228) |

### Landing

The two topics **meet at role 2**; the rest lands apart:

| Part | Lands in |
|---|---|
| Role 1 (evidence) and role 3 (text of meaning) | Existing components: the graph, the kernel, the write gate, the module lifecycle |
| Role 2 (documents issued) | **With the [interface](interface.md)**, as one layer of presentation |
| Role 4 (private drafts) | After v1 |

The interface's outline gains two: **part B**, the page pattern "a document" and fields of prose; **part G**, "issue" as a channel.

### The outline of the full design (for step 5)

| Part | What |
|---|---|
| **A. Concept and boundaries** | The four roles; what is slow in the graph, what is fast in the kernel; documents born inside and from outside; what v1 holds |
| **B. Evidence** | The form of a pointer to a place in a file; a document's text as a searchable property; **the path from a document to facts as a named form** (gap 4); personal data in free text |
| **C. Text of meaning** | **The heart.** The form of a clause in a module — a stable address, its number a label, order, parent, formatted text; a rule's pointer to its clause, many to many, through helpers; the compiler's checks; review when a clause changes; texts from outside (regulations) as modules of their own; import through the Studio |
| **D. Formatted text** | The closed list — paragraphs, headings, lists, emphasis; where it may be used; search; redaction of personal data |
| **E. Documents issued** (with the interface) | The pattern "a document"; the action "issue"; freezing with a fingerprint; producing again; the stale-text signal; the record of releases. The file's format in [§5](../spec/5-technology.md) |
| **F. Discussion as facts** | Its pattern. **A question for step 5:** a concept "a comment on any entity" in a base module, or in Community OS only? |
| **G. After v1** | A space of private drafts, writing together, search by meaning, sending files — **their shape sketched so that v1 does not block them** |
| **Closing** | A paper test of the ten cases by a fresh session; a consistency check; candidates for the standard — formatted text, perhaps the form of a clause |

**Every gap found has a place:** gaps 1 – 4 and 6 in parts B – E. The other two:

| Gap | Direction |
|---|---|
| **5. Documents that arrive on their own** (an invoice by e-mail, a file in a shared folder) | **v1: through an outside agent** that fetches them, uploads, and proposes, through the existing doors; a door for e-mail after v1 |
| **7. Copies outside** — an agent building its own index from the files it fetches | **Stated openly as a limit**: it cannot be prevented by technique; governed by terms for agents, as for any outside party that receives data |

## Next step

**Step 3 of the [order of work](../README.md): made ready to land.** Its plan, agreed by Fareza on 6 Dec 2026:

| # | Sub-step | Gives |
|---|---|---|
| 3a | **Done** (6 Dec 2026, [above](#step-3a--prior-work)). **Prior work**, above all for role 3, the bridge between text and logic: formats that give every clause of a legal document an address (Akoma Ntoso), languages that tie rules to the legal text behind them (LegalRuleML, Catala), documents holding live data (Notion, Coda, Microsoft Loop) | Lessons from others |
| 3b | **Done** (6 Dec 2026, [above](#step-3b--the-trace)). **A trace of ten kinds of document** through the four roles, their outcomes expected approved before; traced by Claude | For each: what is really inside, which role, what is left with no place |
| 3c | **Done** (6 Dec 2026, [above](../spec/1-scope.md#documents)). **The smallest mechanism and the scope of v1**, the ambition of open point 1 answered | Directions for Fareza to approve |
| 3d | **Done** (6 Dec 2026, [above](#step-3d--one-layer-and-the-outline-of-the-full-design)). **One layer or two** with the [interface](interface.md); **the outline of the full design** for step 5 | Ready to land |

**The ten kinds of document**, with their expected outcomes, approved by Fareza on 6 Dec 2026:

| # | Document | Domain | Expected |
|---|---|---|---|
| 1 | **An insurance policy** issued to a customer | Insurance | **Two roles:** a view issued (the policy's data on its day of issue) and a source of meaning (its terms formalised into rules). It can be produced again exactly, by the two times |
| 2 | **A procedure for handling claims** | Insurance | A source of meaning: the steps that can be formalised become rules and workflows in modules; those that need judgement stay text that guides; every rule points to its clause |
| 3 | **A memo requesting a purchase** | Trading | **Gone as a document:** replaced by a kind of action, a proposal, an approval; the supplier's quotation attached as evidence |
| 4 | **Minutes of a meeting** | Any | Work in progress: decisions and follow-ups become facts; the discussion expires by its retention |
| 5 | **A monthly management report** with commentary | Trading | A view issued: numbers from readings, **prose commentary** written by a person — tests a template mixing text and numbers |
| 6 | **A signed supplier contract** | Trading | **Two roles:** evidence (the signed file) and a source of meaning (terms of payment formalised into rules) |
| 7 | **A lab result in PDF** from an outside lab | Clinic | Evidence: extraction into proposed facts pointing to their place in the file, then approved; personal data and erasure |
| 8 | **A letter rejecting a claim** to a customer | Insurance | A view issued, its reasons taken from the explanation of the numbers, frozen when sent |
| 9 | **A regulation from an authority** — a regulator's circular | Insurance | A source of meaning **from outside**, its versions changing over time; rules point to its clauses; a change of it calls for review |
| 10 | **A guide for contributing, and a discussion of a proposed module** | Community OS | A source of meaning (the guide) and work in progress (the discussion). **Not known:** tests whether a discussion can live as work in progress without becoming a forum system |

Cases 1, 5, and 8 test the bond with the interface, for 3d; case 10 is needed by Community OS in the milestone.
