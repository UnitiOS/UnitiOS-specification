# C2 — Model store (the graph): Mappings

*Part of [C2 — Model store](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Mappings

*(D-81)* Root question: **how is meaning inside the system matched with the shape of messages outside it, both ways, with no code?** Outgoing: which values go into which fields, to whom, and which facts the answer becomes (an invoice in Stripe, a reminder e-mail, waking an agent). Incoming: which action a message from outside becomes, and which field fills which part (a Stripe payment, a web shop's order, importing old data). **Not mappings:** how to send — HTTP, e-mail, retries — is mechanism (C11); secrets are in the vault (C7); when to send is a reaction (D-80); the content of a message is an ordinary calculation rule (D-27).

A mapping travels through many components, none designed yet: C11 fills the fields of outgoing mappings, sends, never sends twice (*made precise by D-208:* never twice where the recipient cannot tell), and refuses effects from scenarios; C6 receives incoming messages, imports and answers to our own calls included; C7 recognises the sender and holds the secrets; C4 records the action and the answers; C3 computes a message's content; C5 triggers sending; C12 limits content to what the recipient may read. *Sharpened by D-110* ([§2, main path 6](../../2-architecture.md#main-paths)): C12 asks C3 for the content and releases it, with the recipient as reader; C11 only delivers, and never calls C3. So this decides **the form, and what those components need from the graph** (CLAUDE.md §8.12).

**Kept:** channels are mechanism, mappings content, and the mapping the only new form (D-27); outgoing messages are calculation rules, with no transformation language; incoming messages become actions through the gate, rejected with a reason sent back, the source naming the outside system and its message number; outgoing effects as two facts, the body not stored (D-22); request keys against recording twice (D-28); content names a secret, never holds it; agents act through kinds of action (D-71).

**Holes:** the standard knows no outside systems (outside its scope, `00-principles.md` §2); incoming values need small changes before any fact exists (cents, "PAID"); messages hold lists (an order with twelve lines), which kinds of action could not state; outside codes differ from our choices; Uniti talking to Uniti should need almost no work.

**The outgoing mapping**

| Part | Content | Stripe | E-mail |
|---|---|---|---|
| **Card** | Address, label, definition | "Create a Stripe invoice" | "Invoice reminder e-mail" |
| **Channel** | One of a fixed list (HTTP, e-mail) | HTTP | E-mail |
| **Destination** | Where and to whom; accounts and base addresses are **settings** (D-79); a secret only by name | The organisation's Stripe account (a setting); secret "stripe-key" | The customer's billing contact (computed) |
| **Content** | Names a **calculation rule** that gives the message's content, and pairs its parts with the outside field names | amount → `amount`, currency → `currency` | subject, body |
| **Answer** | How the answer becomes facts: names an **incoming mapping** | Stripe's invoice number → recorded on the invoice | — |

**The incoming mapping**

| Part | Content | Example: a Stripe payment |
|---|---|---|
| **Card** | Address, label, definition | "Stripe payment received" |
| **Sender** | The outside system that sends — the **actor** of the action | Stripe |
| **Match** | A simple condition on the message, choosing which mapping applies | type = "payment succeeded" |
| **Kind of action** | **One** kind of action | "Record a payment" |
| **Field → part** | Each field paired with one part of the kind of action, through **one change from a fixed list** | below |

| Change | Use | Example |
|---|---|---|
| Direct | The value as it is | a note |
| Code table | An outside code → one of our choices; may hold a row **"otherwise"** mapped to one choice ("to be checked"), so a new outside code is still recorded | "PAID" → *paid* |
| Scale and unit | Changes a number and gives it its unit | 1500000 cents → 15,000 IDR |
| Time format | Text → a date or an instant | "1730419200" → 1 Nov 2026 |
| **Find the entity** | An outside identifier → our entity that holds it | `cus_123` → the customer whose "Stripe ID" is `cus_123` |
| **Find or create** (D-89) | As above, or a new entity with that identifier, created in the same action, when none holds it. **Resolved inside the write gate**, at the action's place in the order (D-96) | a web shop's new customer |

- **Not chosen:** recording the raw message as facts first and deriving its meaning by rules — two steps, raw outside data (personal data included) piling up in the kernel, and facts born from facts. Instead **the raw message may be attached to the action** as evidence (attachments, D-34).
- **Repeating parts in kinds of action** (changes D-71): a part may be a repeating group with parts of its own (the lines of an order); an incoming mapping pairs a list in the message with it, and MCP tools for agents gain the same ability. See [kinds of action](04-vocabulary.md#kinds-of-action).
- **The outside system is an entity of its own**, like an agent (D-26), and the actor of actions from its messages. When it acts for someone else (a web shop recording a customer's order), an approver is required (FACT-20): as for reactions, **the person who installs the module gives the advance approval**, limited to the mapping's kind of action, and incoming mappings appear in the list of effects before installing (D-23, D-80). Constraints judge every action.
- **Uniti to Uniti:** when both sides use the same community module, the mapping is generated (*changed by D-210:* **written once by the module's author and proved by a pair example**, with no generator — [C11](../c11-doors-out.md#the-outgoing-mapping-and-its-content)); a purchase order on one side is a sales order on the other, so **a community module may carry its pair of mappings** (outgoing for the buyer, incoming for the seller), installed by both. With different modules, bridges let an agent propose pairs of fields for a person to approve (D-72). The key between organisations stays the identity of the decision fact (D-22, D-28): *made precise by D-207,* the sending side derives the message number from its decision fact, and the receiving side keys it as the sender with that number (D-197).
- **Six changes, not five**, since D-89 added "find or create" ([paper test B](../../../appendix/graph-paper-test-b.md), F8); the kind of action must allow the entity to be created.
- **Five fences:** (1) **no code** — changes only from the fixed list; a mapping computes nothing and calls nothing itself; (2) **judges nothing** — an incoming message is checked by the gate like a person's action; (3) **one direction per mapping**, an incoming mapping to one kind of action; (4) **never holds a secret** — accounts and addresses are settings, keys in the vault — *made precise by D-215:* the address of a recipient is a property of its entity, an outside system's a setting ([C11, the outgoing mapping](../c11-doors-out.md#the-outgoing-mapping-and-its-content)); (5) **the content of an outgoing message is always computed, never stored**.

**Four boxes.** (a) **Text:** the two forms above; the code tables live inside the mapping. (b) **Check:** by the compiler — the calculation rule for the content exists and gives every field paired; the kind of action exists and **every required part is filled**, by the mapping or by the kind's fixed facts; every change fits (the choices of a code table are in the effective list; a scale gives a fitting unit; the property for "find the entity" exists); settings referred to carry the marker; the channel is from the fixed list. Studio warning: an outgoing message reads personal data (detail with read rules). Against the previous version: a changed mapping is reported as a behaviour change — **an agreement with an outside party changes too**. (c) **Structure:** outgoing — the plan for computing the content and its fields; incoming — per point of entry, the match conditions choosing the mapping, then each field with its part and change; per set — the outside systems, points of entry, and names of secrets needed, and the properties used by "find the entity", so that they can be indexed. (d) **Doors:** C11 — outgoing mappings and their content plans (*changed by D-110:* C11 the channel, destination, and fields; C12 the rules of the content and the recipient); C6 — the points of entry and their mappings, and **documentation for outside developers** generated from them; C4 — the kind of action and the properties for "find the entity"; C7 — the outside systems and secrets needed; C10 — the list of effects, incoming mappings included, for the advance approval; C5 — the mapping a reaction names; agents and people — "which outside systems does my organisation talk to".

**Kinds of example** (D-77, gap 1), run without sending anything: **message in → action** (a sample message → the expected action, or a rejection with its reason); **facts → message out** (starting facts and a decision to send → the expected content); **answer → facts** (a sample answer → the facts recorded).

Tested on five cases (1 Nov 2026), chosen before the test:

| # | Domain | Case | Result |
|---|---|---|---|
| 1 | Finance | Stripe reports a payment | ✓ Cents to IDR; customer and invoice found by Stripe's numbers; Stripe sends the same event again, and its event number as request key prevents recording twice |
| 2 | Sales | A web shop's order with twelve lines | ✓ Repeating parts; items found by SKU; the shop acts for the customer, with the installer's advance approval; the shop's price stated in the transaction (a guideline in [the boundary with the kernel](01-concept.md#the-boundary-with-the-kernel)) |
| 3 | Finance | An invoice reminder e-mail | ✓ Content computed with text operations (D-73); recipient computed; the language chosen per customer by a rule |
| 4 | Logistics | A courier's codes ("DLV", "RTS") → our statuses | ✓ *Found:* a new code would be rejected until the table is updated → the row "otherwise" |
| 5 | Between organisations | Nusantara sends a purchase order to a supplier also on Uniti | ✓ *Found:* a purchase on one side is a sale on the other → a community module may carry both mappings |

Three goal questions: **held?** payments, web shops, e-mail, couriers, Uniti to Uniti, and **importing old data** (a file → an incoming mapping → actions with their original valid times, D-29); complex changes on the way in are deliberately not held — the value is recorded as it is and its meaning computed by an ordinary rule; **easy?** a mapping is a table of field ↔ part pairs; an agent can build one from an outside API's documentation and sample messages, and examples prove it; Uniti to Uniti needs almost no work; **impact?** integration with no code and no middleman, readable, proved by examples, its changes seen before installing, and documentation for outside developers generated from the graph.

**Deferred:** finding an entity by an outside identifier needs an index or kernel door 3 with a filter → C4 and the joint session on storage and speed (*answered by D-153:* an index by outside identifier, as derived storage); rejection answers and retries of outside senders → C6, C11; the list of channels → C11; making sure a message really comes from its sender → C7 and §4 (security); outgoing content and read rules → read rules (C7 of part C); decided by D-110: released by C12.
