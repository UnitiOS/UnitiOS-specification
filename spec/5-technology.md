# §5 — Technology

**Status: Not started.** Filled after §1, §2, and the components, because technology is chosen from what the components need.

## Specification

Nothing decided yet.

## Open

For each decision: what was chosen, why, what was rejected, and the known risk.

1. Programming language(s).
2. Storage for the kernel (C1) and the model store (C2).
3. How the API and MCP are produced (C6).
4. Language-model access for agents (provider-neutral or not).
5. Tooling: build, lockfiles, formatting, type checking, CI.

| ID | Question |
|---|---|
| Q-15 | Language and stack |
| Q-16 | Which PoC components are reused, reworked, or rebuilt? *Community OS MVP: Direction and Plan* speaks of migrating the prototype's components; decision 0052 says the first system is built new, and components may be reused if they follow the standard |

## Notes

- **How decisions are made here:** by analysis, from the component specifications. A short, time-boxed check in [`test/`](../test/README.md) only when a decision cannot be made otherwise (D-03).
- **Limits from the standard:** it names no software, database, programming language, or storage format (`00-principles.md` §2). Its reference calculator is written in Python, but it is not normative and is deliberately simple; it is no basis for choosing a production language.
- **Starting point from the PoC,** measured in *Community OS MVP: Direction and Plan* (pp. 18–19, at commit `369c32b`): strengths — small functions, strong documentation, many tests; gaps — no lockfile and no CI, Windows-only paths in the build file, 29 files using a `sys.path` trick, few types.
