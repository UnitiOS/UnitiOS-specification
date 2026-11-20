"""The reference's answers, for the check Q-15-core.

    python -I -X utf8 tool/answers.py

Every compute example of every case in cases/, run by the standard's
reference calculator, with the stand-in for the system's extensions of the
rule language (`../Q-15-module-format/tool/extensions.py`). Each document
reaches the reader as the notation, written by `to_notation.py`; what the
notation cannot say reaches the stand-in through its side table, as in step 2
(`rule_extensions.py`). A set is the case's documents and the content library,
as the core reads it.

Writes answers/reference.jsonl: one line per example, the same neutral form
the core writes (core/src/examples.rs), so the two are compared byte for byte.
"""

from __future__ import annotations

import datetime as dt
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
FORMAT_TOOL = ROOT.parent / "Q-15-module-format" / "tool"
sys.path.insert(0, str(FORMAT_TOOL))

import document as D            # noqa: E402
import extensions as X          # noqa: E402
import rule_extensions as RX    # noqa: E402
import system_forms as SF       # noqa: E402
import to_notation as N         # noqa: E402
import from_notation as F       # noqa: E402
from calculator import examples as E    # noqa: E402
from calculator import values as V      # noqa: E402
from calculator.compute import Evaluator, FactStore  # noqa: E402
from calculator.reader import Property, Rule  # noqa: E402
from calculator.constraints import check  # noqa: E402
from calculator.module_set import ModuleSet  # noqa: E402

# Another check may run these answers over its own cases and answers
# (Q15_ROOT, step 5); by default, this check's own.
OWN = Path(os.environ["Q15_ROOT"]).resolve() if "Q15_ROOT" in os.environ else ROOT
CASES = OWN / "cases"
EPOCH = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)


def neutral(x) -> dict:
    if x is V.EMPTY:
        return {"empty": True}
    if isinstance(x, bool):
        return {"yes_no": x}
    if isinstance(x, V.Number):
        out = {"number": f"{x.value.numerator}/{x.value.denominator}"}
        if x.unit.parts:
            out["unit"] = {c: str(p) for c, p in x.unit.parts}
        return out
    if isinstance(x, V.Text):
        out = {"text": x.content}
        if x.language is not None:
            out["lang"] = x.language
        return out
    if isinstance(x, dt.datetime):
        return {"instant": str((x - EPOCH) // dt.timedelta(microseconds=1))}
    if isinstance(x, dt.date):
        return {"date": x.isoformat()}
    if isinstance(x, V.Choice):
        return {"choice": x.address}
    if isinstance(x, V.Entity):
        return {"entity": x.identifier}
    if isinstance(x, str):
        return {"concept": x}
    if isinstance(x, V.Record):
        return {"record": {k: neutral(x.get(k)) for k in x.part_names()}}
    if isinstance(x, V.Collection):
        members = [neutral(m) for m in x.members]
        if not x.ordered:
            return {"unordered": sorted(members, key=D.canonical)}
        return {"ordered": members}
    if isinstance(x, V.Range):
        return {"range": [neutral(x.start), neutral(x.end)]}
    raise TypeError(f"no neutral form for {x!r}")


def neutral_result(x) -> dict:
    if isinstance(x, V.NotComputable):
        return {"not_computable": x.kind}
    return {"value": neutral(x)}


def run_compute(ms: ModuleSet, example) -> tuple[str, list]:
    """As the core's run_compute: the status, and each answer."""
    answers = []
    try:
        run = E._Run(ms, example)
        for keyword in ("kind", "title", "explanation"):
            if keyword not in run.parts:
                raise V.NotationError(f"example without {keyword} (PROOF-2)")
        if "status" in run.parts and run.parts["status"].text() == "replaced":
            return "replaced", answers
        store = FactStore(run.facts(), run.zone)
        if [b.keyword for b in run.following] != ["ask", "result"]:
            raise V.NotationError("a compute example holds one ask and one result")
        for k in range(0, len(run.following), 2):
            result = run._ask(run.following[k], store)
            ok = run._compare_result(run.following[k + 1], result) is None
            answers.append(neutral_result(result) | {"as_expected": ok})
        return "ran", answers
    except V.NotDefined:
        return "not defined", answers
    except V.NotationError:
        return "notation error", answers
    except NotImplementedError:
        return "calculator limit", answers


def sweep(ms: ModuleSet, example) -> list | None:
    """As the core's sweep: every recorded property and every computed
    property without parameters, of the example's module and the modules it
    uses, asked of every entity of the example at the T and R of its question."""
    try:
        run = E._Run(ms, example)
        if "status" in run.parts and run.parts["status"].text() == "replaced":
            return None
        store = FactStore(run.facts(), run.zone)
        ask = next(b for b in run.following if b.keyword == "ask")
        m = E._ASK_RE.match(ask.text())
        T = V.parse_time(E._normalize(m.group(2)), run.zone)
        R = run._to_instant(m.group(3))
    except (V.NotationError, V.NotDefined, NotImplementedError, StopIteration):
        return None
    module = example.module
    names = sorted(f"{x.address}/{c.name}" for x in [module] + ms.used_modules(module)
                   for c in x.content.values()
                   if isinstance(c, Property) or (isinstance(c, Rule) and c.kind == "computed"
                                                  and not c.parameters))
    out = []
    for e in sorted(run.entities):
        for name in names:
            evaluator = Evaluator(ms, run.installed, store, R)
            try:
                result = neutral_result(evaluator.read_property(run.entities[e], name, None, T, module, query=True))
            except V.NotComputable as x:
                result = {"not_computable": x.kind}
            except V.NotationError:
                result = {"error": "notation error"}
            except V.NotDefined:
                result = {"error": "not defined"}
            except NotImplementedError:
                result = {"error": "calculator limit"}
            out.append({"entity": e, "property": name, "result": result})
    return out


def neutral_rejections(rejections) -> list:
    return sorted(({"at": neutral(p.at), "by": p.by, "entity": p.entity.identifier, "reason": p.reason}
                   for p in rejections), key=D.canonical)


def asks(run, store, k: int) -> list:
    answers = []
    while k < len(run.following):
        result = run._ask(run.following[k], store)
        ok = run._compare_result(run.following[k + 1], result) is None
        answers.append(neutral_result(result) | {"as_expected": ok})
        k += 2
    return answers


def run_action(ms: ModuleSet, example) -> tuple[str, dict]:
    """As the core's run_action: an example of the kind accept or reject."""
    out = {"rejections": [], "action_as_expected": False, "answers": []}
    try:
        run = E._Run(ms, example)
        for keyword in ("kind", "title", "explanation"):
            if keyword not in run.parts:
                raise V.NotationError(f"example without {keyword} (PROOF-2)")
        if "status" in run.parts and run.parts["status"].text() == "replaced":
            return "replaced", out
        store = FactStore(run.facts(), run.zone)
        if run.parts["kind"].text() == "reject" and len(run.following) != 2:
            raise V.NotationError("a reject example holds one action and one result")
        action, action_facts = run._action(run.following[0])
        rejections = check(ms, run.installed, store, action_facts, action)
        out["rejections"] = neutral_rejections(rejections)
        out["action_as_expected"] = run._compare_action(run.following[1], rejections) is None
        if out["action_as_expected"]:
            out["answers"] = asks(run, store.with_facts(action_facts), 2)
        return "ran", out
    except V.NotDefined:
        return "not defined", out
    except V.NotationError:
        return "notation error", out
    except NotImplementedError:
        return "calculator limit", out


def run_call(ms: ModuleSet, module, doc: dict, name: str) -> tuple[str, dict]:
    """As the core's run_call: the facts of a call, worked out by the stand-in
    of step 2 (`system_forms.expand`); for a whole document, the action they
    become judged by the reference calculator, as step 2 judged it."""
    out = {"recorded": [], "rejections": None, "as_expected": False, "answers": []}
    example = doc["content"][name]
    call = example["call"]
    kind = doc["content"].get(call.get("action_kind"))
    if kind is None or kind.get("form") != "action_kind":
        return "notation error", out
    rows, _, wrong = SF.expand(kind, call, SF.State(doc, example))
    if wrong:
        return "does not fit", out
    out["recorded"] = sorted(rows, key=D.canonical)
    result = call.get("result", {})
    rows_ok = SF.bag(rows) == SF.bag(result["recorded"]) if "recorded" in result else True
    if not SF.whole(doc):
        out["as_expected"] = "recorded" in result and rows_ok
        return "ran", out
    try:
        run = E._Run(ms, module.content[name])
        store = FactStore(run.facts(), run.zone)
        action, action_facts = run._action(run.following[0])
        rejections = check(ms, run.installed, store, action_facts, action)
        out["rejections"] = neutral_rejections(rejections)
        action_ok = run._compare_action(run.following[1], rejections) is None
        out["as_expected"] = action_ok and ("rejected_by" in result or rows_ok)
        if action_ok:
            out["answers"] = asks(run, store.with_facts(action_facts), 2)
        return "ran", out
    except V.NotDefined:
        return "not defined", out
    except V.NotationError:
        return "notation error", out
    except NotImplementedError:
        return "calculator limit", out


FORMS = ("81-mappings", "82-reactions", "83-read", "86-workflows")

_read: dict[Path, tuple[list, dict]] = {}


def read(f: Path) -> tuple[list, dict]:
    """The modules of a document, for the reader: through the notation, the
    side table holding what the notation cannot say (step 2); a document of
    the system's forms as the standard writes it, every call written as the
    action it becomes (`system_forms.as_the_standard_writes_it`)."""
    if f not in _read:
        doc = json.loads(f.read_text(encoding="utf-8"))
        try:
            _read[f] = RX.read(doc)
        except N.CannotWrite:
            _read[f] = (F.read(N.module(SF.as_the_standard_writes_it(doc)), markdown=False),
                        {"ordered": {}, "kinds": set(), "actions": {}})
    return _read[f]


def main() -> int:
    X.install()
    cases = sorted(d for d in CASES.iterdir() if d.is_dir())
    library = [d for d in cases if not d.name[0].isdigit()]
    lines, sweeps, actions, calls = [], [], [], []
    for case in cases:
        if case.name in FORMS or case.name.startswith("99"):   # the system's forms of stage 4.3:
                                                              # tool/forms.py and tool/spoiled.py
            continue
        own = sorted(case.glob("*.json"))
        files = own + [f for d in library if d != case for f in sorted(d.glob("*.json"))]
        modules, sides = [], []
        for f in files:
            m, side = read(f)
            modules += m
            sides.append(side)
        for key in ("ordered", "kinds", "actions"):
            X.SIDE[key].clear()
            for side in sides:
                X.SIDE[key].update(side[key])
        ms = ModuleSet(modules)
        for f in own:
            doc = json.loads(f.read_text(encoding="utf-8"))
            module = next(m for m in ms.all_modules()
                          if m.address == doc["module"] and m.version == doc["version"])
            tag = {"case": case.name, "example": None, "module": f"{doc['module']}@{doc['version']}"}
            for name, c in doc.get("content", {}).items():
                if c.get("form") != "example":
                    continue
                if c.get("kind") in ("accept", "reject"):
                    status, out = run_action(ms, module.content[name])
                    actions.append(D.canonical(out | tag | {"example": name, "status": status}).decode("utf-8"))
                    continue
                if c.get("kind") == "call":
                    status, out = run_call(ms, module, doc, name)
                    calls.append(D.canonical(out | tag | {"example": name, "status": status}).decode("utf-8"))
                    continue
                if c.get("kind") != "compute":
                    continue
                status, answers = run_compute(ms, module.content[name])
                lines.append(D.canonical({"answers": answers, "case": case.name, "example": name,
                                          "module": f"{doc['module']}@{doc['version']}",
                                          "status": status}).decode("utf-8"))
                swept = sweep(ms, module.content[name])
                if swept is not None:
                    sweeps.append(D.canonical({"case": case.name, "example": name,
                                               "module": f"{doc['module']}@{doc['version']}",
                                               "sweep": swept}).decode("utf-8"))
    lines.sort()
    out = OWN / "answers"
    out.mkdir(exist_ok=True)
    (out / "reference.jsonl").write_text("\n".join(lines) + "\n", encoding="utf-8")
    sweeps.sort()
    (out / "reference-sweep.jsonl").write_text("\n".join(sweeps) + "\n", encoding="utf-8")
    for file, items in (("reference-actions.jsonl", actions), ("reference-calls.jsonl", calls)):
        (out / file).write_text("\n".join(sorted(items)) + "\n", encoding="utf-8")
    print(f"{len(lines)} compute examples; the sweep: {sum(len(json.loads(x)['sweep']) for x in sweeps)} questions; "
          f"{len(actions)} accept and reject; {len(calls)} calls")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
