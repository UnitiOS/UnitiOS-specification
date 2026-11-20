"""The proofs of the check Q-15-module-format, for the system's own forms.

    python -I -X utf8 tool/system_forms.py

The system's forms have no notation in the standard, so there is no "there and
back". What is proved here:

  S1. well formed      every sample document passes the check of its form
  S2. one writing      another order of keys and other spacing: the same
                       fingerprint
  S3. the examples     every example of the kind `call`: the facts worked out
                       from the declaration, the call, and the starting facts
                       are exactly the facts the example states
  S4. the judge        a fault planted in a declaration makes an example fail
  S5. does not fit     a call that does not fit its declaration, or the state
                       it meets, is refused
  S6. not well formed  a document of the new forms that is not well formed is
                       refused
  S7. no silent loss   the way back to the standard's notation refuses these
                       documents instead of dropping what it cannot write
  S8. the standard     where a document declares its concepts and properties,
                       every call is written as the action it becomes — each
                       fact with its kind and its target — and the standard's
                       reference calculator accepts it, answers the questions
                       asked after it, or rejects it by the rule the example
                       names
  S9. S8 can fail      with "in force" read wrongly on purpose, or with
                       another rule named, the reference calculator objects

`expand` below is a stand-in for the part of the system that turns a call into
facts, which is not designed yet: the outside door, or the write gate. It
follows the rule of `format.md` — by mode, and by the number of values of the
property — and reads the value in force from the starting facts of the
example, by the standard's steps (`form/01` §2.5). An example whose result is
a rejection by a constraint cannot be run here: it needs the evaluator
(step 3).
"""

from __future__ import annotations

import collections
import copy
import datetime
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import from_notation as F     # noqa: E402
import to_notation as N       # noqa: E402
from calculator.examples import run_all              # noqa: E402
from calculator.module_set import ModuleSet           # noqa: E402

SAMPLES = sorted((HERE.parent / "samples" / "system").glob("*.json"))


# --- What is known before the call -----------------------------------------

def instant(text: str, offset: str) -> datetime.datetime:
    """A date is the start of its day in the zone of the example."""
    if "T" not in text:
        text += "T00:00:00" + offset
    return datetime.datetime.fromisoformat(text)


class State:
    """The starting facts of an example, and what the document says of its
    properties and concepts. Reads "in force" by the standard's steps
    (`form/01` §2.5), as known when the call is recorded."""

    def __init__(self, doc: dict, example: dict):
        self.rows = example.get("facts", {}).get("rows", [])
        self.offset = example.get("zone", "+00:00")
        content = doc.get("content", {})
        self.many = {name for name, c in content.items()
                     if c["form"] == "property" and c.get("type", {}).get("many")}
        self.parent = {name: c.get("parent") for name, c in content.items() if c["form"] == "concept"}
        self.by_label = {r["label"]: r for r in self.rows}

    def below(self, concept: str, ancestor: str) -> bool:
        seen = set()
        while concept is not None and concept not in seen:
            if concept == ancestor:
                return True
            seen.add(concept)
            concept = self.parent.get(concept)
        return False

    def _root(self, r: dict) -> dict:
        """A correction takes the place of its target completely."""
        while r.get("kind") == "correction" and r.get("target") in self.by_label:
            r = self.by_label[r["target"]]
        return r

    def _stands_for(self, r: dict) -> set[str]:
        labels = {r["label"]}
        while r.get("kind") == "correction" and r.get("target") in self.by_label:
            r = self.by_label[r["target"]]
            labels.add(r["label"])
        return labels

    def in_force(self, entity: str, property_name: str, T: str) -> list[dict]:
        facts = [r for r in self.rows if r["entity"] == entity and r["property"] == property_name]
        gone = {r.get("target") for r in facts if r.get("kind") in ("correction", "retraction")}
        left = [r for r in facts if r["label"] not in gone and r.get("kind") not in ("retraction", "redaction")]
        at = [r for r in left if instant(r["valid"], self.offset) <= instant(T, self.offset)]
        if property_name not in self.many and property_name != "type":
            if not at:
                return []
            last = max(enumerate(at), key=lambda x: (instant(x[1]["valid"], self.offset), x[0]))[1]
            return [] if self._root(last).get("kind") == "ending" else [last]
        hit = {self._root(r)["target"] for r in at if self._root(r).get("kind") in ("replacement", "ending")}
        return [r for r in at if "value" in r and not (self._stands_for(r) & hit)]


# --- A call -> the facts recorded -----------------------------------------

MARK = {"ending": "ended", "correction": "corrected", "retraction": "retracted"}


def expand(kind: dict, call: dict, state: State) -> tuple[list[dict], list[dict], list[str]]:
    """The facts a call records — as the example states them, and as they
    are stored — and what is wrong with the call. A call with anything
    wrong does not fit its kind, or the state it meets."""
    wrong: list[str] = []
    declared = kind.get("entities", {})
    given = kind.get("given", {})
    called = call.get("entities", {})
    T = call.get("valid")
    if T is None:
        return [], [], ["the call has no valid time"]
    if kind.get("as_written"):
        return [], [], ["the facts of this kind are given as written; it is not called with parts"]
    if kind.get("reason_required") and not call.get("reason"):
        wrong.append("a reason is required")
    for name in called:
        if name not in declared:
            wrong.append(f"entity {name!r} is not of this kind of action")

    # Every instance, with the instance it belongs to.
    instances: dict[str, list[dict]] = {name: called.get(name, []) for name in declared}
    role_of: dict[str, str] = {}
    parent: dict[str, str | None] = {}
    for name, d in declared.items():
        if not d.get("repeats") and len(instances[name]) != 1:
            wrong.append(f"entity {name!r} is given {len(instances[name])} times, not once")
        for one in instances[name]:
            if one["id"] in role_of:
                wrong.append(f"id {one['id']!r} is used twice")
            role_of[one["id"]] = name
    for name, d in declared.items():
        outer = d.get("within")
        for one in instances[name]:
            parent[one["id"]] = None
            if outer is None or outer not in declared:
                if "within" in one:
                    wrong.append(f"{one['id']!r} names what it is within, and its kind names none")
            elif declared[outer].get("repeats"):
                if role_of.get(one.get("within")) != outer:
                    wrong.append(f"{one['id']!r} does not say which {outer} it is within")
                else:
                    parent[one["id"]] = one["within"]
            elif "within" in one:
                wrong.append(f"{one['id']!r} names what it is within, and there is only one {outer}")
            elif len(instances[outer]) == 1:
                parent[one["id"]] = instances[outer][0]["id"]

    def ancestors(i: str) -> list[str]:
        result = []
        while parent.get(i) is not None:
            i = parent[i]
            result.append(i)
        return result

    def related(i: str, other: str) -> list[str]:
        """The instances of `other` a fixed fact of instance `i` speaks of:
        the one above it, those below it, or the only one there is."""
        above = [a for a in ancestors(i) if role_of[a] == other]
        if above:
            return above
        below = [one["id"] for one in instances.get(other, []) if i in ancestors(one["id"])]
        if below or declared.get(other, {}).get("repeats"):
            return below
        return [one["id"] for one in instances.get(other, [])]

    stored: list[dict] = []
    taken = set(state.by_label)

    def store(entity, property_name, value=None, kind_of_fact=None, target=None):
        label = next(f"a{n}" for n in range(1, 10**6) if f"a{n}" not in taken)
        taken.add(label)
        fact = {"label": label, "entity": entity, "property": property_name}
        if value is not None:
            fact["value"] = value
        fact["valid"] = target["valid"] if kind_of_fact in ("correction", "retraction") else T
        if kind_of_fact is not None:
            fact.update(kind=kind_of_fact, target=target["label"])
        stored.append(fact)

    def same(a, b) -> bool:
        return D.canonical(a) == D.canonical(b)

    def record(entity, property_name, value, mode, what):
        """One part or fixed fact, by its mode and by the number of values of
        its property. `value`: a value, a list of values, or None."""
        listed = isinstance(value, list)
        current = state.in_force(entity, property_name, T)
        if property_name not in state.many:                     # one value
            if listed:
                return wrong.append(f"{what}: a list, for a property with one value")
            if mode is None:
                if value is None:
                    return wrong.append(f"{what}: no value")
                if current:
                    store(entity, property_name, value, "replacement", current[0])
                else:
                    store(entity, property_name, value)
            elif mode == "add":
                wrong.append(f"{what}: a value is added only to a property with many values")
            elif not current:
                wrong.append(f"{what}: no value in force to {mode}")
            elif mode == "correct":
                if value is None:
                    return wrong.append(f"{what}: no value")
                store(entity, property_name, value, "correction", current[0])
            elif value is not None:
                wrong.append(f"{what}: to {mode} the value of a property with one value, no value is given")
            else:
                store(entity, property_name, None, "ending" if mode == "end" else "retraction", current[0])
            return
        values = value if listed else [value]                   # many values
        if mode is None:
            if not listed:
                return wrong.append(f"{what}: to set a property with many values, a list is given")
            for f in current:
                if not any(same(f["value"], v) for v in values):
                    store(entity, property_name, None, "ending", f)
            for v in values:
                if not any(same(f["value"], v) for f in current):
                    store(entity, property_name, v)
        elif mode == "add":
            if value is None:
                return wrong.append(f"{what}: no value")
            for v in values:
                store(entity, property_name, v)
        elif mode == "correct":
            wrong.append(f"{what}: a value of many is not corrected; it is retracted, and the right one added")
        else:
            fact_kind = "ending" if mode == "end" else "retraction"
            targets = current if value is None else [
                f for v in values for f in current if same(f["value"], v)]
            if not targets or (value is not None and any(
                    not any(same(f["value"], v) for f in current) for v in values)):
                return wrong.append(f"{what}: no such value in force to {mode}")
            for f in targets:
                store(entity, property_name, None, fact_kind, f)

    for name, d in declared.items():
        for one in instances[name]:
            i = one["id"]
            is_new = d.get("is") == "new" or one.get("new")
            if "new" in one and d.get("is") != "existing_or_new":
                wrong.append(f"{i!r} says it is new; only an entity that may be found or created says so")
            if "concept" in one:
                if not (is_new and d.get("narrower")):
                    wrong.append(f"{i!r} names its concept; only a new entity whose kind allows a narrower one does")
                elif not state.below(one["concept"], d.get("concept")):
                    wrong.append(f"{i!r}: {one['concept']!r} is not known to be {d.get('concept')!r} or below it")
            if is_new:
                if "concept" not in d:
                    wrong.append(f"{i!r} is new and its kind names no concept")
                store(i, "type", {"concept": one.get("concept", d.get("concept"))})
            for part, value in one.get("given", {}).items():
                g = given.get(part)
                if g is None or g.get("entity") != name:
                    wrong.append(f"part {part!r} is not a part of {name!r}")
                    continue
                property_name = g.get("property")
                if "which_property" in g:
                    if not (isinstance(value, dict) and "property" in value):
                        wrong.append(f"part {part!r} names no property")
                        continue
                    property_name, value = value["property"], value.get("value")
                elif isinstance(value, dict) and "property" in value:
                    wrong.append(f"part {part!r} names a property, and its kind names one already")
                    continue
                if isinstance(value, list) != bool(g.get("many")):
                    wrong.append(f"part {part!r} takes {'a list' if g.get('many') else 'one value'}")
                    continue
                record(i, property_name, value, g.get("mode"), f"part {part!r}")
            for part, g in given.items():
                if g.get("entity") == name and g.get("required") and part not in one.get("given", {}):
                    wrong.append(f"{i!r}: the required part {part!r} is missing")
            for property_name, f in kind.get("fixed", {}).get(name, {}).items():
                value = f.get("value")
                what = f"fixed fact {name}.{property_name}"
                if isinstance(value, dict) and "entity" in value:
                    for other in related(i, value["entity"]):
                        record(i, property_name, {"entity": other}, f.get("mode"), what)
                elif isinstance(value, dict) and "call" in value:
                    who = call.get("actor") if value["call"] == "actor" else call.get("approver", call.get("actor"))
                    if who is None:
                        wrong.append(f"{what}: the call names no actor")
                    else:
                        record(i, property_name, {"entity": who}, f.get("mode"), what)
                else:
                    record(i, property_name, value, f.get("mode"), what)
    for name in kind.get("fixed", {}):
        if name not in declared:
            wrong.append(f"a fixed fact is about {name!r}, which is not an entity of this kind")
    if any(f.get("kind") in ("correction", "retraction") for f in stored) and not call.get("reason"):
        wrong.append("an action that corrects or retracts names a reason")

    rows = []
    for f in stored:
        row = {k: f[k] for k in ("entity", "property", "value") if k in f}
        if f.get("kind") in MARK:
            row[MARK[f["kind"]]] = True
            if f["property"] in state.many:
                row["value"] = state.by_label[f["target"]]["value"]
        elif "kind" not in f and f["property"] in state.many:
            row["added"] = True
        rows.append(row)
    return rows, stored, wrong


def bag(rows: list[dict]) -> collections.Counter:
    """The rows without their order."""
    return collections.Counter(D.canonical(r) for r in rows)


def run(doc: dict, name: str) -> str:
    """One example of the kind `call`: passed, failed, not run, or — where
    the result is a rejection and the document is whole — for the standard's
    reference calculator to decide."""
    example = doc["content"][name]
    call = example["call"]
    kind = doc["content"].get(call.get("action_kind"))
    if kind is None or kind.get("form") != "action_kind":
        return "failed: its kind of action is not in the document"
    if "as_in" in example.get("facts", {}):
        return "not run: starting facts taken from another example"
    rows, _, wrong = expand(kind, call, State(doc, example))
    if wrong:
        return "failed: the call does not fit - " + "; ".join(wrong)
    if "rejected_by" in call["result"]:
        return "to decide" if whole(doc) else "not run: a rejection needs the write gate"
    return "passed" if bag(rows) == bag(call["result"]["recorded"]) else "failed: other facts recorded"


def calls(doc: dict) -> list[str]:
    return [name for name, c in doc["content"].items() if c["form"] == "example" and "call" in c]


# --- The facts worked out, judged by the standard's reference calculator ----

def whole(doc: dict) -> bool:
    """A document that declares its concepts and what applies to them, so
    that the reference calculator can judge its facts."""
    return bool(doc.get("applies_to"))


def as_the_standard_writes_it(doc: dict) -> dict:
    """The same module with nothing of the system's left: no kind of action,
    no mark for settings, and every call written as the action it becomes."""
    content = {}
    for name, c in doc["content"].items():
        if c["form"] == "action_kind":
            continue
        if c["form"] == "property":
            c = {k: v for k, v in c.items() if k not in ("setting", "default")}
        elif c["form"] == "example" and "call" in c:
            call = c["call"]
            kind = doc["content"].get(call.get("action_kind"), {})
            _, stored, wrong = expand(kind, call, State(doc, c))
            if wrong:
                continue
            rejected = "rejected_by" in call["result"]
            action = {k: call[k] for k in ("recorded", "actor", "approver") if k in call}
            action["facts"] = stored
            action["result"] = call["result"] if rejected else {"accepted": True}
            c = {k: v for k, v in c.items() if k != "call"}
            c.update(kind="reject" if rejected else "accept", action=action)
            c.setdefault("explanation", c.get("title", name))
            # The standard asks every example for starting facts (PROOF-2);
            # a call that only creates has none.
            c.setdefault("facts", {"recorded": call["recorded"]})
        elif c["form"] == "example" and "action_kind" in c.get("action", {}):
            c = copy.deepcopy(c)
            del c["action"]["action_kind"]
        content[name] = c
    out = {"module": doc["module"], "version": doc["version"], "content": content,
           "applies_to": doc.get("applies_to", {})}
    if "uses" in doc:   # the modules it uses stay used (lost before; found in step 5, 20 Nov 2026)
        out["uses"] = doc["uses"]
    return out


_LIBRARY = None


def judged(doc: dict) -> dict[str, tuple[str, str]]:
    """Status and detail of every example of a whole document, by the
    reference calculator, on the notation of `as_the_standard_writes_it`."""
    global _LIBRARY
    if _LIBRARY is None:
        _LIBRARY = [m for f in sorted((F.REFERENCE.parent / "content").rglob("*.md"))
                    for m in F.read(f.read_text(encoding="utf-8"), markdown=True)]
    modules = F.read(N.module(as_the_standard_writes_it(doc)), markdown=False)
    return {r.example.rpartition("/")[2]: (r.status, r.detail or "")
            for r in run_all(ModuleSet(modules + _LIBRARY))
            if r.example.rpartition("/")[0] == doc["module"]}


# --- Faults planted in a declaration --------------------------------------

ALL_MODES = (None, "add", "end", "correct", "retract")


def with_mode(card: dict, mode) -> None:
    if mode is None:
        card.pop("mode", None)
    else:
        card["mode"] = mode


def faults(kind: dict):
    """Every declaration that differs from `kind` in one small way."""
    for name, properties in kind.get("fixed", {}).items():
        for p, f in properties.items():
            k = copy.deepcopy(kind)
            del k["fixed"][name][p]
            yield f"the fixed fact {name}.{p} dropped", k
            for mode in ALL_MODES:
                if mode != f.get("mode"):
                    k = copy.deepcopy(kind)
                    with_mode(k["fixed"][name][p], mode)
                    yield f"the fixed fact {name}.{p} given the mode {mode or 'set'}", k
            value = f.get("value")
            if isinstance(value, dict) and "entity" in value:
                for other in kind["entities"]:
                    if other not in (name, value["entity"]):
                        k = copy.deepcopy(kind)
                        k["fixed"][name][p]["value"] = {"entity": other}
                        yield f"the fixed fact {name}.{p} points to {other}", k
            if isinstance(value, dict) and "call" in value:
                k = copy.deepcopy(kind)
                k["fixed"][name][p]["value"] = {"call": "actor" if value["call"] == "responsible" else "responsible"}
                yield f"the fixed fact {name}.{p} copies the other part of the call", k
    for part, g in kind.get("given", {}).items():
        k = copy.deepcopy(kind)
        del k["given"][part]
        yield f"the part {part} dropped", k
        if "property" in g:
            k = copy.deepcopy(kind)
            k["given"][part]["property"] = g["property"] + "_other"
            yield f"the part {part} paired with another property", k
        for mode in ALL_MODES:
            if mode != g.get("mode"):
                k = copy.deepcopy(kind)
                with_mode(k["given"][part], mode)
                yield f"the part {part} given the mode {mode or 'set'}", k
        k = copy.deepcopy(kind)
        if k["given"][part].pop("many", None) is None:
            k["given"][part]["many"] = True
        yield f"the part {part} takes a list instead of one value, or the reverse", k
    for name, d in kind.get("entities", {}).items():
        k = copy.deepcopy(kind)
        k["entities"][name]["is"] = "existing" if d.get("is") == "new" else "new"
        yield f"the entity {name} made {k['entities'][name]['is']}", k
        if "concept" in d:
            k = copy.deepcopy(kind)
            k["entities"][name]["concept"] = d["concept"] + "Other"
            yield f"the entity {name} of another concept", k
        if "narrower" in d:
            k = copy.deepcopy(kind)
            del k["entities"][name]["narrower"]
            yield f"the entity {name} no longer allows a narrower concept", k


def used_by(fault: str, call: dict, kind: dict) -> bool:
    """A fault can only be seen by an example that uses what it changed."""
    words = fault.split()
    entities = call.get("entities", {})
    if words[1] == "part":
        return any(words[2] in one.get("given", {}) for ones in entities.values() for one in ones)
    if words[1] == "fixed":
        if "copies the other part" in fault:
            return call.get("approver", call.get("actor")) != call.get("actor")
        return bool(entities.get(words[3].split(".")[0]))
    if "of another concept" in fault:
        d = kind["entities"][words[2]]
        return any(d.get("is") == "new" or one.get("new") for one in entities.get(words[2], []))
    if "narrower" in fault:
        return any("concept" in one for one in entities.get(words[2], []))
    return bool(entities.get(words[2]))


# --- Calls that do not fit -------------------------------------------------

def unfit(kind: dict, call: dict, stored: list[dict]):
    """Calls that differ from a fitting one in one way, and must be refused.
    The third part says whether the call is tried on a state with no facts."""
    for name, ones in call.get("entities", {}).items():
        d = kind["entities"][name]
        c = copy.deepcopy(call)
        c["entities"][name][0].setdefault("given", {})["no_such_part"] = {"text": "x"}
        yield "a part the kind does not have", c, False
        for part, g in kind.get("given", {}).items():
            if g.get("entity") != name:
                continue
            if g.get("required"):
                c = copy.deepcopy(call)
                del c["entities"][name][0]["given"][part]
                yield f"the required part {part} left out", c, False
            if part in ones[0].get("given", {}) and "which_property" not in g:
                c = copy.deepcopy(call)
                value = c["entities"][name][0]["given"][part]
                c["entities"][name][0]["given"][part] = {"text": "x"} if isinstance(value, list) else [value]
                yield f"the part {part} given as one value where a list is taken, or the reverse", c, False
        if not d.get("repeats"):
            c = copy.deepcopy(call)
            c["entities"][name].append({"id": "one_too_many"})
            yield f"a second {name}, which does not repeat", c, False
            c = copy.deepcopy(call)
            c["entities"][name] = []
            yield f"no {name} at all", c, False
        if d.get("is") != "existing_or_new":
            c = copy.deepcopy(call)
            c["entities"][name][0]["new"] = True
            yield f"{name} said to be new by the caller", c, False
        c = copy.deepcopy(call)
        c["entities"][name][0]["concept"] = "Stranger" if d.get("narrower") else d.get("concept", "Stranger")
        yield f"{name} of a concept the kind does not allow the caller to name", c, False
        if "within" in ones[0]:
            c = copy.deepcopy(call)
            c["entities"][name][0]["within"] = "nowhere"
            yield f"{name} within something that is not there", c, False
            c = copy.deepcopy(call)
            del c["entities"][name][0]["within"]
            yield f"{name} does not say what it is within", c, False
    c = copy.deepcopy(call)
    c.setdefault("entities", {})["stranger"] = [{"id": "x1"}]
    yield "an entity the kind does not have", c, False
    corrects = any(f.get("kind") in ("correction", "retraction") for f in stored)
    if kind.get("reason_required") or corrects:
        c = copy.deepcopy(call)
        del c["reason"]
        yield "no reason, where one is required", c, False
    modes = {g.get("mode") for g in kind.get("given", {}).values()} | {
        f.get("mode") for fs in kind.get("fixed", {}).values() for f in fs.values()}
    if modes & {"end", "correct", "retract"} and any("target" in f for f in stored):
        yield "nothing in force to end, correct, or retract", copy.deepcopy(call), True


# --- Documents that are not well formed -----------------------------------

HEAD = '{"module":"a/b","version":"v1","forms":{"module":"1","action_kind":"1","property":"1","setting":"1","example":"1"},"content":{'
NOT_WELL_FORMED = [
    ("an entity in an unknown state", '"k":{"form":"action_kind","entities":{"order":{"is":"maybe"}}}'),
    ("an unknown mode", '"k":{"form":"action_kind","given":{"x":{"entity":"order","property":"p","mode":"replace"}}}'),
    ("the default mode written out", '"k":{"form":"action_kind","given":{"x":{"entity":"order","property":"p","mode":"set"}}}'),
    ("'required' written as false", '"k":{"form":"action_kind","given":{"x":{"entity":"order","property":"p","required":false}}}'),
    ("'many' written as false", '"k":{"form":"action_kind","given":{"x":{"entity":"order","property":"p","many":false}}}'),
    ("'within' on an entity that does not repeat", '"k":{"form":"action_kind","entities":{"line":{"is":"new","within":"order"}}}'),
    ("a part that names a property and lets the caller name it",
     '"k":{"form":"action_kind","given":{"x":{"entity":"s","property":"p","which_property":"any"}}}'),
    ("an entity that names a concept and takes any",
     '"k":{"form":"action_kind","entities":{"s":{"concept":"C","which_concept":"any","is":"existing"}}}'),
    ("an unknown way of taking any concept", '"k":{"form":"action_kind","entities":{"s":{"which_concept":"some"}}}'),
    ("a new entity of any concept", '"k":{"form":"action_kind","entities":{"s":{"which_concept":"any","is":"new"}}}'),
    ("'narrower' on an existing entity",
     '"k":{"form":"action_kind","entities":{"s":{"concept":"C","is":"existing","narrower":true}}}'),
    ("'narrower' written as false",
     '"k":{"form":"action_kind","entities":{"s":{"concept":"C","is":"new","narrower":false}}}'),
    ("a kind as written that declares parts",
     '"k":{"form":"action_kind","as_written":true,"given":{"x":{"entity":"s","property":"p"}}}'),
    ("a fixed fact with a JSON number", '"k":{"form":"action_kind","fixed":{"order":{"count":{"value":{"number":3}}}}}'),
    ("a fixed value copied from a part the call does not offer",
     '"k":{"form":"action_kind","fixed":{"order":{"approved_at":{"value":{"call":"recorded"}}}}}'),
    ("an unknown part on the card", '"k":{"form":"action_kind","steps":[]}'),
    ("an entity name that is not a plain name", '"k":{"form":"action_kind","entities":{"Order Line":{"is":"new"}}}'),
    ("'setting' written as false", '"p":{"form":"property","setting":false}'),
    ("a default that is a formula", '"p":{"form":"property","setting":true,"default":{"op":"this"}}'),
    ("a call with a result of another kind of example",
     '"e":{"form":"example","kind":"call","call":{"action_kind":"k","result":{"accepted":true}}}'),
    ("a call with two results",
     '"e":{"form":"example","kind":"call","call":{"action_kind":"k","result":{"recorded":[],"rejected_by":"c"}}}'),
    ("an instance with no id", '"e":{"form":"example","kind":"call","call":{"entities":{"order":[{"given":{}}]}}}'),
    ("a list that gives a value twice",
     '"e":{"form":"example","kind":"call","call":{"entities":{"t":[{"id":"t1","given":{"members":'
     '[{"entity":"ana"},{"entity":"ana"}]}}]}}}'),
    ("an expected fact both added and ended",
     '"e":{"form":"example","kind":"call","call":{"result":{"recorded":['
     '{"entity":"t","property":"members","value":{"entity":"ana"},"added":true,"ended":true}]}}}'),
    ("an expected fact both corrected and retracted",
     '"e":{"form":"example","kind":"call","call":{"result":{"recorded":['
     '{"entity":"t","property":"lead","value":{"entity":"ana"},"corrected":true,"retracted":true}]}}}'),
    ("an expected fact with no property",
     '"e":{"form":"example","kind":"call","call":{"result":{"recorded":[{"entity":"o1"}]}}}'),
    ("an action with a reason that names no kind of action",
     '"e":{"form":"example","kind":"accept","action":{"reason":"a typo","facts":[]}}'),
]
FORMS_NOT_STATED = [
    ("the form action_kind used and not stated",
     '{"module":"a/b","version":"v1","forms":{"module":"1"},"content":{"k":{"form":"action_kind"}}}'),
    ("the mark setting used and not stated",
     '{"module":"a/b","version":"v1","forms":{"module":"1","property":"1"},"content":{"p":{"form":"property","setting":true}}}'),
]
HALF_DONE = HEAD + '"k":{"form":"action_kind","entities":{"order":{}}}}}'


def shuffled(x, rng):
    if isinstance(x, dict):
        keys = list(x)
        rng.shuffle(keys)
        return {k: shuffled(x[k], rng) for k in keys}
    if isinstance(x, list):
        return [shuffled(v, rng) for v in x]
    return x


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    rng = random.Random(20261114)
    count = collections.Counter()
    different = collections.Counter()
    for f in SAMPLES:
        doc = D.load(f.read_text(encoding="utf-8"))
        count["documents"] += 1
        for c in doc["content"].values():
            count["cards: " + c["form"]] += 1
            count["cards: property with the mark setting"] += c["form"] == "property" and "setting" in c
            count["examples of an action as written, naming its kind"] += (
                c["form"] == "example" and "action_kind" in c.get("action", {}))
        # S1
        problems = D.check(doc)
        different["S1. not well formed"] += bool(problems)
        for p in problems[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        # S2
        other = json.dumps(shuffled(doc, rng), indent=rng.choice([None, 1, 7]), ensure_ascii=rng.choice([True, False]))
        different["S2. fingerprint differs in another writing"] += (
            D.fingerprint(D.load(other)) != D.fingerprint(doc)
            or D.fingerprint(D.load(D.pretty(doc))) != D.fingerprint(doc))
        # S7
        try:
            N.module(doc)
            different["S7. written to the standard's notation with something dropped"] += 1
        except N.CannotWrite:
            different["S7. written to the standard's notation with something dropped"] += 0

        # S8: the reference calculator judges the facts worked out.
        verdict = judged(doc) if whole(doc) else {}
        count["documents judged by the reference calculator"] += whole(doc)
        for name, (status, detail) in verdict.items():
            count["examples judged by the reference calculator"] += 1
            different["S8. the reference calculator does not agree"] += status != "passed"
            if status != "passed":
                print(f"  CALCULATOR {f.name} {name}: {status} {detail}")
        different["S8. the reference calculator does not agree"] += 0
        if whole(doc):
            # S9: with "in force" read wrongly, the calculator must object.
            honest = State.in_force
            State.in_force = lambda self, entity, property_name, T: []
            try:
                spoiled = judged(doc)
            finally:
                State.in_force = honest
            # ... and with another rule named, a rejection must not pass.
            renamed = copy.deepcopy(doc)
            for name in calls(doc):
                result = renamed["content"][name]["call"]["result"]
                if "rejected_by" in result:
                    result["rejected_by"] = "FACT-2" if result["rejected_by"] != "FACT-2" else "FACT-9"
            other_rule = judged(renamed)

        for name in calls(doc):
            example = doc["content"][name]
            status = run(doc, name)
            if status == "to decide":
                status = "passed" if verdict.get(name, ("", ""))[0] == "passed" else "failed: the reference calculator does not agree"
                count["examples: a rejection by a rule of the standard"] += 1
                count["S9. spoiled on purpose: another rule named"] += 1
                different["S9. spoiled on purpose, yet passed"] += other_rule.get(name, ("", ""))[0] == "passed"
                continue_after = True
            else:
                continue_after = False
            count["examples of the kind call"] += 1
            count["examples: " + status.split(":")[0]] += 1
            # S3
            different["S3. example failed"] += status.startswith("failed")
            if status.startswith("failed"):
                print(f"  FAILED {f.name} {name}: {status}")
            if status != "passed" or continue_after:
                continue
            call = example["call"]
            kind = doc["content"][call["action_kind"]]
            state = State(doc, example)
            _, stored, _ = expand(kind, call, state)
            if whole(doc) and any("target" in fact for fact in stored):
                count["S9. spoiled on purpose: 'in force' read as nothing"] += 1
                different["S9. spoiled on purpose, yet passed"] += spoiled.get(name, ("", ""))[0] == "passed"
            # S4
            for what, k in faults(kind):
                if not used_by(what, call, kind):
                    continue
                count["faults planted in a declaration"] += 1
                changed = copy.deepcopy(doc)
                changed["content"][call["action_kind"]] = k
                if run(changed, name) == "passed":
                    different["S4. fault not caught"] += 1
                    print(f"  NOT CAUGHT {f.name} {name}: {what}")
            different["S4. fault not caught"] += 0
            # S5
            for what, c, on_nothing in unfit(kind, call, stored):
                count["calls that do not fit, tried"] += 1
                met = State(doc, {**example, "facts": {}}) if on_nothing else state
                if not expand(kind, c, met)[2]:
                    different["S5. call that does not fit, yet accepted"] += 1
                    print(f"  ACCEPTED {f.name} {name}: {what}")
            different["S5. call that does not fit, yet accepted"] += 0
    different["S9. spoiled on purpose, yet passed"] += 0
    # S6
    for what, text in [(w, HEAD + t + "}}") for w, t in NOT_WELL_FORMED] + FORMS_NOT_STATED:
        try:
            refused = bool(D.check(D.load(text)))
        except D.DocumentError:
            refused = True
        count["not well formed, tried"] += 1
        different["S6. not well formed, yet accepted"] += not refused
        if not refused:
            print(f"  ACCEPTED: {what}")
    different["S6. half-done draft refused"] = int(bool(D.check(D.load(HALF_DONE))))

    for k in sorted(count):
        print(f"{k}: {count[k]}")
    print()
    for k in sorted(different):
        print(f"{k}: {different[k]}")
    total = sum(different.values())
    print(f"\nRESULT: {'PASS' if total == 0 else 'FAIL'} ({total} differences)")
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
