# C1 — Kernel: Doors

*In short:* the ten logical doors the kernel offers, with their callers, what each takes and gives, and its assumed load; the order guard; finding an action by its request key; and reading references backward.

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Doors

*(D-48)* What the kernel offers to other components. Only C4 and C3 call it for facts (D-109), and C10 for installation facts when resolving a module set (D-65); C12 fetches the files and rejection records it releases (D-110), and the existence of entities (door 10); doors, identity, reactions, and the rest never touch it directly (D-30) — *except, the one named exception (D-194):* the doors in store a file uploaded before its action directly in the attachment store (door 7), a waiting room, not yet testimony ([C6](../c6-doors-in.md#concept-and-boundaries)). Each door also states its **load**, as the first entry of the load map (D-49). The numbers are **assumptions** for Nusantara (about 6,000 actions and 150,000 facts a day).

| # | Door | Callers | In → out | Load (assumed) |
|---|---|---|---|---|
| 1 | **Add an action** | C4 | An action with its facts, and the order number it follows → its order number, or an error. *D-155:* also **a group of actions** in order, under the same order guard | About 6,000 a day; peaks perhaps ten times that; migration 40 a second (Q-25); about 25 facts per action on average |
| 2 | **Facts that hold** | C4, C3; C10 for installation facts (D-65) | Entity, property, *T*, *R* → the facts in force with their provenance (D-45). Also **in batches**: many questions at once | **The most frequent.** Every check of a rule reads several; a report reads thousands |
| 3 | **Scan one property** | C3 | Property, *T*, *R*, optionally a filter on the value → every entity with its facts in force. *D-155:* a variant — **several properties at once** for a set of entities, at (*T*, *R*), **sorted per entity**, served from the two-range cards, for heavy reports | **The heaviest.** Example: every receipt in the Surabaya warehouse. Mostly served through projections |
| 4 | **History** | C3 | Entity, property, a range of valid time, *R* → the values in order across the range | Medium; for computations over a period, such as a price across a month |
| 5 | **Whole entity** | C4, C3 | Entity, *T*, *R* → all its properties in force | Frequent; for example checking required properties, or showing one customer |
| 6 | **Stream of changes** | C3, the one follower for meaning (D-109); export, once released by C12 with the organisation as reader (D-110) | From order number *N* → actions and facts in order | Continuous but light: each action is read once by each follower |
| 7 | **Attachments** | C6 (storing), C4 (does it exist), C12 (fetching a file it releases, D-110); *D-354:* C13 (storing the file of a document issued) | Store a file → its fingerprint; fetch a file; does it exist (D-34); *D-355:* its holders — the facts that refer to it, from its list of holders (D-306), for C12 releasing a file | Rare, but large data |
| 8 | **Rejections** | C4; C12, reading them for any reader, filtered (D-98, D-110) | Record a rejection; read rejections (CALC-42, CALC-43) | Rare, except when migrating dirty data |
| 9 | **Managing kernels** | C10, C7, operator procedures | Give birth to a kernel of a kind; discard a test or scenario kernel; export; relocate; destroy (D-40, D-41); write the register of the number of values (D-46) | Very rare |
| 10 | **Who refers to this entity** | C4, C3, C12, redaction, migration | Entity *E*, *T*, *R*, optionally properties → every fact in force that refers to *E*, with its provenance; also in batches (D-56) | Medium; an index on reference values, updated with every reference fact; read often by agents |

- **A scenario kernel answers through the same doors.** The asker does not need to know that a scenario is a layer over the main kernel; the kernel joins them (D-40).
- **Door 3 is the largest risk.** "Every receipt of liquid soap in Surabaya" needs two properties at once (item and warehouse). Joining them is the most expensive work in storage by fact, as the evaluation of the PoC showed. **The kernel filters and hands the properties sorted per entity; the evaluator joins and computes** (D-155, D-148).
- **The order guard.** C4 checks an action against the state up to the action before it; if another action slipped in between, its check would be stale. So C4 adds an action saying **"this follows order number *N*"**, and the kernel accepts it only if its last action is *N*; otherwise it returns an error and C4 checks again. The order is then **guaranteed by the kernel**, not only hoped for, and C4 may check several actions in parallel for speed, since the standard allows any method that gives the same result as checking one at a time (`form/06` §2.12; CALC-19).
- **Finding an action by its request key**, so that C4 can return the first result to a request sent again (D-28) — also among the rejection records (D-97).
- **Door 10 makes references readable both ways.** Reading forward (from an order to its customer) is reading the value; door 10 reads backward, at any two times, by the same reading steps, and stays free of meaning. Chaining steps (customer → orders → items) is C3's work. Its results, **their existence included**, always pass the read gate. The standard relies on this: it leaves out the relation "inverse of" because the question from the opposite direction can be answered by reading references (`form/05` §2.6).
- **The doors are logical**: "which facts hold", not "run this SQL". A new need **adds one door** without changing the others, so a large decision about the evaluator does not force the kernel to be rebuilt. Rules are never computed inside the database, so there is no door for it (D-148).
