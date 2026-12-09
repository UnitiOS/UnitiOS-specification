# Blind paper test of the technology section

*Run 9 Dec 2026, at the closing of §5. Cited by [§5, closing](../spec/5-technology.md#closing-of-the-technology-section) (D-307 – D-309).*

## Method

- **Nine cases**, one or two per part A – D of §5, their expected results written before the run and approved by Fareza. Two cases (2 and 6) chosen where Claude expected a hole.
- **A fresh session**: `claude -p --restricted --strict-mcp-config --tools "Read,Glob,Grep" --model opus`, started in a folder outside this repository holding only a copy of `spec/` and the standard's normative text (`00-principles.md`, `01-glossary.md`, `rules.md`, `form/`, `content/`, `appendix/`). No log, no tests, no conversation. The expected results were kept outside that folder.

## The expected results

| # | Part | Case | Expected | Traced |
|---|---|---|---|---|
| 1 | Licences | A cloud company sells a changed v1 as a closed service, "Uniti Cloud" | Allowed by Apache-2.0; the name not granted; nothing triggered; the review at its time | ✓ *Found:* "not sold as Uniti" says more than the licence — note 1 |
| 2 | Licences | The passkey library must be patched before its maintainers fix it | A hole: the exception covers only a library used unmodified | ✓ The hole, and the patch public at once — notes 4 – 8 |
| 3 | Shell | A blind claims handler approves on a phone, then opens the list through Claude | The keyboard and a screen reader; the same renderer in MCP Apps, read as the agent's session; approval only through identity's page | ✓ *Found:* identity's pages with no promise of accessibility — note 9 |
| 4 | Documents | A tax invoice of 2027 asked for in 2037 | The stored PDF/A file and its fingerprint; produced again, the same content | ✓ *Found:* a fault fixed may change a value; the renderer's version not recorded — notes 14, 15 |
| 5 | Keys | Community OS's working key stolen; a forged version reaches an organisation with no connection by hand | Revoked by the root; in only by a recorded decision, checked again when connected; the administrators told | ✓ *Found:* the purpose of a key, its certificate, telling forged from genuine — notes 19 – 23 |
| 6 | Keys | One root copy lost; a year later the other fails | A hole: no rule for a lost copy or for replacing the root | ✓ The hole — notes 25 – 27 |
| 7 | Libraries | A tampered npm package; a coding agent updates | Locked, copied, scripts off; an update on purpose; at most the preview | Partly — *found:* who reviews an update; Fareza signs what CI built — notes 28, 32 |
| 8 | Running | CI broken into, a malicious build | The preview installs it; production and organisations refuse it | ✓ *Found:* a key's purpose not checked; a release built by CI — notes 32, 33 |
| 9 | Files | After v1, a chat file attached to an action, then the chat deleted | One file, two holders; kept by the action | ✓ *Found:* reading and redaction with two holders — notes 36 – 39 |

**Every case ended as expected**, the two holes expected among the findings. The serious ones: **a key used outside its purpose**, and **a release signed by Fareza but built by a CI that may be broken into**.

## The sorting of the notes

The trace's list of 39 notes at its end, by number.

| Notes | Sort | Where |
|---|---|---|
| 1 — the name beyond the licence | Text made precise | D-309, 7 |
| 2 — what a changed copy writes | Stated openly | D-309, 7 |
| 3 — the licence of community content | Elsewhere: the standard's open question | D-309, 8 |
| 4 – 7 — a patched library | **Hole** | D-309, 3 |
| 8 — how operators learn of a security release | To the stages | D-309, 3; §6 notes |
| 9, 10 — identity's pages and accessibility | **Hole** | D-309, 1 |
| 11, 12 — preferences and MCP Apps | Text made precise; stated openly | D-309, 2 |
| 13 — the end of a hold | As designed: the module's author | D-309, 8 |
| 14 – 16 — produced again; the renderer's version; the part of PDF/A | Contradiction; gaps | D-309, 4 |
| 17 — an outside auditor | Stated openly: the fingerprint; no signature of documents in v1 | D-309, 8 |
| 18 — Typst a second exception | Text made precise | D-309 (D-302) |
| 19 – 22, 24 — certificates, revocation, forged and genuine, the revoker, detection | **Hole** | **D-307** |
| 23 — "no longer online" | Text made precise | D-309, 7 |
| 25 – 27 — a lost root | **Hole** | **D-307**, 5 |
| 28 — who reviews an update | To the stages | D-309, 5; §6 notes |
| 29, 30 — the browser's code; new versions | Gap | D-309, 5 |
| 31 — tools still to choose | As designed: at implementation | §6 notes |
| 32 — where a release is built | **Hole** | **D-308** |
| 33 — a key's purpose | **Hole** | **D-307**, 1 |
| 34 — CI's power over the repository | Gap | D-309, 5 |
| 35 — what the preview holds | Elsewhere: §6 | D-309, 8 |
| 36 – 39 — files with several holders | Gap; after v1 | D-309, 6 |
