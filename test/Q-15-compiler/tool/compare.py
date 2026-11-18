"""Compares the compiler's output (`actual/`) with the Python tools' (`expected/`).

    python -I -X utf8 tool/compare.py

Criterion 1: every neutral dump identical ("reason" of a refusal left out:
the words of an error are not compared, only that it is refused).
Criteria 2 and 3: for every document of the corpus, the same verdict, the
same fingerprint, the same paths of problems. Documents on which the Python
check fails with an error are listed apart.
"""

from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path

CHECK = Path(__file__).resolve().parent.parent


def without_reason(text: str):
    d = json.loads(text)
    d.pop("reason", None)
    return d


def main() -> int:
    exp = CHECK / "expected"
    act = Path(sys.argv[1]) if len(sys.argv) > 1 else CHECK / "actual"
    cases = {p.name for p in (CHECK.parent / "Q-15-module-format" / "out").iterdir() if p.is_dir()}
    failed = False
    for title, e_root, a_root, wanted in (
            ("dumps of the standard's cases", exp, act, lambda n: n in cases),
            ("dumps of the spoiled sets", CHECK / "links" / "expected", act / "links", lambda n: n[0] == "9"),
            ("dumps of the system's samples", CHECK / "system" / "expected", act / "system", lambda n: n[0] in "78")):
        e = {p.relative_to(e_root).as_posix(): p for p in e_root.glob("*/*.json") if wanted(p.parent.name)}
        a = {p.relative_to(a_root).as_posix(): p for p in a_root.glob("*/*.json") if wanted(p.parent.name)}
        missing, extra = sorted(set(e) - set(a)), sorted(set(a) - set(e))
        differ = [k for k in sorted(set(e) & set(a))
                  if without_reason(e[k].read_text(encoding="utf-8")) != without_reason(a[k].read_text(encoding="utf-8"))]
        by = Counter(k.split("/")[0].split("-", 1)[-1] for k in differ)
        print(f"{title}: {len(e)} expected, {len(a)} written; missing {len(missing)}, extra {len(extra)}, different {len(differ)} {dict(by)}")
        for k in (missing + extra + differ)[:5]:
            print("  ", k)
        failed = failed or bool(missing or extra or differ)

    we = json.loads((exp / "wellformed.json").read_text(encoding="utf-8"))
    wa = json.loads((act / "wellformed.json").read_text(encoding="utf-8"))
    compiles = {k: v.pop("compiles") for k, v in wa.items() if "compiles" in v}
    kinds, first = Counter(), []
    for k, v in we.items():
        if v != wa.get(k):
            kinds[(v["verdict"], (wa.get(k) or {}).get("verdict"))] += 1
            first.append(k)
    verdicts = Counter(v["verdict"] for v in we.values())
    print(f"documents: {len(we)} compared {dict(verdicts)}; different {len(first)} {dict(kinds)}")
    for k in first[:10]:
        print("  ", k, json.dumps(we[k])[:200], "|", json.dumps(wa.get(k))[:200])
    # Criterion 3 against the standard itself: what the compiler takes — well
    # formed, and read into its model — the standard's reader reads (D-137).
    ref = json.loads((exp / "reference.json").read_text(encoding="utf-8"))
    against = Counter()
    for k, v in ref.items():
        mine = "read" if wa.get(k, {}).get("verdict") == "accepted" and compiles.get(k) else "refused"
        if mine != v:
            against[(v, mine)] += 1
            if sum(against.values()) <= 5:
                print("   against the standard:", k, "standard", v, "compiler", mine)
    print(f"against the standard's reader: {len(ref)} documents; different {sum(against.values())} {dict(against)}")
    failed = failed or bool(against)
    errors = [l.split(": ")[0] for l in (exp / "python-errors.txt").read_text(encoding="utf-8").splitlines() if l]
    print(f"the Python check failed on {len(errors)}; the compiler on these: {dict(Counter(wa[k]['verdict'] for k in errors if k in wa))}")
    return 1 if (failed or first) else 0


if __name__ == "__main__":
    sys.exit(main())
