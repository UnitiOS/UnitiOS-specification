# C13 — Presentation: composition and life cycle

*In short:* a view module records the versions it was written against and is checked at installation, a break refused with three ways out; the navigation per role is content of the application, a preference that points to nothing is never lost in silence, a view module can always be removed, and a package is fetched from its home by the read rules of the model.

## Specification

### Composition and life cycle

*(D-268, D-269)* Root question: **how is a view module installed, updated, and removed beside the logic modules it shows — with nothing breaking in silence?**

**How a view is bound to the versions of what it uses** — *D-268:* **a view module records the version of every module it was written against, and is checked at installation.** It may be installed with **any version of a module it uses that passes the view's checks of installation and its examples `shows`** ([B5](02-form-of-a-view.md#the-written-form-and-its-proof)); one that does not is refused, naming the part. **The same for a view module extending another view.**

- **The page stays determined:** the module set fixes every version ([determinism](01-concept.md#concept-and-boundaries), point 4).
- **A meaning never changes in silence under a view:** a meaning changed at its root takes a new address (ADDRESS-9); a label changed shows as changed.
- **A difference from the standard, named openly:** a version referred to must be exact, never a range (ADDRESS-11). In effect this is a range for view modules only. **Display is outside the standard's scope** (`00-principles.md` §2), so the choice is the system's; logic modules keep exact versions (CHANGE-14, CHANGE-16). Noted for a display profile in [`standard-findings.md`](../../../standard-findings.md) (CF-55).
- *Why:* D-255 and D-256 already show a break **at installation**, which only checking against the version installed allows; the examples `shows` were made to state structure only, so that a view's proof does not break when values change. Views change far more often than logic, so exact versions would make every release of a logic module a chain of new versions through every view and extension, and could hold an organisation back for a view's slow owner.
- *Not chosen:* exact versions, as for logic modules — one rule with the standard, at that cost.
- **What can really break a view** — *D-291* ([the blind paper test](../../../appendix/presentation-blind-test.md)): **not a new version of the same module** — an address never disappears and never changes its meaning (CHANGE-6, CHANGE-7, ADDRESS-8), so a property removed is refused already at the freeze gate of its home. A view breaks when **a module it uses leaves the set**; when **it is installed with a version older than the one it was written against**; when **a statement "applies to" it relies on is no longer in the set** — whether a later version may drop one, the standard does not say (`form/04` §2.9 names it in neither list: a hole of the standard); or when **a part not published of another view** it extends moves ([B4](02-form-of-a-view.md#addresses-of-parts-and-extending)). **A property deprecated** (CHANGE-8 – CHANGE-10) still shows; the report of installation and the Studio name it with its replacement — advice, never a refusal.

**What follows** — *D-269:*

| # | Decision | From |
|---|---|---|
| 1 | **The navigation per role is content of the application**: a list of view addresses per role. What it does not choose follows the navigation by default: the [generated base](04-generated-base.md#the-generated-base) (D-266), *D-378:* then the views of the view modules installed. *D-298:* a role there is a condition over the reader, as in a read rule — roles read from ordinary facts ([C2 read rules](../c2-model-store/09-read-rules.md#read-rules), point 1). *D-372:* **written as the form `navigation`, version 1, a card of the application** — each role an ordered list of view addresses or of the generated base's model addresses; each address checked against the set at installing, a view not installed refused; proved by its examples `navigates`, "reader *X* sees these entries" ([the format](../c2-model-store/12-module-text-format.md#the-navigation)) | D-87: the application holds what changes no computed result; [§2](../../2-architecture.md#presentation) |
| 2 | **At installation, in the stage per module set** ([C10](../c10-module-lifecycle.md#freezing)): the checks of a view marked "install", and its examples `shows`, run against the new set — through door 5 of [its doors](01-concept.md#its-doors), called by the module lifecycle's runner of examples (D-354). **A break is refused, naming the view and the part** — *D-368:* the code `view_breaks` ([§4](../../4-cross-cutting.md#the-catalogue-of-codes)) —, with three ways out: **bring the view up to date in the same change, remove it, or copy it** — *D-291:* bringing it up to date only by the view's owner; an organisation using another owner's view keeps out of the change what breaks it, removes the view, or copies it and fixes its copy | §2: "refused unless the view is removed or updated in the same change"; D-268 |
| 3 | **The behaviour-change report names the views:** the parts changed or broken, the preferences that would point to nothing, the clauses changed (D-262) | The behaviour-change report (D-23) |
| 4 | **A preference that points to nothing is never lost in silence.** The fact stays — the kernel only adds — and applies to nothing. Its person sees "3 of your preferences no longer apply" and may clear them. **A part back under the same name** — a name never used for another meaning (D-256) — **makes it apply again.** An organisation's preference is shown to the holder of its right | §2; the kernel only adds |
| 5 | **A view module can always be removed** ([§2](../../2-architecture.md#presentation)). A preference and the action "issue" hold its addresses as values, not as use of its content. A document issued is still produced again exactly: the version stays in the store while it is referred to (D-62) | §2; D-62 |
| 6 | **The preview in the Studio** is the view's examples rendered through "show a page" — door 4 of [its doors](01-concept.md#its-doors); **the Studio's own views are a view module of the birth package** | B5 (D-257); D-254 |
| 7 | **The review of rules pointing to a changed clause** (D-263) **a stage of the freeze gate**, its confirmation in the freeze record; written into [C10](../c10-module-lifecycle.md#freezing) | D-263 |
| 8 | **The door to fetch a package from its home** (D-247): the home serves a package to the door "bring in a package" from an address ([C10](../c10-module-lifecycle.md)). **Who may fetch it follows the read rules of the model** — a community module open to everyone, a private one only to its organisation's members (D-82, point 7). The receiver's four checks unchanged (D-218) | D-82; D-218 |

**Checked against the cases:**

| Case | Result |
|---|---|
| A rental module v2 fixes only a formula | ✓ Its views pass the checks and install with it; nothing frozen again |
| A logic module v2 removes a property a community view points to | Refused already at the freeze gate of its home (D-291) — an address never disappears; its owner may only deprecate it, and the view still shows it |
| An organisation removes a logic module a community view uses | ✓ Refused, naming the view and the part; the organisation removes the view, copies it, or keeps the module |
| "Fax" hidden by a preference; then the view module removed | ✓ The preference applies to nothing; "1 of your preferences no longer applies" |
| Last year's letter produced again after its view was removed | ✓ The version is still in the store |
| An organisation installs a private module from its own home on a second server | ✓ Fetched by a member; the four checks pass |
