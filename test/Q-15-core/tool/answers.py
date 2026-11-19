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
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
FORMAT_TOOL = ROOT.parent / "Q-15-module-format" / "tool"
sys.path.insert(0, str(FORMAT_TOOL))

import document as D            # noqa: E402
import extensions as X          # noqa: E402
import rule_extensions as RX    # noqa: E402
from calculator import examples as E    # noqa: E402
from calculator import values as V      # noqa: E402
from calculator.compute import Evaluator, FactStore  # noqa: E402
from calculator.reader import Property, Rule  # noqa: E402
from calculator.module_set import ModuleSet  # noqa: E402

CASES = ROOT / "cases"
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


_read: dict[Path, tuple[list, dict]] = {}


def read(f: Path) -> tuple[list, dict]:
    if f not in _read:
        _read[f] = RX.read(json.loads(f.read_text(encoding="utf-8")))
    return _read[f]


def main() -> int:
    X.install()
    cases = sorted(d for d in CASES.iterdir() if d.is_dir())
    library = [d for d in cases if not d.name[0].isdigit()]
    lines, sweeps = [], []
    for case in cases:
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
            for name, c in doc.get("content", {}).items():
                if c.get("form") != "example" or c.get("kind") != "compute":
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
    out = ROOT / "answers"
    out.mkdir(exist_ok=True)
    (out / "reference.jsonl").write_text("\n".join(lines) + "\n", encoding="utf-8")
    sweeps.sort()
    (out / "reference-sweep.jsonl").write_text("\n".join(sweeps) + "\n", encoding="utf-8")
    print(f"{len(lines)} compute examples; the sweep: {sum(len(json.loads(x)['sweep']) for x in sweeps)} questions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
