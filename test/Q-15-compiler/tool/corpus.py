"""The documents for criteria 2 and 3 of the check Q-15-compiler, with the
verdict of the Python tools on each.

    python -I -X utf8 tool/corpus.py

Writes `corpus/` (documents spoiled on purpose, from a fixed seed),
`corpus/list.txt` (every document to judge: the real ones of the module
format, and the spoiled ones), and `expected/wellformed.json`: for each,
"unreadable", "refused" with the paths of its problems, or "accepted" with
its fingerprint. A document on which the Python check itself fails with an
error, instead of refusing, is listed in `expected/python-errors.txt` and
left out of the comparison.
"""

from __future__ import annotations

import copy
import json
import random
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHECK = HERE.parent
FORMAT = CHECK.parent / "Q-15-module-format"
sys.path.insert(0, str(FORMAT / "tool"))

import document as D  # noqa: E402

SEED = 15
PER_DOCUMENT = 30

OPS = ["value", "name", "get", "call", "helper", "if", "let", "with", "record", "list", "add", "not",
       "this", "T", "this_action", "contributions", "reader", "question_time", "subject", "subject_key", "nope"]
FORMS = list(D.FORMS) + ["nope"]
REPLACEMENTS = ["x", True, False, {}, [], None, "-0", "01", "1.50", "-1", "0", "1", "2026-1-1",
                "2026-11-01", "2026-11-01T09:00:00+07:00", "é", "Bad Name", "a/b", "yes", "closed",
                {"number": "1"}, {"op": "value", "value": {"number": "1"}}, ["a"], ["a", "a"]]


def paths(x, here=()):
    """Every place in a document: (path, value)."""
    yield here, x
    if isinstance(x, dict):
        for k, v in x.items():
            yield from paths(v, here + (k,))
    elif isinstance(x, list):
        for i, v in enumerate(x):
            yield from paths(v, here + (i,))


def at(doc, path):
    for p in path:
        doc = doc[p]
    return doc


def spoil(doc, rng):
    d = copy.deepcopy(doc)
    places = list(paths(d))
    path, v = places[rng.randrange(len(places))]
    parent = at(d, path[:-1]) if path else None
    key = path[-1] if path else None
    kind = rng.randrange(9)
    if kind == 0 and isinstance(parent, dict):
        del parent[key]
    elif kind == 1 and isinstance(v, dict):
        v[rng.choice(["zz_unknown", "required", "many", "op", "form", "kind", "result", "label"])] = rng.choice(REPLACEMENTS)
    elif kind == 2 and isinstance(v, dict) and "op" in v:
        v["op"] = rng.choice(OPS)
    elif kind == 3 and isinstance(v, dict) and "form" in v:
        v["form"] = rng.choice(FORMS)
    elif kind == 4 and isinstance(v, str) and parent is not None:
        parent[key] = rng.choice([v + "\n", "-" + v, v.upper(), v + " ", "", v + v])
    elif kind == 5 and isinstance(v, list) and v:
        if rng.random() < 0.5:
            v.append(copy.deepcopy(v[0]))
        else:
            v.clear()
    elif kind == 6 and isinstance(parent, dict):
        parent[rng.choice(["Bad Key", "a.b", key + "\n" if isinstance(key, str) else "k"])] = parent.pop(key)
    elif parent is not None:
        parent[key] = copy.deepcopy(rng.choice(REPLACEMENTS))
    else:
        return None
    return json.dumps(d, ensure_ascii=False, indent=1)


def at_version(t: str, insert: str, replaced: str = "") -> str:
    """The text of the document, with `insert` written at the start of its version."""
    return re.sub(r'("version":\s*")' + replaced, lambda m: m.group(1) + insert, t, count=1)


TEXT_SPOILS = [
    ("a JSON number", lambda t: t.replace('"1"', "1", 1)),
    ("a key written twice", lambda t: t.replace('{', '{"module": "a/b", ', 1)),
    ("a trailing comma", lambda t: t.replace("\n}", ",\n}", 1)),
    ("NaN", lambda t: t.replace('"1"', "NaN", 1)),
    ("a byte order mark", lambda t: "﻿" + t),
    ("half a character", lambda t: at_version(t, r"\ud800")),
    ("a control character", lambda t: at_version(t, "\u0001")),
    ("an escape", lambda t: at_version(t, r"\u0076", "v")),
    ("not closed", lambda t: t[: len(t) // 2]),
]


def verdict(text: str):
    try:
        doc = D.load(text)
    except D.DocumentError:
        return {"verdict": "unreadable"}
    problems = D.check(doc)
    if problems:
        return {"verdict": "refused", "problems": sorted(p.split(": ", 1)[0] for p in problems)}
    return {"verdict": "accepted", "fingerprint": D.fingerprint(doc)}


def main() -> int:
    rng = random.Random(SEED)
    real = sorted(FORMAT.glob("out/*/*.json")) + sorted(FORMAT.glob("samples/**/*.json"))
    corpus = CHECK / "corpus"
    corpus.mkdir(exist_ok=True)
    listed, expected, errors = [], {}, []
    n = 0
    for f in real:
        text = f.read_text(encoding="utf-8")
        listed.append(f)
        doc = json.loads(text)
        for i in range(PER_DOCUMENT):
            spoiled = spoil(doc, rng)
            if spoiled is None:
                continue
            n += 1
            p = corpus / f"{n:05d}.json"
            p.write_text(spoiled, encoding="utf-8")
            listed.append(p)
        for what, change in TEXT_SPOILS:
            assert change(text) != text, (f, what)
            n += 1
            p = corpus / f"{n:05d}.json"
            p.write_text(change(text), encoding="utf-8")
            listed.append(p)
    judged = 0
    for p in listed:
        rel = p.relative_to(CHECK.parent).as_posix()
        try:
            expected[rel] = verdict(p.read_text(encoding="utf-8"))
            judged += 1
        except Exception as e:  # the Python check fails instead of refusing
            errors.append(f"{rel}: {type(e).__name__}: {e}")
    (corpus / "list.txt").write_text("\n".join(p.relative_to(CHECK.parent).as_posix() for p in listed) + "\n", encoding="utf-8")
    (CHECK / "expected").mkdir(exist_ok=True)
    (CHECK / "expected" / "wellformed.json").write_text(
        json.dumps(expected, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
    (CHECK / "expected" / "python-errors.txt").write_text("\n".join(errors) + ("\n" if errors else ""), encoding="utf-8")
    counts = {}
    for v in expected.values():
        counts[v["verdict"]] = counts.get(v["verdict"], 0) + 1
    print(f"{len(real)} real documents, {n} spoiled; judged {judged}: {counts}; the Python check failed on {len(errors)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
