"""Stage 5.2: the model of the bench proved by the reference, before the core
runs it — every example of shared/insurer/ as it states.

    python -I -X utf8 tool/prove.py

Writes cases/93-insurer/ (the model) beside the content library, as the
check Q-15-core lays out its cases, then runs that check's reference
(`../Q-15-core/tool/answers.py`) over them, into answers/. The core and the
judge of step 4 then run over the same folders (README, how to run).
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEST = ROOT.parent
CASES = ROOT / "cases"


def main() -> int:
    if CASES.exists():
        shutil.rmtree(CASES)
    (CASES / "93-insurer").mkdir(parents=True)
    shutil.copy(TEST / "shared" / "insurer" / "insurer.policy@v1.json", CASES / "93-insurer")
    for d in sorted((TEST / "Q-15-module-format" / "out").iterdir()):   # the content library
        if d.is_dir() and not d.name[0].isdigit():
            shutil.copytree(d, CASES / d.name)
    answers = ROOT / "answers"
    answers.mkdir(exist_ok=True)
    env = dict(os.environ, Q15_ROOT=str(ROOT))
    r = subprocess.run([sys.executable, "-I", "-X", "utf8", str(TEST / "Q-15-core" / "tool" / "answers.py")], env=env)
    for empty in ("reference-forms.jsonl", "reference-spoiled.jsonl"):    # no example of these here
        (answers / empty).write_text("", encoding="utf-8")
    # Criterion 1: every example of the model gives the result it states, by the reference.
    bad = []
    for f in ("reference.jsonl", "reference-actions.jsonl", "reference-calls.jsonl"):
        for x in (answers / f).read_text(encoding="utf-8").splitlines():
            if not x:
                continue
            d = json.loads(x)
            ok = d.get("status") == "ran" and all(a["as_expected"] for a in d.get("answers", []))
            if "action_as_expected" in d:
                ok = ok and d["action_as_expected"]
            if f == "reference-calls.jsonl":
                ok = ok and d.get("as_expected", False)
            if not ok:
                bad.append(d)
    for d in bad:
        print("not as expected by the reference:", json.dumps(d, ensure_ascii=False)[:600])
    print("the model proved by the reference" if not bad and r.returncode == 0 else "NOT proved")
    return 1 if bad or r.returncode else 0


if __name__ == "__main__":
    raise SystemExit(main())
