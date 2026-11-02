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
