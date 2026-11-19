"""The reference answers of stage 4.3: the examples of the system's forms —
mappings, read rules, agent workflows, reactions — judged by the stand-ins of
step 2 (`../Q-15-module-format/tool/`), in the neutral form the core writes.

    python -I -X utf8 tool/forms.py

Writes answers/reference-forms.jsonl, one line per example:

  message_in, answer   "in": the call the message becomes (as `normal` writes
                       it), or the reason the mapping rejects it, or a problem;
                       "standard": whether the reference calculator agrees
                       with the call, where the example states one
  message_out, answer  "sent": the recipient, the system, the address, and the
                       fields, computed at the time of the decision; a group
                       with no order sorted. In a set with read rules,
                       "closed": the parts closed to the one who receives
  sees                 "questions": visible or closed, and why
  agent                "attempts": visible or closed and why, or what a call
                       became; "handed_over": what is wrong with a subject a
                       reaction hands over
  react                "found": what is wrong, as far as the checks reach

and "as_expected": whether the stand-in finds the example as it states.
"""

from __future__ import annotations

import datetime as dt
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FORMAT = ROOT.parent / "Q-15-module-format"
sys.path.insert(0, str(FORMAT / "tool"))

import document as D        # noqa: E402
import extensions as X      # noqa: E402
import mappings as M        # noqa: E402
import reactions as F       # noqa: E402
import read_rules as RR     # noqa: E402
import workflows as W       # noqa: E402

GROUPS = {"mappings": "81-mappings", "reactions": "82-reactions", "read": "83-read", "workflows": "86-workflows"}


def utc(x):
    """Every instant in one writing, every group with no order sorted."""
    if isinstance(x, tuple):
        return sorted((utc(m) for m in x[1]), key=D.canonical)
    if isinstance(x, list):
        return [utc(m) for m in x]
    if isinstance(x, dict):
        if set(x) == {"instant"}:
            return {"instant": M._utc(x["instant"])}
        return {k: utc(v) for k, v in x.items()}
    return x


def message_in(doc: dict, name: str, calculator) -> tuple[dict, bool]:
    c = doc["content"][name]
    try:
        call = M.apply(doc, name)
        got = {"call": json.loads(M.normal(call, doc["content"][call["action_kind"]]))}
    except M.Rejected as r:
        got = {"rejected": r.reason}
    except M.Problem:
        got = {"problem": True}
    out = {"in": got}
    found = M.message_in(doc, name)
    if not found and "call" in c.get("result", {}):
        found = calculator.judged(name)
        out["standard"] = not found
    return out, not found


def sent(calculator, name: str) -> dict:
    try:
        return utc(calculator.sent(name))
    except M.Problem:
        return {"problem": True}
    except Exception:
        return {"error": True}


PROBLEM = {"problem": True, "as_expected": False}    # the example cannot be judged at all


def mapping_line(doc: dict, name: str, calculator) -> dict:
    kind = doc["content"][name]["kind"]
    out, ok = {}, True
    if kind in ("message_in", "answer"):
        got, ok = message_in(doc, name, calculator)
        out |= got
    if kind in ("message_out", "answer"):
        out["sent"] = sent(calculator, name)
        ok = ok and not calculator.message_out(name)
    return out | {"as_expected": ok}


def mappings(doc: dict) -> dict:
    try:
        calculator = M.Calculator(doc)
    except Exception:
        return {name: PROBLEM for name in M.examples(doc)}
    lines = {}
    for name in M.examples(doc):
        try:
            lines[name] = mapping_line(doc, name, calculator)
        except Exception:
            lines[name] = PROBLEM
    return lines


def read_line(installed, module: str, name: str) -> dict:
    reading = RR.Reading(installed, module, name)
    c = installed.docs[module]["content"][name]
    if c["kind"] == "sees":
        found = reading.sees()
        return {"questions": reading.outcomes, "as_expected": not found}
    calculator = object.__new__(M.Calculator)
    calculator.doc, calculator.set, calculator.module = installed.docs[module], installed.set, reading.run.module
    out = {"sent": sent(calculator, name)}
    s = calculator.sent(name)
    to = s.get("recipient", s.get("system"))
    mapping = installed.docs[module]["content"][c["send"]["mapping"]]
    out["closed"] = reading.closed_parts(mapping, reading.entity(c["send"]["about"]), reading.entity(to),
                                         reading.instant(c["send"]["at"]))
    return out | {"as_expected": not reading.message()}


def read(docs: list[dict], own=RR.OWN) -> dict:
    try:
        installed = RR.Installed(docs, own)
    except Exception:
        return {key: PROBLEM for key in RR.examples(docs)}
    lines = {}
    for module, name in RR.examples(docs):
        try:
            lines[(module, name)] = read_line(installed, module, name)
        except Exception:
            lines[(module, name)] = PROBLEM
    return lines


def workflows(doc: dict) -> dict:
    try:
        installed = W.Installed(doc)
    except Exception:
        return {name: PROBLEM for name in W.examples(doc)}
    lines = {}
    for name in W.examples(doc):
        try:
            fences = W.Fences(installed, name)
            found = fences.attempts()
            handed = fences.handed_over()
            lines[name] = {"attempts": fences.outcomes, "handed_over": handed, "as_expected": not (found or handed)}
        except Exception:
            lines[name] = PROBLEM
    sees = [n for n, c in doc["content"].items() if c["form"] == "example" and c.get("kind") == "sees"]
    if sees:       # judged by no proof of step 2: here by the stand-in of the read gate
        carriers = {**doc, "content": {n: ({"form": "example", "kind": "compute", "title": n, "explanation": n,
                                            "zone": c.get("zone", "+00:00"), "facts": c.get("facts", {})}
                                           if c["form"] == "example" and c.get("kind") == "agent" else c)
                                       for n, c in doc["content"].items()}}
        for (_, name), line in read([carriers], own=frozenset()).items():
            if name in sees:
                lines[name] = line
    return lines


def reactions(doc: dict) -> dict:
    try:
        asked = F.Asked(doc)
    except Exception:
        return {name: PROBLEM for name in F.examples(doc)}
    lines = {}
    for name in F.examples(doc):
        found = asked.problems(name)
        if any(f.startswith("cannot be run") for f in found):
            lines[name] = PROBLEM
        else:
            lines[name] = {"found": found, "as_expected": not found}
    return lines


def main() -> int:
    X.install()
    lines = []

    def add(case: str, doc: dict, name: str, line: dict):
        lines.append(D.canonical(line | {"case": case, "example": name,
                                         "module": f"{doc['module']}@{doc['version']}"}).decode("utf-8"))

    for group, case in GROUPS.items():
        docs = [json.loads(f.read_text(encoding="utf-8")) for f in sorted((FORMAT / "samples" / group).glob("*.json"))]
        if group == "read":
            by = {d["module"]: d for d in docs}
            for _, modules in RR.SETS:
                for (module, name), line in read([by[m] for m in modules]).items():
                    add(case, by[module], name, line)
            continue
        judge = {"mappings": mappings, "workflows": workflows, "reactions": reactions}[group]
        for doc in docs:
            for name, line in judge(doc).items():
                add(case, doc, name, line)
    lines.sort()
    out = ROOT / "answers"
    out.mkdir(exist_ok=True)
    (out / "reference-forms.jsonl").write_text("\n".join(lines) + "\n", encoding="utf-8")
    ok = sum(json.loads(x)["as_expected"] for x in lines)
    print(f"{len(lines)} examples of the system's forms; {ok} as expected")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
