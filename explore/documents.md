# Documents — Their Place in the System's Core

*An exploration, not decisions ([rules](README.md#rules)). Discussed with Fareza on 5 – 6 Dec 2026.*

**Status: ready to land** (6 Dec 2026) — steps 3a – 3d done; one layer of presentation with the [interface](interface.md), and the outline of the full design, in [step 3d](#step-3d--one-layer-and-the-outline-of-the-full-design).

## The question

Fareza (5 – 6 Dec 2026): how far has the design thought about unstructured data — the organisation's documents — and how far should v1 take it? **Not as an addition beside the system, but with a place in its core**, whenever it is built.

Fareza's observations that shape it:

- The system already holds the organisation's logic, rules, and context as a graph that follows the standard. That logic changes **rarely**, and mostly to improve: efficiency and the like, not on a schedule.
- Documents change **often**, and many are **temporary**.
- Organisations have worked through documents for decades. The question is whether the design can **replace document-centric work**, not only store documents.
- Many outside tools exist for this — RAG and the like — but none was found that fits the design.

## What exists today

Decided before this topic. Documents are handled **as evidence, not as a source of knowledge**: the system treats a file as bytes it does not read.

| Layer | What is decided | Where |
|---|---|---|
| Storage | A file is kept in the attachment store, named by its fingerprint, so it never changes; in the organisation's folder, outside the databases; backed up, exported, copied to the standby | [C1 files](../spec/3-components/c1-kernel/01-concept.md#files) (D-34); [C1 physical form](../spec/3-components/c1-kernel/05-physical-form.md) (D-153) |
| Coming in | The door "upload a file" answers with the fingerprint; the file waits 24 hours; only its uploader may attach it; 25 MB a file, 1 GB a client in 24 hours | [C6](../spec/3-components/c6-doors-in.md#writing-in) (D-196, D-199) |
| Becoming testimony | An action carries attachments; the write gate checks they exist; a file never attached is removed | D-34 |
| Meaning | The document entity — kind, what it belongs to, date, issuer — as ordinary facts in the base module Documents | D-34, D-85 |
| Who may read | A file follows the read rules of the facts that refer to it, released whole | D-25, D-183 |
| Personal data | A file's content can be redacted, its fingerprint kept; it is kept as long as the facts that refer to it | D-55, D-229 |
| Finding | Through the entity that refers to it, or a named reading over Documents | [C6 reading out](../spec/3-components/c6-doors-in.md#reading-out) |
| The raw message | May be attached to its action as evidence, if the mapping is marked | [C6 messages from outside](../spec/3-components/c6-doors-in.md#messages-from-outside) |
| Search | Only over text properties marked searchable: exact, start of a word, part of a word. Search by meaning, with vectors, not in v1 | D-122, D-198, D-202 |

**The path from a document to facts exists, but only implicitly.** The standard itself has it: *"An AI assistant proposes exam scores from a scanned sheet, then the teacher approves them. The action: actor 'AI assistant', approver 'Kim', source 'scan'"* ([`form/01-facts.md`](../../uniti-standard/form/01-facts.md) §4). In the system: an outside agent reads the file, uploads it, and proposes an action with it attached and its reason; the write gate checks; a person approves. An agent states doubt by proposing, not by a number of confidence (D-201).

## Gaps found

Found by Claude on 5 Dec 2026, reading the decisions above.

1. **The content of a document is out of the system's reach.** [§1](../spec/1-scope.md) says a document is *"an entity with metadata and text"*; nothing decides where that text comes from, who extracts it, whether it is a fact, or whether it can be searched.
2. **No way to find a document by its content.** "What does the leave procedure say about X?" works only if an agent already knows which document, fetches it whole, and reads it. It does not work over thousands. The graph is enough as a semantic layer for meaning in the model, not for meaning inside free text (D-202).
3. **Provenance stops at the whole file.** A fact taken from a document points to the whole file, not to the page or the part where it stands.
4. **The path from a document to facts has no named form.** It works, but was never tested as a document case.
5. **Documents that arrive on their own** — an invoice by e-mail, a file in a shared folder — have no door. The doors in take JSON, web forms, and CSV.
6. **Personal data inside free text and files.** "Erase a person" does not reach free text — a limit stated openly (D-228). Keeping a document's text would widen it.
7. **Copies outside.** An outside agent that builds its own index of meaning from the files it fetches takes data out of the reach of the read gate and of redaction. Nothing says anything about that.

## The analysis

### Why RAG does not fit

The vision document *Uniti Anatomy of an Intelligent System* (p. 07) sets two views apart:

- **Common today, "model at the centre":** *knowledge is fed to the model, and the model decides what is true.*
- **Uniti, "model at the edge":** *memory and reasoning hold the centre. The model carries between them and the world.*

RAG is the purest form of the first view: documents cut up, turned into vectors, fed to a language model, and the model decides. Put in Uniti, it would make **a second source of truth**: a pile of text with no two times, no actor or approver, no read rule per part, nothing that can be computed. So every such tool feels like an addition. **The mismatch is with the system's anatomy, not a missing tool.**

### What a document does

A document has lasted for decades because it was the one medium that carries many functions in one thing that can change hands.

| What a document does | Examples | What the system has for it | Today |
|---|---|---|---|
| Records an event or a claim | Invoice, receipt, lab result, minutes of a decision | Facts in the kernel | Exists |
| Carries a request and its approval | Memo, request form, routing slip | Kinds of action, proposals, approvers, "my list", reactions | Exists |
| Freezes a point in time | "Report as of 30 Sep", a signed contract | The two times (*T*, *R*), identity | Exists, stronger |
| Crosses the organisation's edge | Purchase order, invoice between companies | Doors in and out, Uniti to Uniti | Exists |
| Computes | Spreadsheet, rate table | Computed properties, named readings | Exists |
| Presents | Monthly report, outgoing letter | Named readings, explanation | Partly: no composition, no prose |
| **Sets rules** | Procedure, policy, regulation, clauses of a contract | Modules — only the part that can be formalised | **The source text has no place** |
| **Thinks and drafts** | Drafts, meeting notes, analyses, proposals | — | **Gap** |
| **Keeps context and reasons** | Why something was decided, background, what people know but never wrote | Only an action's reason, as free text | **Gap** |

**Document-centric work is a workaround.** A document was the only medium that could carry a claim, a rule, a request, a signature, and a point in time together. The system already splits that bundle into better parts. So the question is not "how to store documents" but **"what is left once the bundle is opened"**.

### Two speeds

Fareza's distinction — logic changes rarely, documents often — matches the system's spine:

- **Most changes of a document are changes of facts**: a status, a number, a revised content. The kernel is built for fast, repeated change, with its history in two times.
- **The kind of a document** — the structure of a memo, the shape of a report, the frame of a contract — changes rarely, and to improve. That is the speed of **the graph**.
- **Temporary documents are work before testimony.** The pattern exists elsewhere — drafts of modules (draft → freeze) and proposals (proposed → decided) — but not for data and text.

So documents need **no third store**. They split along the two speeds that exist: **the kind in the graph, the content in the kernel**, plus **a layer of work before testimony**. That gives them a place in the core rather than beside it.

## The thesis: four roles of a document

*Proposed by Claude, the direction agreed by Fareza (6 Dec 2026).* In the system a document **stops being a container of truth** and takes one of four roles.

| Role | What it covers | Shape, as first seen |
|---|---|---|
| **1. Evidence** | Documents that come in from outside | Exists: a frozen file attached to an action. Added: extraction gives **proposed** facts that **point to their place in the file**, decided by a person |
| **2. A view** | Documents that go out, or are issued | **The direction is turned around.** Today a person writes a document and others copy its data out. Here the data produces the document at (*T*, *R*). When issued, its frozen copy is attached to the action that issues it. "The Q3 report as we knew it on 5 October" can be produced again exactly; a report never goes stale in silence |
| **3. A source of meaning** | Procedures, policies, regulations, contracts | The text split into sections or clauses, each an entity with its own address. **Every rule in a module points to the clause it formalises.** A clause that cannot be formalised stays text that guides a person's judgement, read by people and agents. When a clause changes, the system knows which rules to review; when a rule is questioned, it can show the text behind it — **a bridge both ways between text and logic** |
| **4. Work in progress** | Drafts, meeting notes, analyses, proposals | A space of work before testimony, with a life cycle: draft → proposed → decided. What matters becomes facts; the rest expires by its retention |

Role 3 is, in Claude's view, the one most particular to Uniti: procedures and systems have always run apart, and this is where they may be joined.

### Where search by meaning fits

As **a way in, not a source of truth** — as already decided for search: *"a way in, not the power of asking"* ([C6](../spec/3-components/c6-doors-in.md#reading-out)). An index of meaning answers only "start from which clause or section", and returns addresses. The answer still comes from facts, cards, and text with an actor and a time. So it can wait until after v1 without moving the core, if it is built as an index **derived from the kernel and rebuilt from it**, as the search index is, so that redaction reaches it.

### A first reading of how far v1 goes

Proposed by Claude on 5 Dec 2026, before the four roles; Fareza agreed, but felt something was missing — which led to the four roles. Kept as a floor, to be read again against them. *Read again in [3c](#step-3c--the-smallest-mechanism-and-the-scope-of-v1):* levels 0 – 3 hold for v1; level 4 after v1; level 5 in v1 through the Studio's draft operations, plus the form for clauses.

| Level | What | First reading |
|---|---|---|
| 0. Evidence | Unchangeable files, attached, read under rules | Exists |
| 1. A document as an entity | Metadata in the base module Documents | Exists; the module's content to be made precise |
| 2. A document into facts | An agent extracts and proposes, a person approves; a pointer to the place in the file as part of provenance | In v1: cheap, no new engine, core value |
| 3. A document's text searchable | The text kept as a text property **given by the agent or the uploader**, its source the file, marked searchable | In v1 in this form: no OCR or PDF parser in the core; extraction stays outside, its result testimony that can be audited |
| 4. Search by meaning | An index of vectors over content | Not in v1; designed as a derived index, rebuilt from the kernel |
| 5. Documents shape the model | A procedure read by an agent in the Studio becomes a draft module, the document its evidence | Partly exists (D-204); whether a draft may carry attachments to be checked |

## Tensions

Stated openly; none answered yet.

1. **The standard.** Its value types are a closed list of seven, with no rich text and no text holding references inside it (VALUE-1, VALUE-3; [`form/03-values.md`](../../uniti-standard/form/03-values.md) §2.1). A section as an entity with text and references fits. A template that places a computed value inside a sentence needs a form of the system's own — perhaps a candidate for the standard. To be checked, not assumed.
2. **No code.** A template must not compute. All logic stays in computed properties; a template only places their results.
3. **No interface in v1** ([§1 out of scope](../spec/1-scope.md#out-of-scope)). Documents are where people actually work. In v1 a conversation with an agent stands in for them. Whether that is enough to replace a word processor, or the full replacement comes only with an application layer, is open.
4. **Closed parts are touched:** the kernel (volume of text, retention), the graph (new forms), the evaluator (producing a view at *T*, *R*), the read gate (read rules per section), the doors out (a file with a message is not in v1), personal data (free text). Each would be **widened by new decisions, not reopened**.
5. **Not formalising too much.** There must always be a lowest path: a document that is only text in sections, with no slots and no rules.
6. **The grain of change.** Not every keystroke becomes a fact. When an edit becomes testimony must be decided.
7. **The way over.** Organisations will keep word processors for years: importing (a document → sections and proposed facts) and exporting are required.

## Open points

1. ~~**Is the ambition to replace documents born inside the organisation**~~ *Answered by [3c](#step-3c--the-smallest-mechanism-and-the-scope-of-v1):* yes, staged — the foundation in v1, a full word processor after.
2. ~~Are there kinds of document that fit none of the four roles?~~ *Answered by [3b](#step-3b--the-trace):* none found; roles 3 and 4 each split in two.
3. ~~Is this a component of its own, or new forms and duties spread over the existing components?~~ *Answered by 3c:* spread; no new component.
4. The layer of work before testimony: in the kernel with short retention, or a space of its own, like the drafts of modules? *Narrowed by [3b](#step-3b--the-trace), finding C:* facts are never removed whole, so a private draft that must disappear cannot be facts; a shared discussion is facts. *Answered by 3c:* a space of its own, outside the kernel, after v1.
5. ~~Where a document's text comes from (gap 1) and how a pointer to a place in a file is written (gap 3).~~ *Answered by 3c:* the text given by the agent or the uploader; the pointer is the file's fingerprint + a place (finding F of 3b).

## Links to other topics

- **[Interface](interface.md)**, closely. Role 2 here — a document produced from the data at (*T*, *R*) — and a screen there may be **one mechanism with two outputs**: a live screen, or a frozen issued document. Role 4 here — work in progress — needs a surface to edit, which is the shell. The two may prove to be one topic: **Uniti's layer of presentation**. *Concluded in [3d](#step-3d--one-layer-and-the-outline-of-the-full-design):* one layer, two outputs; role 4 after v1.

## Landing map

First reading only — which parts of the specification this may touch: [§1 scope](../spec/1-scope.md) (documents, the interface); the kernel; the graph (forms for kinds of document, templates, the base module Documents); the evaluator (views at *T*, *R*); the read gate; doors in (documents arriving) and doors out (issued files); the module lifecycle (drafts, rules pointing to clauses); [§4 cross-cutting](../spec/4-cross-cutting.md) (personal data); [§6 implementation](../spec/6-implementation.md) (in which stage); [`standard-findings.md`](../standard-findings.md) (text with references, if it proves itself).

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

## Step 3c — the smallest mechanism and the scope of v1

*Proposed by Claude on 6 Dec 2026; agreed by Fareza.*

**1. The ambition: replace documents born inside the organisation — staged.** The trace shows the design can do it: every such document breaks into parts that exist or are small.

| Born inside | Replaced by |
|---|---|
| Memo, request form | A kind of action + a proposal + an approval (**exists**) |
| Minutes | Decisions as facts + approved minutes as a document issued |
| Report | A view at (*T*, *R*), frozen when issued |
| Procedure, policy, policy wording | Text of meaning in the module, its rules pointing to its clauses |
| A contract drafted inside | A view issued → signed → evidence |
| Discussion | Ordinary facts in a module |

Documents from outside stay evidence until the other side also uses Uniti. **v1 builds the foundation** — roles 1, 2, 3, and discussion as facts; **the full replacement of a word processor** — private drafts, writing together live — **comes after v1**, as the heaviest part.

**2. The thesis refined** (findings B and C of 3b):

| Where | What |
|---|---|
| **The graph — what is slow** | Kinds of document, templates, **general text of meaning** (clauses of procedures, policies, policy wording, regulations) |
| **The kernel — what is fast** | Facts, files of evidence, issued documents frozen, discussions |
| **A space of work — before testimony** | Private drafts that may disappear. **Outside both; after v1** |

**3. The scope of v1:**

| Part | v1? | Reason |
|---|---|---|
| **A pointer to a place in a file** (fingerprint + page or range) on facts extracted | **Yes** | Cheap, core value; strengthens provenance |
| **A document's text as a searchable property**, given by the agent or the uploader | **Yes** | As first read (level 3); no OCR or PDF parser in the core |
| **A form for clauses in a module** + **a rule pointing to its clause**, checked by the compiler | **Yes** | The value particular to Uniti, at small cost: one form, one check. **Community OS needs it** for its guide for contributing |
| **Review when a clause changes**: at the installation of a new version, show the rules pointing to clauses changed | **Yes** | Only a comparison of two versions of a module, in the existing judgement of an installation |
| **Formatted text** (paragraphs, headings, lists, emphasis; a closed list) | **Yes** | Needed by clauses and by the prose of reports. A form of the system's own; perhaps a candidate for the standard |
| **A template + producing a document at (*T*, *R*) + freezing it when issued** | **Yes, on a condition** | Cheap **if it is one mechanism with the interface's views** — decided in 3d; if two layers, its cost rises and it returns to Fareza |
| **A signal "the numbers have changed since this text was written"** | **Yes** | Joins the shell's locked signals; cheap |
| **Discussion as facts** | **Yes, no new mechanism** | An ordinary concept in a module of Community OS |
| **Import**: a procedure → clauses + rules, proposed by an agent through the Studio | **Yes** | Through the existing draft operations, plus an operation "add a clause" |
| **A space of private drafts**, writing together | **After v1** | Needs new storage, retention, read rules, and a surface to edit: the heaviest part |
| **Search by meaning** | **After v1** | As decided before (D-202); designed as an index derived from the kernel |
| **Sending a file with a message** (for example a rejection letter) | **After v1** | In v1 the file is downloaded and sent by hand |

**4. No new component.** The parts spread over the existing ones: **the graph** — the forms of clause, template, formatted text, a rule's pointer to its clause; **the evaluator** — producing a document at (*T*, *R*), shared with the interface's views; **the write gate** — the action "issue" with its frozen file, and the pointer to a place in a file; **the module lifecycle** — review when a clause changes; **the shell** — a clause shown beside its rule.

**Consequences, stated openly:**

- v1 grows by **about four new forms and one path of issuing** — real, though small beside the interface.
- **The format of an issued file** (PDF or self-contained HTML) is decided in [§5](../spec/5-technology.md), as a matter of libraries.
- **Formatted text touches the standard's limit** — seven value types, no rich text ([`form/03-values.md`](../../uniti-standard/form/03-values.md) §2.1): an extension of the system's own; if it proves itself, a candidate in [`standard-findings.md`](../standard-findings.md).

## Step 3d — one layer, and the outline of the full design

*Proposed by Claude on 6 Dec 2026; agreed by Fareza.*

### One layer of presentation, two outputs

| | **A. One layer — chosen** | B. Two layers |
|---|---|---|
| Shape | A document is **one more page pattern** — "a document": a flowing page of sections, formatted text, and slots by address; "issue" is **one more channel** beside the shell and MCP Apps | A form of templates of its own, its own vocabulary and life cycle |
| For | One form, one life cycle, one rule "no logic", one vocabulary; locked styling makes issued documents consistent; **producing at (*T*, *R*) the interface must already do**, for the signal "computed as of position *X*" | Each tuned apart |
| Against | The pattern "a document" has needs of its own (below) | Everything twice; the same rules kept in two places |

This is also what keeps templates in v1 at small cost, the condition of [3c](#step-3c--the-smallest-mechanism-and-the-scope-of-v1).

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
| 3c | **Done** (6 Dec 2026, [above](#step-3c--the-smallest-mechanism-and-the-scope-of-v1)). **The smallest mechanism and the scope of v1**, the ambition of open point 1 answered | Directions for Fareza to approve |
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
