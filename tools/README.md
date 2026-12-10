# Tools

Scripts that check **the directory itself**, not the system. Not part of the specification, and not checks under D-03 (those are in [`test/`](../test/README.md)). Added on 3 Nov 2026, when the discussion moved to Claude Code ([`CLAUDE.md`](../CLAUDE.md) §5).

## `check.py`

```
python tools/check.py
```

Standard library only. Exit code 0 when nothing is found. Run it at the end of every part of a component and before every commit ([`CLAUDE.md`](../CLAUDE.md) §6).

| # | Check |
|---|---|
| 1 | Every relative link points to a file that exists, and every anchor to a heading; relative paths written as code, starting with `../`, point to a file that exists |
| 2 | Decisions: one line each in [`log.md`](../log.md), in order, no gaps; every decision mentioned anywhere is logged |
| 3 | Open questions: no gaps; each is either closed in the log or listed under an **Open** section — never both, never neither |
| 4 | Candidate findings: no gaps; every one mentioned exists in [`standard-findings.md`](../standard-findings.md) |
| 5 | Every rule ID of the standard (for example FACT-3, CALC-45..47) exists in [`rules.md`](../../uniti-standard/rules.md) ([`CLAUDE.md`](../CLAUDE.md) §3) |
| 6 | The status in the header of a specification file matches its row in [`README.md`](../README.md) |

**What it cannot find:** text that contradicts a later decision. That needs reading, as rule 11 of [`CLAUDE.md`](../CLAUDE.md) §8 asks.

## `clean_check.py`

```
python tools/clean_check.py <file or component folder> [...]
```

For the build-ready edition (D-333, D-336, D-339): compares the IDs a unit holds with the last commit, and reports the IDs and decision markers dropped, whether "In short" and a build sheet exist, and the marks of history left. A dropped ID is not an error; each must be checked to have been history only.

### The rules of the build-ready edition

Fixed by the pilot on [C7](../spec/3-components/c7-identity.md), which is the model.

1. **Only the files of the unit** are edited — never `log.md`, `README.md`, another unit, or the standard.
2. **The meaning does not change.** No new decision, requirement, or fix of content. A contradiction, a gap, or an unclear text is **reported, not fixed**.
3. **"*In short:*"** after the title: three to five sentences — what the unit does and holds, its main decisions, its place. In a component folder, the README carries it, and each part file one sentence.
4. **History out:** "changed by …, before …", "*since D-xx*", "made precise by", "widened by", "sharpens"; struck texts; dates of discussing, testing, or starting (dates of checking an outside source stay); "answers Q-xx"; lists of questions answered or moved; discussion plans; "compared with the plan"; narratives of how something was found. **The sentence is rewritten to state what holds now, its decision IDs kept in parentheses.**
5. **Kept:** every marker "*(D-xx)*" that opens a decision, and the IDs; root questions; tables of what a component does and does not; short *Why*, *Not chosen*, *Accepted*, *Stated openly*; the tables of tested cases, without dates; examples; links.
6. **One topic, one place:** what a closing or a later part decided about an earlier section is folded into that section, with its ID. The closing keeps its marker and shrinks to a short paragraph — how it was closed, its cases if listed, and that its gaps are decided in the sections above.
7. **A build sheet**, "### Build sheet", at the end of a component's Specification — in a folder, at the end of its closing part file, else of its last part file: *derived from the sections above and the files they link; no new decision.* Rows: the doors it offers, and to whom; the doors it uses; what it keeps; the kinds of action or forms it owns; its codes of refusal, from [§4](../spec/4-cross-cutting.md#the-catalogue-of-codes); its stages, from [§6](../implementation/2-stages.md#stages); its tests. **Where the text is silent: "not stated" — never a guess.**
8. **Headings:** none renamed; only discussion plans and comparisons with the plan removed; the one new heading is "Build sheet".
9. **Open:** the questions still open, else "No open question."
10. **Notes:** what is undecided stays, labelled; what is decided or only history goes.
11. **Checked:** `clean_check.py` and `check.py` run; broken links inside the unit fixed; links from other files into removed headings reported.
12. **The report:** the words before and after; every ID dropped, with why it was history; every contradiction, gap, or unclear text found; the links to report.
