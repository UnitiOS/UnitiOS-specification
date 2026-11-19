"""The spoiled documents of stage 4.3: the faults step 2 planted in the
system's samples to prove its stand-ins (M7 and M8, V6 and V7, W6 and W7, F4
and F5), each now a case of its own. The samples are all as they state, so a
check that speaks only of a wrong example is tried here: on every spoiled
document the core must judge every example as the stand-in judges it.

    python -I -X utf8 tool/spoiled.py

Writes spoiled/99NNNNN-<group>/*.json (read into cases/ by tool/cases.py) and
answers/reference-spoiled.jsonl, in the neutral form of tool/forms.py. Only
documents that are still well formed are kept: the compiler refuses the
others, and step 3 proved that.
"""

from __future__ import annotations

import copy
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import forms as FM          # noqa: E402
from forms import D, F, M, RR, W, X, FORMAT, ROOT   # noqa: E402

OUT = ROOT / "spoiled"


def variants():
    """(group, docs) for every spoiled set of documents."""
    def load(group):
        return {d["module"]: d for d in (json.loads(f.read_text(encoding="utf-8"))
                                         for f in sorted((FORMAT / "samples" / group).glob("*.json")))}

    docs = load("mappings")
    for module, _, plant in M.FAULTS:
        changed = copy.deepcopy(docs[module])
        plant(changed)
        yield "mappings", [changed]
    for doc in docs.values():
        for name in M.examples(doc, ("message_in",)):
            if "call" not in doc["content"][name]["result"]:
                continue
            for _, text, _ in M.spoiled_messages(doc, name):
                changed = copy.deepcopy(doc)
                changed["content"][name]["message"]["text"] = text
                yield "mappings", [changed]

    docs = load("reactions")
    for module, _, plant in F.FAULTS:
        changed = copy.deepcopy(docs[module])
        plant(changed)
        yield "reactions", [changed]
    for doc in docs.values():
        for _, changed in F.dropped_and_added(doc):
            yield "reactions", [changed]
        yield from (("reactions", [changed]) for changed in marked_late(doc))

    docs = load("read")
    sets = {title: [docs[m] for m in modules] for title, modules in RR.SETS}
    for title, _, plant in RR.FAULTS:
        if plant is None:            # the same documents, with another list of the organisation's own
            continue
        changed = copy.deepcopy(sets[title])
        plant(changed)
        yield "read", changed
    for members in sets.values():
        for _, _, changed in RR.rule_faults(members):
            yield "read", changed
        for i, d in enumerate(members):
            for name, c in d["content"].items():
                if c["form"] == "example" and c.get("kind") == "sees":
                    for k, q in enumerate(c["questions"]):
                        changed = copy.deepcopy(members)
                        changed[i]["content"][name]["questions"][k]["result"] = (
                            {"closed": True} if "visible" in q["result"] else {"visible": True})
                        yield "read", changed

    docs = load("workflows")
    for module, _, plant in W.FAULTS:
        changed = copy.deepcopy(docs[module])
        plant(changed)
        yield "workflows", [changed]
    for doc in docs.values():
        for _, _, changed in W.part_faults(doc):
            yield "workflows", [changed]
        for name in W.examples(doc):
            for k, a in enumerate(doc["content"][name]["attempts"]):
                result = a["question"]["result"] if "question" in a else a["call"]["result"]
                for other in W.flipped(result):
                    changed = copy.deepcopy(doc)
                    target = changed["content"][name]["attempts"][k]
                    (target["question"] if "question" in target else target["call"])["result"] = other
                    yield "workflows", [changed]


def marked_late(doc: dict):
    """Added in step 4: every firing on time of a reaction that marks its late
    firings, marked late. No fault of step 2 reaches the check "marked late,
    yet known at its time"; this does."""
    for name in F.examples(doc):
        for k, step in enumerate(doc["content"][name]["steps"]):
            for i, firing in enumerate(step.get("fires", [])):
                if doc["content"].get(firing["reaction"], {}).get("late") != "fire_marked":
                    continue
                for j, member in enumerate(firing.get("members") or [firing]):
                    if "late" in member:
                        continue
                    changed = copy.deepcopy(doc)
                    target = changed["content"][name]["steps"][k]["fires"][i]
                    (target["members"][j] if firing.get("members") else target)["late"] = True
                    yield changed


def judged(group: str, docs: list[dict]) -> dict:
    """Every example of the spoiled set, judged by the stand-in."""
    if group == "read":
        return FM.read(docs)
    doc = docs[0]
    judge = {"mappings": FM.mappings, "workflows": FM.workflows, "reactions": FM.reactions}[group]
    return {(doc["module"], n): line for n, line in judge(doc).items()}


def main() -> int:
    X.install()
    if OUT.exists():
        shutil.rmtree(OUT)
    lines, n, skipped = [], 0, 0
    for group, docs in variants():
        if any(D.check(d) for d in docs):
            skipped += 1
            continue
        n += 1
        case = f"99{n:05d}-{group}"
        (OUT / case).mkdir(parents=True)
        for d in docs:
            (OUT / case / f"{d['module'].replace('/', '.')}@{d['version']}.json").write_bytes(
                (json.dumps(d, ensure_ascii=False, indent=1) + "\n").encode("utf-8"))
        versions = {d["module"]: d["version"] for d in docs}
        for (module, name), line in judged(group, docs).items():
            lines.append(D.canonical(line | {"case": case, "example": name,
                                             "module": f"{module}@{versions[module]}"}).decode("utf-8"))
    lines.sort()
    (ROOT / "answers").mkdir(exist_ok=True)
    (ROOT / "answers" / "reference-spoiled.jsonl").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{n} spoiled sets ({skipped} not well formed, left out); {len(lines)} examples judged")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
