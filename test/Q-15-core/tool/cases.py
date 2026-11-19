"""The cases of the check Q-15-core: the documents each set is compiled from.

    python -I -X utf8 tool/cases.py

Writes cases/<case>/*.json: the standard's cases and content library, as
`../Q-15-module-format/tool/prove.py` writes them to out/, and the system's
samples. A case whose name does not start with a digit is the content
library, read into every set (as the small compiler reads it).
"""

from __future__ import annotations

import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
FORMAT = ROOT.parent / "Q-15-module-format"
CASES = ROOT / "cases"

# The system's samples, in the cases of step 3 (Q-15-compiler/tool/system_dump.py).
SAMPLES = {"80-paper": ["paper.s1@v1.json"], "81-mappings": "mappings", "82-reactions": "reactions",
           "83-read": "read", "84-rules": "rules", "85-system": "system", "86-workflows": "workflows"}


def main() -> int:
    if CASES.exists():
        shutil.rmtree(CASES)
    n = 0
    for d in sorted((FORMAT / "out").iterdir()):
        docs = sorted(d.glob("*.json")) if d.is_dir() else []
        if docs:
            (CASES / d.name).mkdir(parents=True)
            for f in docs:
                shutil.copy(f, CASES / d.name / f.name)
                n += 1
    for case, source in SAMPLES.items():
        (CASES / case).mkdir(parents=True)
        files = [FORMAT / "samples" / f for f in source] if isinstance(source, list) \
            else sorted((FORMAT / "samples" / source).glob("*.json"))
        for f in files:
            shutil.copy(f, CASES / case / f.name)
            n += 1
    for d in sorted((ROOT / "probes").iterdir()):   # the core's own probes (tool/probes.py)
        shutil.copytree(d, CASES / d.name)
        n += len(list(d.glob("*.json")))
    if (ROOT / "spoiled").exists():                 # the spoiled sets of stage 4.3 (tool/spoiled.py)
        for d in sorted((ROOT / "spoiled").iterdir()):
            shutil.copytree(d, CASES / d.name)
            n += len(list(d.glob("*.json")))
    print(f"{n} documents in {sum(1 for _ in CASES.iterdir())} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
