# §5 — Technology

**Status: Not started.** Filled after §1, §2, and the components, because technology is chosen from what the components need. *Changed by D-113:* most of it is decided in the joint session on storage and speed, part S8 of its [plan](3-components/c1-kernel/README.md#plan-of-the-joint-session-on-storage-and-speed), after measuring — see the Specification below.

## Specification

*(D-113)* **Where each item of this section is decided:**

| Item | Where |
|---|---|
| 1. Programming language(s) | The joint session, part S8, after measuring: the speed of the evaluator depends on it, so numbers without it mean little |
| 2. Storage for the kernel (C1) and the model store (C2) | The joint session, per layer and need of access (parts S2, S3, S8) |
| 3. How the API and MCP are produced (C6) | Only checked for feasibility in the joint session; its detail with C6 |
| 4. Language-model access for agents | Closed briefly in the joint session: agents run outside v1 as MCP clients (D-08) |
| 5. Tooling | The joint session, following the language |

**Risk accepted openly:** six components are not designed yet (C5, C6, C7, C10, C11, C12), and one of them may ask for something the chosen stack cannot give. Judged by Claude when the change was agreed: **doors in (C6)** may press on the choice — generating the API and MCP from the graph, and a mature MCP library; the others are unlikely to (a scheduler, authentication by common practice, sending exactly once with a transactional database, filtering and module lifecycle resting on the evaluator and the compiler tested in the session).

## Open

For each decision: what was chosen, why, what was rejected, and the known risk. Where each is decided: see Specification (D-113).

1. Programming language(s).
2. Storage for the kernel (C1) and the model store (C2).
3. How the API and MCP are produced (C6).
4. Language-model access for agents (provider-neutral or not).
5. Tooling: build, lockfiles, formatting, type checking, CI.

| ID | Question |
|---|---|
| Q-15 | Language and stack |
| Q-16 | Which PoC components are reused, reworked, or rebuilt? *Community OS MVP: Direction and Plan* speaks of migrating the prototype's components; decision 0052 says the first system is built new, and components may be reused if they follow the standard |
| Q-32 | Where does v1 run: in the cloud, on an organisation's own servers, or both? Not decided by Fareza (10 Nov 2026); until then, choices must run in both |
| Q-33 | Is v1 open source? Not decided by Fareza (10 Nov 2026); Claude proposed open source as the default, following "as little reliance on outside systems as possible" — for example, XTDB depends on one small vendor |

## Notes

- **How decisions are made here:** by analysis, from the component specifications. A short, time-boxed check in [`test/`](../test/README.md) only when a decision cannot be made otherwise (D-03).
- **Growth, as Fareza stated on 10 Nov 2026 ("grow far"),** read by Claude and agreed: v1 starts on one server, and **no decision may block splitting across many machines later**; one kernel per organisation is already a natural cut for that.
- **Limits from the standard:** it names no software, database, programming language, or storage format (`00-principles.md` §2). Its reference calculator is written in Python, but it is not normative and is deliberately simple; it is no basis for choosing a production language.
- **Starting point from the PoC,** measured in *Community OS MVP: Direction and Plan* (pp. 18–19, at commit `369c32b`): strengths — small functions, strong documentation, many tests; gaps — no lockfile and no CI, Windows-only paths in the build file, 29 files using a `sys.path` trick, few types.
