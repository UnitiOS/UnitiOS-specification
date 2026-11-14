"""The proofs of the check Q-15-module-format, for the standard's forms.

Run from anywhere:

    python -I tool/prove.py [folder for the documents]

Every module of the standard's conformance cases and content is translated
into a document, written back to the notation, and run by the reference
calculator. Five proofs, each must show 0 differences:

  1. well formed   every document passes the check of its form
  2. there and back, the tree
                   the formula of every rule, read again from the notation
                   written back, is the same tree
  3. there and back, the fingerprint
                   translating the notation written back gives a document
                   with the same fingerprint
  4. the results   the calculator gives every example the same status on
                   the notation written back as on the original
  5. one writing   a document written in another order of keys, with other
                   spacing, has the same fingerprint

And two proofs that the proofs can fail:

  6. a changed result, put into the document, makes its example fail
  7. a document that is not well formed is refused
"""

from __future__ import annotations

import collections
import copy
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import from_notation as F     # noqa: E402
import to_notation as N       # noqa: E402
from calculator import reader as R                    # noqa: E402
from calculator.examples import run_all              # noqa: E402
from calculator.module_set import ModuleSet           # noqa: E402

STANDARD = F.REFERENCE.parent
LIBRARY = sorted((STANDARD / "content").rglob("*.md"))
FILES = sorted((STANDARD / "conformance").glob("[0-9]*.md")) + LIBRARY


def statuses(own: list, other: list) -> dict:
    """The status of every example of `own`, run by the calculator."""
    addresses = {m.address for m in own}
    return {(r.example, r.version): r.status for r in run_all(ModuleSet(own + other))
            if r.example.rpartition("/")[0] in addresses}


def shuffled(x, rng):
    if isinstance(x, dict):
        keys = list(x)
        rng.shuffle(keys)
        return {k: shuffled(x[k], rng) for k in keys}
    if isinstance(x, list):
        return [shuffled(v, rng) for v in x]
    return x


WRONG_VALUE = {"op": "value", "value": {"number": "123456789", "unit": {"IDR": "1"}}}


def wrong(result: dict) -> dict:
    """A result that is certainly wrong, by the shape of the right one."""
    if "accepted" in result:
        return {"rejected_by": "CONCEPT-6"}
    if "rejected_by" in result:
        return {"accepted": True}
    if "not_computable" in result:
        return {"empty": True}
    if "empty" in result:
        return {"not_computable": "division by zero"}
    return {"value": WRONG_VALUE}


def with_wrong_results(doc: dict) -> dict:
    doc = copy.deepcopy(doc)
    for c in doc.get("content", {}).values():
        if c["form"] == "example":
            if "action" in c:
                c["action"]["result"] = wrong(c["action"]["result"])
            for q in c.get("questions", []):
                q["result"] = wrong(q["result"])
    return doc


def count_nodes(x) -> int:
    if isinstance(x, dict):
        return ("op" in x) + sum(count_nodes(v) for v in x.values())
    if isinstance(x, list):
        return sum(count_nodes(v) for v in x)
    return 0


NOT_WELL_FORMED = [
    ("a JSON number", '{"module":"a/b","version":"v1","forms":{"module":1}}'),
    ("a key written twice", '{"module":"a/b","module":"a/c","version":"v1","forms":{"module":"1"}}'),
    ("null", '{"module":"a/b","version":"v1","forms":{"module":"1"},"uses":null}'),
    ("an unknown part", '{"module":"a/b","version":"v1","forms":{"module":"1"},"extra":{}}'),
    ("a number with a thousands comma",
     '{"module":"a/b","version":"v1","forms":{"module":"1","helper":"1","formula":"1"},"content":{"r":{"form":"helper",'
     '"formula":{"op":"value","value":{"number":"1,500"}}}}}'),
    ("a number with a zero to spare",
     '{"module":"a/b","version":"v1","forms":{"module":"1","helper":"1","formula":"1"},"content":{"r":{"form":"helper",'
     '"formula":{"op":"value","value":{"number":"1.50"}}}}}'),
    ("the sign × as an op",
     '{"module":"a/b","version":"v1","forms":{"module":"1","helper":"1","formula":"1"},"content":{"r":{"form":"helper",'
     '"formula":{"op":"×","a":{"op":"this"},"b":{"op":"this"}}}}}'),
    ("text not in the normal form NFC",
     '{"module":"a/b","version":"v1","forms":{"module":"1","concept":"1"},"content":{"C":{"form":"concept",'
     '"label":{"en":"Cafe\\u0301"}}}}'),
    ("a date written the notation's way",
     '{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},"content":{"e":{"form":"example",'
     '"questions":[{"entity":"x","property":"p","T":"6 Oct 2026"}]}}}'),
    ("an instant without its offset",
     '{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},"content":{"e":{"form":"example",'
     '"questions":[{"entity":"x","property":"p","R":"2026-10-06T12:00:00"}]}}}'),
    ("a fact with no label",
     '{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},"content":{"e":{"form":"example",'
     '"facts":{"rows":[{"entity":"x","property":"p","valid":"2026-10-06"}]}}}}'),
    ("a label written twice in one example",
     '{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},"content":{"e":{"form":"example",'
     '"facts":{"rows":[{"label":"f1","entity":"x","property":"p","valid":"2026-10-06"},'
     '{"label":"f1","entity":"y","property":"p","valid":"2026-10-06"}]}}}}'),
    ("'no' written out where it is left out",
     '{"module":"a/b","version":"v1","forms":{"module":"1","applies_to":"1"},'
     '"applies_to":{"C":{"p":{"required":false}}}}'),
    ("a form used and not stated",
     '{"module":"a/b","version":"v1","forms":{"module":"1"},"content":{"C":{"form":"concept"}}}'),
    ("a form in a version this reader does not know",
     '{"module":"a/b","version":"v1","forms":{"module":"1","concept":"2"},"content":{"C":{"form":"concept"}}}'),
]

HALF_DONE = ('{"module":"a/b","version":"draft","forms":{"module":"1","computed":"1"},'
             '"content":{"total":{"form":"computed","concept":"Order"}}}')


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent / "out"
    rng = random.Random(20261114)
    count = collections.Counter()
    different = collections.Counter()
    size = collections.Counter()

    # Translate every file, and write every document back to the notation.
    docs: dict[Path, list[dict]] = {}
    back: dict[Path, str] = {}
    originals: dict[Path, list] = {f: F.read(f.read_text(encoding="utf-8"), markdown=True) for f in FILES}
    for f in FILES:
        other = [m for p in LIBRARY if p != f for m in originals[p]]
        module_set = ModuleSet(originals[f] + other)
        docs[f] = [F.document(m, module_set) for m in originals[f]]
        back[f] = "\n".join(N.module(d) for d in docs[f])
        folder = out / f.stem
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "written-back.uniti").write_text(back[f], encoding="utf-8", newline="\n")
        size["notation, the uniti blocks of the source"] += len(R.from_markdown(
            f.read_text(encoding="utf-8")).replace("\n\n", "\n").encode("utf-8"))
        for d in docs[f]:
            name = f"{d['module'].replace('/', '.')}@{d['version']}.json"
            (folder / name).write_text(D.pretty(d), encoding="utf-8", newline="\n")
            count["modules"] += 1
            count["formula nodes"] += count_nodes(d)
            size["documents, canonical"] += len(D.canonical(d))
            size["documents, as kept in files"] += len(D.pretty(d).encode("utf-8"))
            for c in d.get("content", {}).values():
                count["cards: " + c["form"]] += 1
            count["cards: applies_to"] += len(d.get("applies_to", {}))
            # 1. well formed
            problems = D.check(d)
            different["1. not well formed"] += bool(problems)
            for p in problems[:5]:
                print(f"  NOT WELL FORMED {f.name} {d['module']}: {p}")
            # 5. one writing
            other_writing = json.dumps(shuffled(d, rng), indent=rng.choice([None, 1, 7]),
                                       ensure_ascii=rng.choice([True, False]))
            same = (D.fingerprint(D.load(other_writing)) == D.fingerprint(d)
                    and D.fingerprint(D.load(D.pretty(d))) == D.fingerprint(d))
            different["5. fingerprint differs in another writing"] += not same

    # There and back.
    again: dict[Path, list] = {f: F.read(back[f], markdown=False) for f in FILES}
    for f in FILES:
        other = [m for p in LIBRARY if p != f for m in again[p]]
        module_set = ModuleSet(again[f] + other)
        docs_again = [F.document(m, module_set) for m in again[f]]
        # 2. the tree of every rule
        first = {(m.full_name, name): e.expression for m in originals[f]
                 for name, e in m.content.items() if isinstance(e, R.Rule)}
        second = {(m.full_name, name): e.expression for m in again[f]
                  for name, e in m.content.items() if isinstance(e, R.Rule)}
        count["rules"] += len(first)
        different["2. tree differs there and back"] += (first.keys() != second.keys()) + sum(
            first[k] != second.get(k) for k in first)
        # 3. the fingerprint
        count["fingerprints compared"] += len(docs[f])
        different["3. fingerprint differs there and back"] += (len(docs[f]) != len(docs_again)) + sum(
            D.fingerprint(a) != D.fingerprint(b) for a, b in zip(docs[f], docs_again))

    # 4. the results, by the calculator on the reader as it is. The library
    # modules are the ones written back too.
    plain = {f: R.read(f.read_text(encoding="utf-8"), markdown=True) for f in FILES}
    plain_back = {f: R.read(back[f]) for f in FILES}
    status_count = collections.Counter()
    passed_before: dict[Path, dict] = {}
    for f in FILES:
        before = statuses(plain[f], [m for p in LIBRARY if p != f for m in plain[p]])
        after = statuses(plain_back[f], [m for p in LIBRARY if p != f for m in plain_back[p]])
        passed_before[f] = before
        count["examples"] += len(before)
        status_count.update(before.values())
        different["4. status of an example differs"] += (before.keys() != after.keys()) + sum(
            before[k] != after.get(k) for k in before)
        for k in before:
            if before[k] != after.get(k):
                print(f"  DIFFERENT {f.name} {k}: {before[k]} -> {after.get(k)}")

    # 6. a changed result must make its example fail
    not_caught = 0
    for f in FILES:
        text = "\n".join(N.module(with_wrong_results(d)) for d in docs[f])
        after = statuses(R.read(text), [m for p in LIBRARY if p != f for m in plain_back[p]])
        for k, status in passed_before[f].items():
            if status == "passed":
                count["changed results tried"] += 1
                not_caught += after.get(k) != "failed"
    different["6. changed result not caught"] = not_caught

    # 7. documents that are not well formed are refused; a half-done one is not
    for what, text in NOT_WELL_FORMED:
        try:
            refused = bool(D.check(D.load(text)))
        except D.DocumentError:
            refused = True
        count["not well formed, tried"] += 1
        different["7. not well formed, yet accepted"] += not refused
        if not refused:
            print(f"  ACCEPTED: {what}")
    different["7. half-done draft refused"] = int(bool(D.check(D.load(HALF_DONE))))

    print(f"files read: {len(FILES)}, of which hold modules: {sum(bool(docs[f]) for f in FILES)}")
    for k in sorted(count):
        print(f"{k}: {count[k]}")
    print("examples by status on the original: " + ", ".join(f"{k} {v}" for k, v in sorted(status_count.items())))
    for k in sorted(size):
        print(f"bytes, {k}: {size[k]}")
    print()
    for k in sorted(different):
        print(f"{k}: {different[k]}")
    total = sum(different.values())
    print(f"\nRESULT: {'PASS' if total == 0 else 'FAIL'} ({total} differences)")
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
