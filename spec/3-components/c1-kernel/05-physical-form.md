# C1 — Kernel: Physical form and reliability

*Part of [C1 — Kernel](README.md). Specification only: open questions and notes are in the README.*

## Specification

### Physical form

*(D-153)* Decided in part S7 of the joint session on storage and speed, 24 Nov 2026, **at the level of principles and shape**, on paper (D-125, D-149): the detail comes in implementation, where every test named here is run ([§6](../../6-implementation.md#testing), stage 3). It rests on the stack of v1 — a journal file of our own, SQLite, DuckDB, embedded ([§5](../../5-technology.md#specification), D-151) — and on the layers of the storage of truth ([result of part S2](README.md#result-of-part-s2--hypotheses-to-measure), path 8).

| # | Topic | Decided | Tested in implementation |
|---|---|---|---|
| 1 | **The layout per organisation** | **One folder per organisation** (D-121). In it, the truth: **the journal**, **the value store**, **the rejection records** as a journal of their own, only appended, and **the attachments**; *D-171:* also **the local module store** — frozen versions, their freeze records, and the owner's statements, a freezing or a package brought in confirmed only after the standby stored it — and **the drafts**, backed up though not truth ([C2 shape](../c2-model-store/02-shape.md#module-store), point 7); *D-179:* also **the record of releases** of personal values, kept by the read gate, not facts ([C12](../c12-read-gate.md#concept-and-boundaries)); *D-174, D-177:* also **the store of identity** — the logins and the vault — backed up, the vault encrypted by a key of the installation kept apart from the folder ([C7](../c7-identity.md#the-vault)); *D-178:* tokens kept only as fingerprints, the signing keys of the authorisation server in the vault. Derived: the indexes, the two-range cards, the search index, the snapshots of kept values. **Only the truth is backed up**; derived storage is rebuilt (path 7) | Rebuilding within its targets ([§6](../../6-implementation.md#targets-and-failure-criteria), criterion 10) |
| 2 | **The journal** | Written in **segments**; a full segment is closed and never changed. **Every action carries the fingerprint of the one before** — a chain, so any change is found. The program has no operation that changes or removes a record | The chain checked on start and on export |
| 3 | **The value store** | **Every value**, not only personal data; the journal holds only references to them. Simpler, and it does not rest on the marking of personal data being right; the prototype stored every value so and met its targets (D-140, D-142) | — |
| 4 | **Redaction** (D-42, D-55) | The value is destroyed in the value store; derived storage that holds it is rewritten — the indexes, the cards, the search index, the snapshots; an attachment's content is destroyed, its fingerprint stays. The journal and its chain stay whole. **Backups keep old values for at most 30 days**, then expire — stated openly, as D-55 asks | No value left after a redaction, except in backups of at most 30 days |
| 5 | **Backup and recovery to a point in time** | The journal's segments and the changes of the value store are copied **continuously** to a second place. Recovery to any position of the last **30 days** ([§6](../../6-implementation.md#targets-and-failure-criteria), reliability): the journal replayed up to that position, derived storage rebuilt | Recovery to a point in time, with identical results |
| 6 | **Replication and the standby machine** | See [below](#replication-and-the-standby-machine) (D-154) | |
| 7 | **Upgrades without stopping** | In turn: the standby upgraded first, then switched to, then the old machine upgraded. **Every record of the journal carries the version of its format**, so old records stay readable for ever. A change of the format of derived storage: built beside the old, then swapped (path 7) | An upgrade under load |
| 8 | **Encryption** | At rest: the disk encrypted by the operating system, no product added. In transit: encrypted connections between machines and to backups. No encryption per person in v1 (D-42) | — |
| 9 | **Export and relocation that can be verified** (D-58) | An export holds the journal's segments, the values — redacted ones as redacted — the attachments, the rejection records, and the module versions used ([life cycle](02-boundaries-and-life-cycle.md#life-cycle)). **Verified** by computing the chain again, and by the fingerprint of the state at the last position being the same on both sides. Relocation is an export and a load of **the same journal, unchanged**; *D-178:* the vault moves beside it, opened with the old installation's key and closed with the new one's ([C7](../c7-identity.md#closing)) | Export, load, the same fingerprints |
| 10 | **Attachments** (D-34) | Files named by their fingerprint, in the organisation's folder, outside the databases; object storage in a cloud only as an optional addition (D-120). **An attachment is copied to the standby before the action that names it is confirmed.** The insurer's about 9 TB a year (about 25 GB a day, D-116): old files may move to cheaper disks | A machine failing right after a confirmation: the attachment is there |
| 11 | **Indexes** | Per entity, by action (D-119), by outside identifier (D-81), and for search (D-122), in SQLite, as derived storage; the two-range cards in DuckDB. All rebuilt in bulk; those holding values rewritten on a redaction (D-119) | The time of rebuilding |
| 12 | **The archive of old history** | **No separate archive in v1.** Closed segments of the journal may move to cheaper disks; their meaning does not change | — |

### Replication and the standby machine

*(D-154)* The weakest point of stack B (D-151): replication and moving to the standby are assembled by us, in the layer where losing one confirmed action cannot be traded.

| Point | Decided |
|---|---|
| **The copy is synchronous** — forced by the target, not chosen | An action is **confirmed only after the standby has stored it too**; otherwise the last actions could be lost when a machine fails ([§6](../../6-implementation.md#targets-and-failure-criteria), reliability). *Cost:* each group of writing waits once for the network |
| **Who switches to the standby: a person, with one command** | An alarm when the main machine fails; a person switches with one command. Automatic switching, with a third machine as witness, is **not in v1**: it can be added later without changing anything above it |
| **Never two writers** | A **term number** of the writer: switching raises it, and the old machine, if it comes back, is refused by its lower number |
| **The target of 15 minutes** | Rests on a person on call ([§6](../../6-implementation.md#targets-and-failure-criteria), reliability) — stated openly |

Tested in implementation: cutting the power and crashes; a machine failing during writing, with no confirmed action lost; the switch within 15 minutes; the old machine coming back and refused. If stack B fails them, stack A is tried, and only the technology of storage is reopened (D-151).
