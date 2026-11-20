"""The judge of the check Q-15-core.

    python -I -X utf8 tool/compare.py [answers-dir]

Criterion 1: every example of the core gives its expected result, and the
core's answers are the reference's, byte for byte: the same status of each
example, and the same neutral answer to each question. Criterion 3: every
fact store went through storage, and storage gave back what it was given,
alike when written in groups and one at a time, and when rebuilt. Exit 0 only if all
hold. A fault planted on purpose (tool/faults.sh) must make it exit 1.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Another check may judge its own answers (Q15_ROOT, step 5); by default, this check's own.
if "Q15_ROOT" in os.environ:
    ROOT = Path(os.environ["Q15_ROOT"]).resolve()

STAGES = {"compute": ("core.jsonl", "reference.jsonl"),
          "sweep": ("core-sweep.jsonl", "reference-sweep.jsonl"),
          "accept and reject": ("core-actions.jsonl", "reference-actions.jsonl"),
          "calls": ("core-calls.jsonl", "reference-calls.jsonl"),
          "system's forms": ("core-forms.jsonl", "reference-forms.jsonl"),
          "spoiled sets": ("core-spoiled.jsonl", "reference-spoiled.jsonl")}


def as_expected(stage: str, d: dict) -> bool:
    """Criterion 1: the example gives the result it states."""
    if stage in ("sweep", "spoiled sets"):     # a spoiled example is not as it states: only the answers count
        return True
    if d.get("status") == "replaced":
        return True
    answers = all(a["as_expected"] for a in d.get("answers", []))
    if stage == "compute":
        return d.get("status") == "ran" and answers
    if stage == "system's forms":
        return d["as_expected"]
    if stage == "accept and reject":
        return d.get("status") == "ran" and d["action_as_expected"] and answers
    return d.get("status") == "ran" and d["as_expected"] and answers


def key(d: dict) -> tuple:
    return d.get("case"), d.get("module"), d.get("example")


def replay(where: Path) -> int:
    """Criterion 3: through storage, every fact store gave back what it was
    given; writing in groups gave what writing one at a time gave; the index
    rebuilt from the journal is the index written while following.
    Criterion 2: on every question of facts, the per-entity index and the
    two-range cards answered what the slow path answers from the facts, and
    every kept value the write gate used is what the facts give."""
    if not (where / "core-replay.jsonl").exists():
        print("storage: the core wrote no report")
        return 1
    lines = [json.loads(x) for x in (where / "core-replay.jsonl").read_text(encoding="utf-8").splitlines()]
    bad = [d for d in lines if d["differ"]]
    stores = sum(int(d["stores"]) for d in lines)
    total = lambda k: sum(int(d.get(k, 0)) for d in lines)
    print(f"storage (criteria 2 and 3): {stores} fact stores through storage, {total('actions')} actions, "
          f"{total('facts')} facts; {total('reads')} questions of facts by both fast paths "
          f"({total('past')} of a past R, served by the cards); {total('kept')} kept values used; "
          f"{len(bad)} cases differ")
    for d in bad[:15]:
        print(f"  differs: {d['case']}: {d['differ'][:3]}")
    return len(bad) + (stores == 0)


def main() -> int:
    where = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "answers"
    if not where.is_absolute():
        where = ROOT / where
    failed = 0
    for stage, (core_file, reference_file) in STAGES.items():
        if not (where / core_file).exists():   # the core stopped before it wrote its answers
            print(f"{stage}: the core wrote no answers")
            failed += 1
            continue
        core = [x for x in (where / core_file).read_text(encoding="utf-8").splitlines() if x]   # an empty stage: no line
        reference = [x for x in (ROOT / "answers" / reference_file).read_text(encoding="utf-8").splitlines() if x]
        by_core = {key(json.loads(x)): x for x in core}
        by_reference = {key(json.loads(x)): x for x in reference}
        differ = [k for k in sorted(set(by_core) | set(by_reference), key=str)
                  if by_core.get(k) != by_reference.get(k)]
        not_expected = [k for k, x in by_core.items() if not as_expected(stage, json.loads(x))]
        print(f"{stage}: {len(core)} examples by the core, {len(reference)} by the reference; "
              f"{len(differ)} differ; {len(not_expected)} not as expected")
        for k in differ[:15]:
            print(f"  differs: {k}\n    core:      {by_core.get(k)}\n    reference: {by_reference.get(k)}")
        for k in not_expected[:15]:
            print(f"  not as expected: {k}")
        failed += len(differ) + len(not_expected) + (len(core) != len(reference))
    failed += replay(where)
    print("PASS" if not failed else "FAIL")
    return 0 if not failed else 1


if __name__ == "__main__":
    raise SystemExit(main())
