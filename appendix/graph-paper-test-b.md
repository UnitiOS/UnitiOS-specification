# Paper test B — the graph end to end

*2 Nov 2026. Planned in [C2](../spec/3-components/c2-model-store/README.md#discussion-plan) (D-67). Paper test A proved that the standard's forms can be written and compiled; this test checks that the system's new forms (settings, reactions, mappings, read rules, agent workflows) and the base modules (D-79 – D-88) work together end to end. Findings decided by D-89.*

## Goals

| # | Goal | Question |
|---|---|---|
| 1 | Connected | Do the new forms and the base modules work together end to end, with no gap and no special mechanism? |
| 2 | An owner for every step | Does every step fall to one component, and is what it needs from the graph given by one of the six kinds of door (D-65)? |
| 3 | Fences hold | No text runs; agents act only through kinds of action; approvals never through an agent; no computed value recorded as a fact; the standard's results unchanged |
| 4 | Closing paper test A's weakness | Paper test A did not test organisations **adjusting** modules: the standard's cases write policies as constants inside rules |
| 5 | Material for closing part C | The doors used, as input for the list of concrete doors (D-65) |

## Cases

Chosen before the test; none added during it. Cases 1–5 from the plan (D-67); 6–8 added from the discussion before the test started.

| # | Case | Forms and modules tested |
|---|---|---|
| 1 | A reaction wakes the purchasing agent: below the reorder point → agent → proposal → manager approves → order recorded → summary to the responsible person | Reactions, workflows, kinds of action, approvals, read rules, mappings |
| 2 | An agent builds a module through the Studio with a person: draft, holes, examples, mandatory quality rules, a person freezes, installing with the behaviour-change report and acceptance tests | Studio, meta vocabulary, examples, the lifecycle |
| 3 | An agent changes a setting with no person present; then tries to raise its own limit per task | Settings, generic kinds of action, advance approvals |
| 4 | A read rule on the model: a private price formula; an outside party's agent; a trace with a closed part; a customer portal | Read rules, the meta view |
| 5 | Part of the learning loop: the agent reads rejections and corrections, drafts a fix, tests it in a scenario, compares behaviour; stops before C10's procedures | The meta view, scenarios, compiling a draft |
| 6 | Integration end to end: a web shop's order in → the stock constraint → a reaction → a Stripe invoice out → the payment reported in | Mappings both ways, repeating parts, finding entities, reactions |
| 7 | An organisation adjusts modules: defaults at installing, the approval limit changed with an earlier valid time, rate policy A or B, **packaging in levels** (pallet → carton → bottle) | Settings, packaging units, the time a setting is read |
| 8 | From birth to the first application: birth, the organisation's application replacing the package, a test kernel, example kernels running the standard's examples | The birth package, the application, kinds of kernel |

## Results

| # | Result | Findings |
|---|---|---|
| 1 | ✓ C9 names the condition through the dependency index; C5 judges it, gathered per supplier; the agent woken through C11, reads within its workflow, proposes; the manager approves and C4 records the order; the approver sees whether the condition still holds (D-85) | F1 (which kind of action records "one task"), F2 (a task gathered from twelve items), F3 (the summary reaction needs the e-mail mapping) |
| 2 | ✓ A chat session within the Studio opens a task; the agent reads the graph and the meta view; the draft compiled with its holes; mandatory quality rules refuse; agent-written expected results stay proposals; a person freezes; installing shows the report, the effects, the acceptance tests, the defaults | F4 (editing a draft is not a kernel action), F5 (every module installed means freezing a new application) |
| 3 | ✓ The generic kind "change a setting" with a reason; the agent's own limit refused (D-83, fence 3) | F6 (which settings the advance approval names), F7 (a permission for "an agent within the inventory workflow" cannot be written) |
| 4 | ✓ The formula closed in the trace; the outside agent cannot read the private model; the customer's login mapped to the customer entity; the schema filtered per reader | — |
| 5 | ✓ A pattern found in rejections (VIP orders refused by the credit rule); a draft in a private module; the rejected actions sent again in a scenario with the draft; behaviour compared | F10 (agents need rejection records through MCP) |
| 6 | ✓ Twelve lines, items found by SKU, the stock constraint, the Stripe invoice and its answer, the payment not recorded twice | F8 (a new customer arrives with the order), F1 again (the decision to send and its result) |
| 7 | ✓ Defaults recorded at installing; the backdated change accepted (D-79); the policy read at the rental's start; each packaging's content kept in base units as a fact per item, read at the event's date; compound units such as bottles per carton work | F9 (no home for the packaging conversion helper) |
| 8 | ✓ Birth; the application holds every configuration module and may leave out the Studio; chained installs handle two library versions; the test kernel mirrors the main one; example kernels run the standard's examples (D-88) | — |

## Findings

| # | Finding | Kind | Decided |
|---|---|---|---|
| F1 | Acts the mechanisms record themselves — starting a task, the decision to send, the result of sending — have no kind of action | Gap | D-89: base kinds of action in System |
| F2 | When a reaction gathers, the subject of a task is a group | Gap | D-89: one entity, or a group with its grouping key |
| F3 | A summary reaction needs the e-mail mapping, which is in the removable capability layer | Principle | D-89: a configuration module never uses a capability module; the summary reaction lives in the capability layer |
| F4 | Editing a draft is not an action in the kernel (drafts are never facts, D-60), yet D-83 called the Studio's steps kinds of action | Correction | D-89: "may do" holds kinds of action **and** draft operations from C10's closed list |
| F5 | Installing one module means freezing a new application version | Ease | Parked to C10: one step "add to the application and install" |
| F6 | A workflow allowed to change settings must say which | Gap | D-89: the workflow names them, and so does the installer's advance approval |
| F7 | Constraints cannot read an action's kind, task, or "on behalf of", so permissions for agents per workflow, status changes only through a kind, and rules per party represented cannot be written | Hole | D-89: an extension of reading the action |
| F8 | Incoming messages bring new entities | Gap | D-89: a sixth change, "find or create" |
| F9 | The helper converting packaging units has no home; the standard's library converts only currency | Gap | D-89: a units helper module of the system, in the capability layer |
| F10 | Agents need rejection records through MCP, under the read gate | Input | Parked to C6 |

## Verdict

All eight cases pass, with seven small refinements. **No foundation decision failed.** All six kinds of door were used, and **no seventh kind was needed**. The fences held. The most important findings are **F4**, which corrected a sentence of D-83, and **F7**, a real hole for agents' permissions.
