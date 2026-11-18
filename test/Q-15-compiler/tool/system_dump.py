"""The neutral dump of the module sets of the system's forms: the reference
side of part D of the check Q-15-compiler.

    python -I -X utf8 tool/system_dump.py

The sample documents of the module format (`samples/<group>/`) are copied to
`system/cases/8<n>-<group>/`, with the content library beside them, for the
compiler to read; and, spoiled on purpose in the names their system cards
refer to (`SPOILS`, every document still well formed), to
`system/cases/7<n>-<spoil>/`. For every module of every group, the dump of its set goes to
`system/expected/<case>/`:

  - the standard's part, from the reference calculator, with the extensions of
    the rule language installed (`extensions.install`, step 2): the document
    with its system cards and its examples left out, written in the standard's
    notation and read back, as the tools of step 2 read it;
  - `examples`, counted in the documents;
  - `system`: for every card of a system form in the set, and every property
    with the mark for settings and every ordered choice list, each name it
    refers to, resolved:
      a concept, property, setting, or choice  looked up in the set, from the
                                              card's module, as a formula looks
                                              a name up (form/08 §2.4)
      a kind of action, mapping, workflow     a card of the card's own module,
                                              by its name, as the tools of
                                              step 2 find it
      a name in a formula                     looked up in the set
    A name is looked up among the cards of the system's forms too: format.md,
    "Reading the action", has a kind of action named in a formula as a choice
    is, `this_action.kind = approve_order`, and "the compiler looks the name
    up". The stand-in of step 2 finds it at evaluation, in a side table of all
    the kinds read; here it is looked up as every name is (`SystemLinker`).
    Which parts are names is read from ../Q-15-module-format/format.md; the
    compiler holds the same list, written apart (`compiler/src/system.rs`).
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

import document as D                 # noqa: E402
import dump as DU                    # noqa: E402
import extensions as X               # noqa: E402
import to_notation as N              # noqa: E402
from calculator import reader as R   # noqa: E402
from calculator.module_set import ModuleSet  # noqa: E402
from calculator.values import NotationError  # noqa: E402

STANDARD = {"concept", "property", "choice_list", "choice", "computed", "helper", "constraint", "contribution"}
SYSTEM = {"action_kind", "reaction", "outgoing_mapping", "incoming_mapping", "read_rule", "agent_workflow"}


def standard_part(doc: dict) -> dict:
    """The document as the standard's notation can write it."""
    d = copy.deepcopy(doc)
    for name, c in list(d.get("content", {}).items()):
        if c["form"] not in STANDARD:
            del d["content"][name]
            continue
        for part in ("setting", "default", "ordered"):
            c.pop(part, None)
    return d


# --- Which parts are names: the list of format.md, by form -------------------

def refs(form: str, c: dict) -> list[tuple[str, str, str]]:
    """(path, how, name): how is "set", "local", or "formula"."""
    out = []

    def at(path, how, x):
        if isinstance(x, str):
            out.append((path, how, x))

    def formula(path, x):
        names = set()
        DU.written_names(x, names)
        for n in sorted(names):
            out.append((f"{path}#{n}", "formula", n))

    if form == "property":
        if isinstance(c.get("default"), dict):
            at("default.choice", "set", c["default"].get("choice"))
    elif form == "action_kind":
        for e, x in c.get("entities", {}).items():
            at(f"entities.{e}.concept", "set", x.get("concept"))
        for g, x in c.get("given", {}).items():
            at(f"given.{g}.property", "set", x.get("property"))
        for e, props in c.get("fixed", {}).items():
            for p, x in props.items():
                at(f"fixed.{e}.{p}", "set", p)
                v = x.get("value")
                if isinstance(v, dict):
                    at(f"fixed.{e}.{p}.value.choice", "set", v.get("choice"))
    elif form == "reaction":
        at("concept", "set", c.get("concept"))
        if "condition" in c:
            formula("condition", c["condition"])
        q = c.get("consequence", {})
        for part in ("action_kind", "mapping", "workflow"):
            at(f"consequence.{part}", "local", q.get(part))
        for part in ("entities", "given"):
            for k, x in q.get(part, {}).items():
                formula(f"consequence.{part}.{k}", x)
        if "gather" in c:
            formula("gather.key", c["gather"].get("key"))
    elif form == "outgoing_mapping":
        at("concept", "set", c.get("concept"))
        for part in ("recipient", "system", "address"):
            at(f"destination.{part}", "set", c.get("destination", {}).get(part))

        def fields(path, fs):
            for k, x in fs.items():
                at(f"{path}.{k}.property", "set", x.get("property"))
                at(f"{path}.{k}.each", "set", x.get("each"))
                if isinstance(x.get("fields"), dict):
                    fields(f"{path}.{k}.fields", x["fields"])

        fields("fields", c.get("fields", {}))
        at("answer", "local", c.get("answer"))
    elif form == "incoming_mapping":
        at("sender", "set", c.get("sender"))
        at("action_kind", "local", c.get("action_kind"))
        for e, x in c.get("entities", {}).items():
            for part in ("find", "find_or_create"):
                at(f"entities.{e}.{part}", "set", x.get(part))
        for g, x in c.get("given", {}).items():
            at(f"given.{g}.find", "set", x.get("find"))
            at(f"given.{g}.otherwise", "set", x.get("otherwise"))
            for i, row in enumerate(x.get("codes", [])):
                at(f"given.{g}.codes[{i}].choice", "set", row.get("choice"))
            if isinstance(x.get("value"), dict):
                at(f"given.{g}.value.choice", "set", x["value"].get("choice"))
    elif form == "read_rule":
        a = c.get("applies_to", {})
        at("applies_to.concept", "set", a.get("concept"))
        for i, p in enumerate(a.get("properties", [])):
            at(f"applies_to.properties[{i}]", "set", p)
        if "condition" in c:
            formula("condition", c["condition"])
    elif form == "agent_workflow":
        for k, x in c.get("may_see", {}).items():
            a = x.get("applies_to", {})
            at(f"may_see.{k}.applies_to.concept", "set", a.get("concept"))
            for i, p in enumerate(a.get("properties", [])):
                at(f"may_see.{k}.applies_to.properties[{i}]", "set", p)
            if "condition" in x:
                formula(f"may_see.{k}.condition", x["condition"])
        for k, x in c.get("may_do", {}).items():
            at(f"may_do.{k}", "local", k)
            for i, s in enumerate(x.get("settings", [])):
                at(f"may_do.{k}.settings[{i}]", "set", s)
        lim = c.get("limits", {})
        for k, x in lim.get("value_of", {}).items():
            at(f"limits.value_of.{k}", "local", k)
            at(f"limits.value_of.{k}.property", "set", x.get("property"))
        for part in ("value_per_action", "total_per_task", "actions_per_task", "task_life"):
            at(f"limits.{part}", "set", lim.get(part))
        at("limits.actions_per_period.limit", "set", lim.get("actions_per_period", {}).get("limit"))
        for k, x in lim.get("only_for", {}).items():
            at(f"limits.only_for.{k}", "local", k)
            for e, s in x.items():
                at(f"limits.only_for.{k}.{e}", "set", s)
        at("responsible", "set", c.get("responsible"))
        at("summary", "local", c.get("summary"))
    return out


class SystemLinker(DU.Linker):
    """The reference's lookup (form/08 §2.4, NOTATION-9, CALC-17), with the
    cards of the system's forms of each module beside its content."""

    def __init__(self, ms, installed, docs: dict):
        super().__init__(ms, installed)
        self.docs = docs

    def system_names(self, x) -> dict:
        return {n: c["form"] for n, c in self.docs[x.full_name].get("content", {}).items() if c["form"] in SYSTEM}

    def lookup(self, m, writing: str):
        try:
            scope = [m] + self.ms.used_modules(m)
        except NotationError:
            return {"error": "not_used"}
        if "/" in writing:
            address, _, name = writing.rpartition("/")
            for x in scope:
                if x.address == address:
                    if name in x.content:
                        return {"address": x.content[name].address, "kind": DU.kind_of(x.content[name])}
                    form = self.system_names(x).get(name)
                    return {"address": f"{x.address}/{name}", "kind": form} if form else None
            return {"error": "not_used"}
        found = [{"address": x.content[writing].address, "kind": DU.kind_of(x.content[writing])}
                 for x in scope if writing in x.content]
        found += [{"address": f"{x.address}/{writing}", "kind": self.system_names(x)[writing]}
                  for x in scope if writing in self.system_names(x)]
        if len(found) > 1:
            return {"error": "ambiguous"}
        return found[0] if found else None


def system_part(linker: DU.Linker, docs: dict) -> dict:
    result = {}
    for m in linker.installed:
        doc = docs[m.full_name]
        for name, c in doc.get("content", {}).items():
            form = c["form"]
            marked = (form == "property" and ("setting" in c or "default" in c)) or (form == "choice_list" and "ordered" in c)
            if form not in SYSTEM and not marked:
                continue
            entry = {"form": form}
            if form == "property":
                entry["setting"] = bool(c.get("setting"))
            if form == "choice_list":
                entry["ordered"] = True
            found = {}
            for path, how, n in refs(form, c):
                if how == "local":
                    card = doc.get("content", {}).get(n)
                    found[path] = {"local": card["form"]} if card is not None else None
                else:
                    found[path] = linker.lookup(m, n)
            entry["refs"] = found
            result[f"{m.address}/{name}"] = entry
    return result


def dump_case(name: str, docs: dict, library: list, library_docs: dict, root: Path) -> tuple[int, int, int]:
    """Writes the documents of one case to `cases/<name>`, and the dump of
    the set of each of its modules to `expected/<name>`."""
    (root / "cases" / name).mkdir(parents=True, exist_ok=True)
    for key, d in docs.items():
        (root / "cases" / name / f"{d['module'].replace('/', '.')}@{d['version']}.json").write_text(
            json.dumps(d, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    out = root / "expected" / name
    out.mkdir(parents=True, exist_ok=True)
    all_docs = {**library_docs, **docs}
    count = refused = cards = 0
    try:
        own = [m for d in docs.values() for m in R.read(N.module(standard_part(d)), markdown=False)]
        ms = ModuleSet(own + library)
    except NotationError as error:  # the pool cannot be built: every set refused
        for d in docs.values():
            dumped = {"verdict": "refused", "set_of": f"{d['module']}@{d['version']}", "reason": str(error)}
            (out / f"{d['module'].replace('/', '.')}@{d['version']}.json").write_text(DU.canonical(dumped) + "\n", encoding="utf-8")
        return len(docs), len(docs), 0
    for m in own:
        try:
            linker = SystemLinker(ms, ms.installed_modules(m), all_docs)
            d = linker.dump(m)
            d["examples"] = sum(1 for x in linker.installed for c in all_docs[x.full_name].get("content", {}).values()
                                if c["form"] == "example")
            s = system_part(linker, all_docs)
            if s:
                d["system"] = s
                cards += len(s)
        except NotationError as error:
            d = {"verdict": "refused", "set_of": m.full_name, "reason": str(error)}
            refused += 1
        (out / f"{m.address.replace('/', '.')}@{m.version}.json").write_text(DU.canonical(d) + "\n", encoding="utf-8")
        count += 1
    return count, refused, cards


# --- Spoiled on purpose: the names of the system's cards ---------------------

def referred(docs: dict, how: str):
    """(document key, card name, path, name) of every reference of a system card."""
    for key, d in docs.items():
        for card, c in d.get("content", {}).items():
            form = c["form"]
            if form in SYSTEM or (form == "property" and "default" in c):
                for path, h, n in refs(form, c):
                    if h == how:
                        yield key, card, path, n


def lost_local(docs, rng):
    """The kind of action, mapping, or workflow a card names is taken away."""
    hits = [(k, n) for k, card, path, n in referred(docs, "local") if n in docs[k]["content"] and n != card]
    if not hits:
        return None
    k, n = rng.choice(hits)
    del docs[k]["content"][n]
    return docs


def lost_name(docs, rng):
    """A concept, property, setting, or choice a system card names is taken away."""
    hits = [(k2, n) for _, _, _, n in referred(docs, "set") for k2, d in docs.items() if n in d.get("content", {})]
    if not hits:
        return None
    k, n = rng.choice(sorted(set(hits)))
    del docs[k]["content"][n]
    return docs


def twice_in_set(docs, rng):
    """A name a system card looks up in a module it uses is written in the card's module too."""
    hits = [(k, n, k2) for k, _, _, n in referred(docs, "set") for k2, d in docs.items()
            if k2 != k and n in d.get("content", {}) and n not in docs[k].get("content", {})
            and any(f"{d['module']}@{d['version']}" == f"{a}@{v}" for a, v in docs[k].get("uses", {}).items())]
    if not hits:
        return None
    k, n, k2 = rng.choice(sorted(hits))
    card = copy.deepcopy(docs[k2]["content"][n])
    docs[k]["content"][n] = card
    docs[k]["forms"].setdefault(card["form"], "1")
    if "formula" in card:
        docs[k]["forms"].setdefault("formula", "1")
    return docs


SPOILS = [lost_local, lost_name, twice_in_set]
ROUNDS = 4


def main() -> int:
    X.install()
    root = CHECK / "system"
    cases, expected = root / "cases", root / "expected"
    groups = sorted({p.parent for p in (FORMAT / "samples").rglob("*.json")})
    library_docs = {}
    for p in sorted((FORMAT / "out").iterdir()):
        if p.is_dir() and not p.name[0].isdigit() and any(p.glob("*.json")):
            shutil.copytree(p, cases / p.name, dirs_exist_ok=True)
            for f in p.glob("*.json"):
                d = json.loads(f.read_text(encoding="utf-8"))
                library_docs[f"{d['module']}@{d['version']}"] = d
    library = [m for p in DU.LIBRARY for m in R.read(p.read_text(encoding="utf-8"), markdown=True)]
    count = refused = cards = 0
    rng = random.Random(15)
    n = 0
    for k, g in enumerate(groups):
        name = f"8{k}-{'paper' if g.name == 'samples' else g.name}"
        docs = {}
        for f in sorted(g.glob("*.json")):
            d = json.loads(f.read_text(encoding="utf-8"))
            docs[f"{d['module']}@{d['version']}"] = d
        c, r, s = dump_case(name, docs, library, library_docs, root)
        count, refused, cards = count + c, refused + r, cards + s
        for spoil in SPOILS:
            for _ in range(ROUNDS):
                spoiled = spoil(copy.deepcopy(docs), rng)
                if spoiled is None or any(D.check(d) for d in spoiled.values()):
                    continue
                n += 1
                c, r, s = dump_case(f"7{n:03d}-{spoil.__name__.replace('_', '-')}", spoiled, library, library_docs, root)
                count, refused, cards = count + c, refused + r, cards + s
    print(f"{count} module sets of the system's samples dumped, {refused} refused; {cards} system cards resolved")
    return 0


if __name__ == "__main__":
    sys.exit(main())
