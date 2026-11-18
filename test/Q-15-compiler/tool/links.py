"""Module sets spoiled on purpose, for the linker: the reference side.

    python -I -X utf8 tool/links.py

The standard's conformance cases link without a fault: no name in two
modules, no module not used, no loop. So the linker's refusals are never
seen there. This tool makes, from every case of the module format's `out/`,
cases with one fault of linking each — every document still well formed —
and writes them to `links/cases/<n>-<fault>/`, with the content library beside
them. Their dumps, from the reference calculator, go to `links/expected/`,
as `dump.py` writes them. The reference reads each document written back in
the standard's notation (`to_notation`, proved "there and back" in step 2).
"""

from __future__ import annotations

import copy
import json
import random
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHECK = HERE.parent
FORMAT = CHECK.parent / "Q-15-module-format"
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(FORMAT / "tool"))

import dump as DU                    # noqa: E402
import document as D                 # noqa: E402
import to_notation as N              # noqa: E402
from calculator import reader as R   # noqa: E402
from calculator.values import NotationError  # noqa: E402

SEED = 15
OUT = FORMAT / "out"


def docs_of(folder: Path) -> list[dict]:
    return [json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.json"))]


def name_of(doc: dict) -> str:
    return f"{doc['module'].replace('/', '.')}@{doc['version']}"


def state(doc: dict, form: str) -> None:
    doc["forms"].setdefault(form, "1")


# --- The faults of linking. Each takes the documents of a case and returns
# them spoiled, or None where the case has nothing to spoil this way.

def card_at(address: str) -> dict | None:
    """The card at a full address, from the documents of `out/`."""
    module, _, name = address.rpartition("/")
    for f in OUT.glob(f"*/{module.replace('/', '.')}@*.json"):
        card = json.loads(f.read_text(encoding="utf-8")).get("content", {}).get(name)
        if card is not None:
            return card
    return None


def ambiguous(docs, rng, written):
    """A name a module looks up in a module it uses is written in the module
    too: the same card, copied, so that the name keeps its letters (§2.4)."""
    hits = [(i, w, hit) for i, d in enumerate(docs) for w, hit in written.get(f"{d['module']}@{d['version']}", {}).items()
            if hit and "address" in hit and not hit["address"].startswith(d["module"] + "/") and "/" not in w
            and card_at(hit["address"]) is not None and w not in d.get("content", {})]
    if not hits:
        return None
    i, w, hit = rng.choice(hits)
    card = copy.deepcopy(card_at(hit["address"]))
    docs[i].setdefault("content", {})[w] = card
    state(docs[i], card["form"])
    if "formula" in card:
        state(docs[i], "formula")
    return docs


def letters(docs, rng, written):
    """A card's name breaks the letters of its kind (the standard, form/02
    §2.4, ADDRESS-2): a concept named in lowercase, or a property in capitals."""
    cards = [(d, n, c) for d in docs for n, c in d.get("content", {}).items()
             if c.get("form") in ("concept", "choice_list", "property", "computed", "helper", "constraint")]
    if not cards:
        return None
    d, n, c = rng.choice(cards)
    other = n.lower() if n[0].isupper() else n[0].upper() + n[1:].replace("_", "")
    if other in d["content"]:
        return None
    d["content"][other] = d["content"].pop(n)
    return docs


def not_used(docs, rng, written):
    """A module no longer uses one of the modules it uses."""
    users = [d for d in docs if d.get("uses")]
    if not users:
        return None
    d = rng.choice(users)
    del d["uses"][rng.choice(sorted(d["uses"]))]
    if not d["uses"]:
        del d["uses"]
    return docs


def other_version(docs, rng, written):
    """A module uses a version of another that is not there."""
    users = [d for d in docs if d.get("uses")]
    if not users:
        return None
    d = rng.choice(users)
    d["uses"][rng.choice(sorted(d["uses"]))] = "v9"
    return docs


def parent_loop(docs, rng, written):
    """Two concepts of one module are each other's parent."""
    pairs = [(d, n, c["parent"]) for d in docs for n, c in d.get("content", {}).items()
             if c.get("form") == "concept" and c.get("parent") in d.get("content", {})
             and d["content"][c["parent"]].get("form") == "concept"]
    if not pairs:
        return None
    d, child, parent = rng.choice(pairs)
    d["content"][parent]["parent"] = child
    return docs


def no_parent(docs, rng, written):
    """A concept's parent is not anywhere."""
    concepts = [c for d in docs for c in d.get("content", {}).values() if c.get("form") == "concept"]
    if not concepts:
        return None
    rng.choice(concepts)["parent"] = "Nowhere"
    return docs


def closed_open(docs, rng, written):
    """An open computed property is no longer open; contributions go to it."""
    found = [c for d in docs for c in d.get("content", {}).values() if c.get("form") == "computed" and c.get("open")]
    if not found:
        return None
    rng.choice(found)["open"] = False
    return docs


def list_closed(docs, rng, written):
    """A choice list another module adds to becomes closed."""
    lists = [c for d in docs for c in d.get("content", {}).values()
             if c.get("form") == "choice_list" and c.get("kind", "closed") != "closed"]
    if not lists:
        return None
    rng.choice(lists)["kind"] = "closed"
    return docs


def written_twice(docs, rng, written):
    """One module, one version, written twice in the pool."""
    docs.append(copy.deepcopy(rng.choice(docs)))
    return docs


def card_lost(docs, rng, written):
    """A card another card or module needs is taken away."""
    hits = [(d, w) for d in docs for k, names in written.items() for w, hit in names.items()
            if hit and "address" in hit and hit["address"] == f"{d['module']}/{w}" and w in d.get("content", {})]
    if not hits:
        return None
    d, w = rng.choice(hits)
    del d["content"][w]
    if not d["content"]:
        del d["content"]
    return docs


def not_required(docs, rng, written):
    """A property no longer required where a concept is said to need it."""
    found = [(a, p) for d in docs for a in d.get("applies_to", {}).values() for p, x in a.items() if x.get("required")]
    if not found:
        return None
    a, p = rng.choice(found)
    a[p] = {}
    return docs


FAULTS = [ambiguous, not_used, other_version, parent_loop, no_parent, closed_open, list_closed,
          written_twice, card_lost, not_required, letters]


def reference_dumps(folder: Path, library: list) -> list[tuple[str, dict]]:
    """The dumps of the modules of one spoiled case, by the reference."""
    docs = docs_of(folder)
    try:
        own = [m for d in docs for m in R.read(N.module(d), markdown=False)]
    except NotationError as error:  # the pool cannot be read: every set refused
        return [(name_of(d), {"verdict": "refused", "set_of": f"{d['module']}@{d['version']}", "reason": str(error)})
                for d in docs]
    return [(f"{m.address.replace('/', '.')}@{m.version}", d) for m, d in DU.dump_pool(own, library)]


def main() -> int:
    rng = random.Random(SEED)
    links = CHECK / "links" / "cases"
    expected = CHECK / "expected"
    written_to = CHECK / "links" / "expected"
    library = [m for p in DU.LIBRARY for m in R.read(p.read_text(encoding="utf-8"), markdown=True)]
    cases = sorted(p for p in OUT.iterdir() if p.is_dir())
    links.mkdir(parents=True, exist_ok=True)
    for p in cases:
        if not p.name[0].isdigit() and any(p.glob("*.json")):
            shutil.copytree(p, links / p.name, dirs_exist_ok=True)
    made = refused = skipped = 0
    n = 0
    for case in cases:
        if not case.name[0].isdigit():
            continue
        written = {}
        for f in (expected / case.name).glob("*.json"):
            d = json.loads(f.read_text(encoding="utf-8"))
            written.update(d.get("names", {}))
        for fault in FAULTS:
            docs = fault(copy.deepcopy(docs_of(case)), rng, written)
            if docs is None:
                continue
            if any(D.check(d) for d in docs):
                skipped += 1
                continue
            n += 1
            name = f"9{n:03d}-{fault.__name__.replace('_', '-')}"
            folder = links / name
            folder.mkdir(exist_ok=True)
            for k, d in enumerate(docs):
                suffix = "" if k < len(docs) - 1 or fault is not written_twice else "-again"
                (folder / f"{name_of(d)}{suffix}.json").write_text(
                    json.dumps(d, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            out = written_to / name
            out.mkdir(parents=True, exist_ok=True)
            for file, dumped in reference_dumps(folder, library):
                refused += dumped["verdict"] == "refused"
                (out / f"{file}.json").write_text(DU.canonical(dumped) + "\n", encoding="utf-8")
            made += 1
    print(f"{made} spoiled cases written ({skipped} left out: not well formed); {refused} sets refused by the reference")
    return 0


if __name__ == "__main__":
    sys.exit(main())
