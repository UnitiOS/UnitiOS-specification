"""The neutral dump of a compiled model, built from the standard's reference
calculator — the reference side of the check Q-15-compiler, part A.

    python -I -X utf8 tool/dump.py [folder]

For every module of the standard's conformance cases and content, the module
set it is compiled in — the module and every module it uses (form/08 §2.2) —
is written as one plain document: `<folder>/<case>/<module>@<version>.json`.
The compiler in Rust writes the same document from the JSON module text, and
the two are compared byte for byte.

The pool of modules read together is the one of the module format's proofs:
one file of the conformance cases with all the content files.

What the dump holds — the meaning, never the way of writing:
  - verdict      "accepted", or "refused" when the set cannot be built
  - modules      the full names in the set
  - items        every card, its references resolved to full addresses
  - names        every name written in a module, as the module looks it up
  - applies_to   per concept, the properties that apply in this set
  - choices      per choice list, its choices in this set
  - ancestors    per concept, the concept and its parents
  - contributions  per open computed property, the contributions in this set
  - depends      per rule, the properties and rules its formula can read
Examples are counted only: their results are compared in step 4.
"""

from __future__ import annotations

import datetime as dt
import json
import sys
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
STANDARD = HERE.parents[3] / "uniti-standard"
sys.path.insert(0, str(STANDARD / "reference"))

from calculator import reader as R                  # noqa: E402
from calculator.module_set import ModuleSet         # noqa: E402
from calculator.values import NotationError, Number, Text  # noqa: E402

LIBRARY = sorted((STANDARD / "content").rglob("*.md"))
FILES = sorted((STANDARD / "conformance").glob("[0-9]*.md")) + LIBRARY

BINARY = {"+": "add", "−": "subtract", "×": "multiply", "÷": "divide", "=": "equal",
          "≠": "not_equal", "<": "less", "≤": "at_most", ">": "greater", "≥": "at_least",
          "in": "in", "and": "and", "or": "or"}


# --- Values at the level of meaning -----------------------------------------

def fraction(x: Fraction) -> str:
    return f"{x.numerator}/{x.denominator}"


def powers(unit) -> dict:
    return {code: str(p) for code, p in unit.parts if p != 0}


def value(x) -> dict:
    if isinstance(x, Number):
        result = {"number": fraction(Fraction(x.value))}
        p = powers(x.unit)
        if p:
            result["unit"] = p
        return result
    if isinstance(x, Text):
        return {"text": x.content, "lang": x.language} if x.language else {"text": x.content}
    if isinstance(x, bool):
        return {"yes_no": x}
    if isinstance(x, dt.datetime):
        return {"instant": x.isoformat()}
    if isinstance(x, dt.date):
        return {"date": x.isoformat()}
    raise NotationError(f"a fixed value of an unknown kind: {x!r}")


def tree(n) -> dict:
    if isinstance(n, R.Fixed):
        return {"op": "value", "value": value(n.value)}
    if isinstance(n, R.Name):
        return {"op": "name", "name": n.name}
    if isinstance(n, R.Special):
        return {"op": n.keyword}
    if isinstance(n, R.Dot):
        result = {"op": "get", "from": tree(n.base), "name": n.name}
        if n.arguments is not None:
            result["args"] = [tree(a) for a in n.arguments]
        return result
    if isinstance(n, R.Call):
        result = {"op": "call", "name": n.name, "args": [argument(a) for a in n.positional]}
        if n.named:
            result["named"] = {k: argument(v) for k, v in n.named}
        return result
    if isinstance(n, R.HelperCall):
        return {"op": "helper", "name": n.name, "args": [tree(a) for a in n.arguments]}
    if isinstance(n, R.Unary):
        return {"op": {"−": "negate", "not": "not"}[n.op], "x": tree(n.x)}
    if isinstance(n, R.Binary):
        return {"op": BINARY[n.op], "a": tree(n.a), "b": tree(n.b)}
    if isinstance(n, R.Conditional):
        return {"op": "if", "condition": tree(n.condition), "then": tree(n.then), "else": tree(n.otherwise)}
    if isinstance(n, R.WithRecord):
        return {"op": "with", "record": tree(n.record), "name": n.name, "value": tree(n.value)}
    if isinstance(n, R.Let):
        return {"op": "let", "name": n.name, "value": tree(n.value), "body": tree(n.body)}
    if isinstance(n, R.RecordLiteral):
        return {"op": "record", "parts": [{"name": k, "value": tree(v)} for k, v in n.parts]}
    if isinstance(n, R.CollectionLiteral):
        return {"op": "list", "members": [tree(m) for m in n.members]}
    raise NotationError(f"a node of an unknown kind: {n!r}")


def argument(a) -> dict:
    if isinstance(a, R.Binder):
        return {"bind": list(a.names), "body": tree(a.body)}
    if isinstance(a, R.UnitLiteral):
        return {"unit": powers(a.unit)}
    return tree(a)


def written_names(n, out: set) -> None:
    """Every name a formula looks up: after a dot, of a helper, or alone."""
    if isinstance(n, dict):
        if n.get("op") in ("get", "helper", "name"):
            out.add(n["name"])
        for v in n.values():
            written_names(v, out)
    elif isinstance(n, list):
        for v in n:
            written_names(v, out)


def uses_contributions(n) -> bool:
    if isinstance(n, dict):
        return n.get("op") == "contributions" or any(uses_contributions(v) for v in n.values())
    if isinstance(n, list):
        return any(uses_contributions(v) for v in n)
    return False


# --- The linker, as the reference looks things up ----------------------------

KIND = {R.Concept: "concept", R.Property: "property", R.ChoiceList: "choice_list",
        R.ChoiceItem: "choice", R.Example: "example"}


def kind_of(entry) -> str:
    return entry.kind if isinstance(entry, R.Rule) else KIND[type(entry)]


class Linker:
    def __init__(self, ms: ModuleSet, installed: list):
        self.ms = ms
        self.installed = installed

    def find(self, m, writing: str, kinds) -> str:
        return self.ms.find(m, writing, kinds).address

    def value_type(self, m, t: R.ValueType) -> dict:
        result = {"type": t.type_name}
        if t.to is not None:
            kinds = (R.ChoiceList,) if t.type_name == "choice" else (R.Concept,)
            result["to"] = self.find(m, t.to, kinds)
        if t.quantity:
            result["quantity"] = {k: str(p) for k, p in sorted(t.quantity.items()) if p != 0}
        if t.direction is not None:
            result["direction"] = t.direction
        if t.many:
            result["many"] = True
        return result

    def destination(self, s: R.Rule):
        """CALC-32 and the owner of the destination, as the evaluator checks them."""
        concept = self.ms.find(s.module, s.to[0], (R.Concept,))
        destination = self.ms.find(s.module, s.to[1], (R.Rule,))
        if destination.kind != "computed" or not destination.is_open:
            raise NotationError(f"{s.address} contributes to {destination.address}, not an open computed property")
        if self.ms.find(destination.module, destination.concept, (R.Concept,)) is not concept:
            raise NotationError(f"{s.address}: {destination.name} does not belong to {concept.name}")
        return concept, destination

    def item(self, m, e) -> dict:
        result = {"kind": kind_of(e)}
        texts = {}
        for keyword, text in e.card:
            word, _, language = keyword.partition(".")
            if word in ("label", "definition", "message"):
                texts.setdefault(word, {})[language] = text
            elif word in ("includes", "excludes", "note"):
                texts.setdefault(word, {}).setdefault(language, []).append(text)
        result.update(texts)
        if e.bridges:
            result["bridges"] = sorted([relation, target] for relation, target in e.bridges)
        if isinstance(e, R.Concept):
            if e.parent is not None:
                result["parent"] = self.find(m, e.parent, (R.Concept,))
        elif isinstance(e, R.Property):
            result["type"] = self.value_type(m, e.value_type)
            if e.personal is not None:
                result["personal"] = e.personal
        elif isinstance(e, R.ChoiceList):
            result["list_kind"] = "code" if e.code else "open" if e.is_open else "closed"
            result["own_choices"] = list(e.choices)
        elif isinstance(e, R.ChoiceItem):
            result["list"] = self.ms.choice_list_of(e).address
        elif isinstance(e, R.Rule):
            result["formula"] = tree(e.expression)
            if e.concept is not None:
                result["concept"] = self.find(m, e.concept, (R.Concept,))
            if e.parameters:
                result["parameters"] = list(e.parameters)
            if e.result is not None:
                result["result"] = self.value_type(m, e.result)
            if e.is_open is not None:
                result["open"] = e.is_open
            if e.to is not None:
                concept, destination = self.destination(e)
                result["to"] = {"concept": concept.address, "property": destination.address}
            if e.messages:
                result["message"] = dict(sorted(e.messages.items()))
        return result

    def lookup(self, m, writing: str):
        try:
            entry = self.ms.find_optional(m, writing)
        except NotationError as error:
            text = str(error)
            return {"error": "ambiguous" if "NOTATION-9" in text else "not_used"}
        if entry is None:
            return None
        return {"address": entry.address, "kind": kind_of(entry)}

    def dump(self, top) -> dict:
        items, names, depends = {}, {}, {}
        for m in self.installed:
            written = set()
            for e in m.content.values():
                if isinstance(e, R.Example):
                    continue
                items[e.address] = self.item(m, e)
                if "formula" in items[e.address]:
                    written_names(items[e.address]["formula"], written)
            for a in m.applies_to:
                written.add(a.concept)
                written.update(name for name, _ in a.properties)
            names[m.full_name] = {w: self.lookup(m, w) for w in sorted(written)}
            for e in m.content.values():
                if isinstance(e, R.Rule):
                    reads = set()
                    found = set()
                    written_names(items[e.address]["formula"], found)
                    for w in found:
                        hit = names[m.full_name].get(w)
                        if hit and "address" in hit and hit["kind"] in ("property", "computed", "helper"):
                            reads.add(hit["address"])
                    if uses_contributions(items[e.address]["formula"]):
                        reads.add("contributions")
                    depends[e.address] = sorted(reads)

        applies: dict = {}
        for m in self.installed:
            for a in m.applies_to:
                concept = self.find(m, a.concept, (R.Concept,))
                for name, required in a.properties:
                    target = self.find(m, name, (R.Property, R.Rule))
                    entry = applies.setdefault(concept, {}).setdefault(target, {"from": [], "required": False})
                    entry["from"].append(m.full_name)
                    entry["required"] = entry["required"] or required
        for c in applies.values():
            for e in c.values():
                e["from"].sort()

        choices = {}
        for m in self.installed:
            for e in m.content.values():
                if isinstance(e, R.ChoiceList):
                    choices.setdefault(e.address, [])
                    for c in e.choices:
                        choices[e.address].append(f"{m.address}/{c}")
        for m in self.installed:
            for e in m.content.values():
                if isinstance(e, R.ChoiceItem):
                    address = self.ms.choice_list_of(e).address
                    if e.address not in choices.setdefault(address, []):
                        choices[address].append(e.address)
        choices = {k: sorted(v) for k, v in choices.items()}

        ancestors = {}
        for m in self.installed:
            for e in m.content.values():
                if isinstance(e, R.Concept):
                    ancestors[e.address] = self.ms.ancestors(e.address, self.installed)

        contributions = {}
        for m in self.installed:
            for e in m.content.values():
                if isinstance(e, R.Rule) and e.kind == "computed" and e.is_open:
                    contributions.setdefault(e.address, [])
        for m in self.installed:
            for e in m.content.values():
                if isinstance(e, R.Rule) and e.kind == "contribution":
                    _, destination = self.destination(e)
                    contributions.setdefault(destination.address, []).append(e.address)
        contributions = {k: sorted(v) for k, v in contributions.items()}

        return {
            "verdict": "accepted",
            "set_of": top.full_name,
            "modules": sorted(x.full_name for x in self.installed),
            "items": dict(sorted(items.items())),
            "names": dict(sorted(names.items())),
            "applies_to": {k: dict(sorted(v.items())) for k, v in sorted(applies.items())},
            "choices": dict(sorted(choices.items())),
            "ancestors": dict(sorted(ancestors.items())),
            "contributions": dict(sorted(contributions.items())),
            "depends": dict(sorted(depends.items())),
            "examples": sum(1 for x in self.installed for e in x.content.values() if isinstance(e, R.Example)),
        }


def dump_set(ms: ModuleSet, top) -> dict:
    try:
        installed = ms.installed_modules(top)
        return Linker(ms, installed).dump(top)
    except NotationError as error:
        return {"verdict": "refused", "set_of": top.full_name, "reason": str(error)}


def dump_pool(own: list, other: list):
    """The dump of the set of every module of `own`, read together with
    `other`. A pool that cannot be built refuses every set (ModuleSet)."""
    try:
        ms = ModuleSet(own + other)
    except NotationError as error:
        return [(m, {"verdict": "refused", "set_of": m.full_name, "reason": str(error)}) for m in own]
    return [(m, dump_set(ms, m)) for m in own]


def canonical(x) -> str:
    return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def main() -> int:
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent / "expected"
    read = {f: R.read(f.read_text(encoding="utf-8"), markdown=True) for f in FILES}
    count = refused = 0
    for f in FILES:
        own = read[f]
        other = [m for p in LIBRARY if p != f for m in read[p]]
        case = f.stem
        out = folder / case
        out.mkdir(parents=True, exist_ok=True)
        for m, d in dump_pool(own, other):
            refused += d["verdict"] == "refused"
            (out / f"{m.address.replace('/', '.')}@{m.version}.json").write_text(canonical(d) + "\n", encoding="utf-8")
            count += 1
    print(f"{count} module sets dumped, {refused} refused, in {folder}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
