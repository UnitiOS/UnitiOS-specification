"""The standard's reader on every document of the corpus: criterion 3 for the
standard's forms, against the reference itself (D-137).

    python -I -X utf8 tool/agreement.py

For every document of `corpus/list.txt` that the draft's check accepts, its
standard part (`system_dump.standard_part`: the system's cards, the marks of
the system, and the examples left out) is written in the standard's notation
and read by the reference calculator, with the extensions of the rule
language installed. Writes `expected/reference.json`: for each such document,
"read" or "refused". The compiler's verdict on the same documents — the check
of form, then reading the module into its model — is set beside it by
`compare.py`: a document the compiler takes that the standard refuses, or
the reverse, is a difference.
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHECK = HERE.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(CHECK.parent / "Q-15-module-format" / "tool"))

import document as D                 # noqa: E402
import extensions as X               # noqa: E402
import system_dump as SD             # noqa: E402
import to_notation as N              # noqa: E402
from calculator import reader as R   # noqa: E402
from calculator.values import NotationError  # noqa: E402


def reference_verdict(doc: dict) -> tuple[str, str]:
    try:
        text = N.module(SD.standard_part(doc))
    except N.CannotWrite as error:
        return "refused", f"cannot be written: {error}"
    except KeyError as error:  # a part a complete module has is missing
        return "refused", f"cannot be written: no {error}"
    try:
        R.read(text, markdown=False)
    except NotationError as error:
        return "refused", re.sub(r"line \d+(, near [^:]*)?: ", "", str(error))
    return "read", ""


def main() -> int:
    X.install()
    listed = (CHECK / "corpus" / "list.txt").read_text(encoding="utf-8").split()
    result, why = {}, Counter()
    for rel in listed:
        text = (CHECK.parent / rel).read_text(encoding="utf-8")
        try:
            doc = D.load(text)
            if D.check(doc):
                continue
        except Exception:
            continue
        verdict, reason = reference_verdict(doc)
        result[rel] = verdict
        if verdict == "refused":
            why[reason[:90]] += 1
    (CHECK / "expected" / "reference.json").write_text(
        json.dumps(result, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
    counts = Counter(result.values())
    print(f"{len(result)} documents well formed by the draft: {dict(counts)}")
    for reason, n in why.most_common():
        print(f"  {n:4}  {reason}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
