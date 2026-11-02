# Ecosystem — Ownership and Value

Notes on how the ecosystem around Uniti could distribute **ownership and value** fairly without holding back what the system can do. **Not decisions and not part of the specification.** The governance of the community is postponed on purpose: mechanisms now, governance later ([§2, module lifecycle](spec/2-architecture.md#module-lifecycle), D-24). This file keeps the discussion until that work starts, and names the seams the system already has.

## 1. The concern (Fareza, 1 Nov 2026)

- In an ordinary ERP the vendor holds the logic; users can hardly customise it, and the system does not adapt.
- Uniti wants the logic of organisations to be held by the community, as modules, with value flowing back from the enterprises that use community modules, so that contributors are rewarded.
- With the current design, a contributor may turn into a **"vendor"** for enterprises: the logic is held by the module's owner, and an enterprise's ability to adapt is limited by **the ownership of modules**.
- If ownership is fully released, there is no clear reason for an enterprise to contribute back, since it could use the system for free.
- If the "vendor" pattern stays, the system's abilities will be held back by bureaucracy and business.
- The question: how can the system distribute value and ownership fairly without holding back its abilities?

## 2. Analysis (Claude, 1 Nov 2026)

**"Ownership" bundles three rights:**

| # | Right | Ordinary ERP | Uniti as designed |
|---|---|---|---|
| 1 | **The name** — who may publish new versions under an address | The vendor | The module's owner (ADDRESS-6; one home gives the numbers, D-62) |
| 2 | **Using and changing** | The vendor (closed code) | **Open:** settings, extending in one's own module, copying under one's own name; never forced to move to a new version (D-39, CHANGE-15) |
| 3 | **Economic return** | The vendor (licences) | Not decided |

- Lock-in in ordinary ERPs comes from **one party holding all three**, with closed code. Right 1 must stay with an owner, or two parties could publish "version 4" with different meanings and old facts could no longer be read. Right 2 is already open, so an owner is closer to **an open-source maintainer** than to an ERP vendor: influence, not a gate.

**Where the concern holds:**

1. **Copying is costly** — a copy no longer receives its source's updates, so in practice organisations still depend on the maintainer.
2. **Bureaucracy** — proposing a change to a maintainer can be slow.
3. **Concepts owned by others** — an organisation cannot align two vendors' concepts (D-87, CF-27).
4. **Economics can spoil it** — contributors paid per use of their module behave like vendors: setting prices, guarding the gate, refusing changes that lower their income.

The risk lies less in the technical design than in the **economic model**.

## 3. Directions proposed for discussion (Claude, not decided)

1. **Separate maintaining from payment.** Contributors do not sell modules; enterprises pay into **one shared pool** (through Community OS), divided by recorded contribution. No price per module, so no reason to guard the gate. Similar patterns: Open Collective; how music services divide revenue.
2. **Attribution from day one.** A complete record of who drafted, froze, and installed what is already decided (D-24); it is the basis of a fair division later. **Missing: a measure of use** — Community OS deliberately does not learn which modules are installed (D-39), so a pool would need voluntary reports of use.
3. **Addresses held in common.** Important modules (tax, for example) owned by a collective or foundation account rather than a person, so maintainers can change without the address changing.
4. **Why enterprises would contribute even when the system is free:**

| Reason | Why it is strong in Uniti |
|---|---|
| **The cost of maintaining alone** | A private module must be frozen again whenever the community modules it uses move on (D-39); giving a change back is cheaper than keeping it — the reason large companies contribute to Linux |
| **Examples as a guarantee** | An enterprise that contributes **its examples** to a community module binds every later version to pass them or report a behaviour change (`form/08` §2.7, D-77) — the behaviour it relies on is guarded by the community. Possible only because logic in Uniti is proved by examples |
| **Influence** | Those who build help decide the direction |
| **Shared cost of compliance** | Tax and regulation change for everyone; cheaper to carry together |

5. **What can still be sold: services, not licences** — implementation, support, guarantees of maintenance.

## 4. Seams in the system

| Seam | State |
|---|---|
| Attribution of drafting, freezing, installing | **Exists** (D-24, D-62) |
| Collective owner accounts | **Possible:** owners are Community OS accounts (D-39) |
| Voluntary reports of use | **Not yet**; can be added without changing the kernel |
| Copying a module without losing its source's updates | **Not yet**; a possible tool later |

## 5. Open

- **Which matters more to avoid: contributors becoming vendors, or enterprises using it for free?** The answer decides whether a shared pool is enough or something more binding is needed. *(Asked by Claude, 1 Nov 2026; not yet answered.)*
