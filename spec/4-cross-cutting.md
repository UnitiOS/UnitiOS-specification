# §4 — Cross-cutting

**Status: In discussion.** Started 5 Dec 2026, after all ten components closed (D-215). Topics that no one component owns and every component touches: security, refusals and errors, personal data, versions, observability, and performance targets. Its place in the order of work: D-91, after the components, before §5 and §6.

## Specification

Nothing decided here yet. What is already decided of these topics stays where it was decided — gathered under [Duties already decided elsewhere](#duties-already-decided-elsewhere) — until the parts of the [discussion plan](#discussion-plan) take it up.

## Open

| ID | Question | Part |
|---|---|---|
| Q-27 | **Authenticity of module packages:** a fingerprint proves a package is whole, not that its owner froze it. Are versions signed by their home store, and how is a signature checked when a package comes from any source (D-24, D-62)? | A |

*Moved here* from [§2](2-architecture.md#open) when this file was created (5 Dec 2026).

### Discussion plan

Agreed by Fareza on 5 Dec 2026. One part at a time, closed with clear decisions; from first principles, tested on cases from several domains, the standard's conformance cases first ([CLAUDE.md](../CLAUDE.md) §8). The standard leaves software, storage, security, and access rights out of its scope (`00-principles.md` §2), so most choices here are the system's. **Security is added** to the topics first planned for this section, since five components handed their security questions here. Security and refusals first, since every other part touches them; performance targets last, since they are mostly decided already.

| Part | Main question | Taken from |
|---|---|---|
| **A. Security** | Who may attack what, and what does the system promise against each? The authenticity of module packages; encryption at rest and of backups; raw access to disks and backups by those who run the servers; watching attacks — failed passkeys and signatures, the technical log; telling "not there" from "closed" | Q-27; the notes from [identity](3-components/c7-identity.md#closing), [the read gate](3-components/c12-read-gate.md#from-the-architecture-discussion), and [the doors in](3-components/c6-doors-in.md#closing) |
| **B. Refusals and errors** | One shape for every refusal and error, across components — what the caller is told, what is recorded, who is told | — |
| **C. Personal data** | Erasure, the rights of the person the data is about, how long things are kept — beyond the seams of the kernel (D-42, D-55) | CONCEPT-20 |
| **D. Versions** | The versions of the system, of the module text format, and of the protocol between Unitis | — |
| **E. Observability** | The technical log, health measures, and who sees what | — |
| **F. Performance targets** | Mostly decided in the joint session on storage and speed ([§6](6-implementation.md#reference-loads)); gathered here and checked for gaps | — |
| **Closing** | A blind paper test and a consistency check | — |

**Boundary:** this section decides what crosses components; it does not reopen a component's decision unless a part names it openly as a change.

## Notes

### Duties already decided elsewhere

Gathered for part A when this file was created, so that its discussion starts from them. Not new decisions. The duties for parts B – F are gathered when each part starts.

| Duty | Decided | Where |
|---|---|---|
| Encryption at rest: the disk encrypted by the operating system, no product added; in transit: encrypted connections between machines and to backups; no encryption per person in v1 | D-42, D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 8 |
| Backups copied continuously to a second place, kept at most 30 days | D-153, D-55 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), rows 4 – 5 |
| Every action carries the fingerprint of the one before — a chain, checked on start and on export | D-153 | [C1 physical form](3-components/c1-kernel/05-physical-form.md#physical-form), row 2 |
| No personal value in technical logs; no fingerprint over a plain personal value | D-42 | [C1 personal data](3-components/c1-kernel/02-boundaries-and-life-cycle.md#personal-data-and-redaction), seam 2 |
| Operators have no login in any organisation; to read meaning, a login the organisation grants, short-lived, recorded as facts | D-176, D-178 | [C7](3-components/c7-identity.md#the-life-of-an-identity), point 7 |
| The vault backed up with the organisation's folder, encrypted by a key of the installation kept apart; tokens kept only as fingerprints; the signing keys of the authorisation server in the vault | D-178 | [C7 closing](3-components/c7-identity.md#closing) |
| A package from any source enters a local store after three checks; its fingerprint proves it whole | D-24, D-62, D-163 | [C10](3-components/c10-module-lifecycle.md), [the graph's shape](3-components/c2-model-store/02-shape.md) |
| A failed passkey slowed, never locked; a false signature counted per address of origin; a sender never switched off automatically; every failure in the technical log | D-199 | [C6 limits](3-components/c6-doors-in.md#limits-of-mechanism) |
| Only encrypted connections out, with a valid certificate; addresses inside the server's own network refused, opened only by the operator | D-209 | [C11 channels](3-components/c11-doors-out.md#channels-and-the-shape-of-a-call) |

### Handed over by the components

- **From identity** ([C7 closing](3-components/c7-identity.md#closing)): raw access to disks and backups; the encryption of backups at rest (D-153, row 8 names only connections); watching failed attempts of passkeys and signatures — *D-199:* a failed passkey slowed, never locked; a false signature counted per address of origin; a sender never switched off automatically; every failure in the technical log ([C6](3-components/c6-doors-in.md#limits-of-mechanism)).
- **From the read gate** ([C12 notes](3-components/c12-read-gate.md#from-the-architecture-discussion)): protecting the record of releases in the organisation's folder falls under the encryption handed over by identity.
- **From the doors in** (D-207, [C6 closing](3-components/c6-doors-in.md#closing)): **a person writing directly can tell "not there" from "closed"** by a rejection, since "only what it may see" binds agents only; held back by the limit on attempts rejected again and again (D-199).
