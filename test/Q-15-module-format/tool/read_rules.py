"""The proofs of the check Q-15-module-format, for the form of read rules.

    python -I -X utf8 tool/read_rules.py

A read rule says who may know what (D-82). How rules combine is decided:
readable = some rule opens it, and the organisation does not close it. So -
as for mappings - the form can be applied here. `Reading.judge` below is a
stand-in for the read gate, which is not designed yet. Every condition is
asked of the standard's reference calculator, with the reader and the time
of the question given as two names; the stand-in only combines the answers.

  V1. well formed      every sample document passes the check of its form
  V2. one writing      another order of keys and other spacing: the same
                       fingerprint
  V3. sees             every question of every example of the kind `sees`:
                       visible or closed is what the example states
  V4. recipients       every example of a message out in these documents: the
                       content is what the reference calculator gives, and
                       the parts closed to the one who receives are those the
                       example states
  V5. at installing    per set of modules: the openings on another owner's
                       content, the openings of personal data, and the
                       concepts no rule opens are those expected
  V6. every rule       a rule dropped, its condition turned round, a closing
                       made an opening, its properties dropped: an example
                       fails. A rule that no example can prove is a dead rule,
                       and is the one expected
  V7. the judge        a fault planted in a rule, a card, an example, or in a
                       reading of the stand-in makes an example fail
  V8. not well formed  a document that breaks a rule of form of read rules is
                       refused; a half-done draft is not
  V9. no silent loss   the way back to the standard's notation refuses these
                       documents instead of dropping what it cannot write

Not run, and waiting for the read gate, the door of people, and agent
workflows: traces and which of their parts are closed; free questions in two
layers; lists and counts; a schema for each reader; files; an agent acting
for a person; rules on the model itself; "who may see this?"; and the speed
of filtering.
"""

from __future__ import annotations

import collections
import copy
import dataclasses
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import extensions as X        # noqa: E402
import from_notation as F     # noqa: E402
import mappings as M          # noqa: E402
import system_forms as SF     # noqa: E402
import to_notation as N       # noqa: E402
from calculator.compute import Env, Evaluator, FactStore                   # noqa: E402
from calculator.examples import _Run                                       # noqa: E402
from calculator.module_set import ModuleSet                                # noqa: E402
from calculator.reader import Concept, Example, Property, Rule, parse_text  # noqa: E402
from calculator import values as V                                         # noqa: E402
from prove import shuffled                                                 # noqa: E402

SAMPLES = sorted((HERE.parents[2] / "spec" / "conformance" / "module-text" / "read").glob("*.json"))

# The sets of modules installed together, and - told to this tool, since no
# document says it - which modules are the organisation's own.
SETS = [
    ("hr and payroll", ["demo/hr", "demo/payroll", "nusantara/app"]),
    ("school", ["demo/school"]),
    ("clinic", ["demo/clinic"]),
    ("pricing", ["nusantara/pricing"]),
]
OWN = frozenset({"nusantara/app", "nusantara/pricing"})


class Problem(Exception):
    """The set itself is at fault: a rule that names what is not there, a
    closing in a module that is not the organisation's, a condition that is
    no yes or no. The compiler's and the installer's to find; here it makes
    every example of the set fail."""


@dataclasses.dataclass(frozen=True)
class Options:
    """The readings of the stand-in that the draft fixes. Each is turned the
    other way on purpose in V7, to show that an example sees it."""
    known_only: bool = True            # a rule for a concept opens only the properties its module knows
    existence_needed: bool = True      # a value is read only where the entity is there for the reader
    closing_cannot_tell: bool = True   # a closing whose condition cannot be computed closes
    below: bool = True                 # a rule for a concept holds for the concepts below it
    concept_at: str = "question"       # the concept of the entity is read at the two times of the question
    rights_at: str = "reading"         # the condition is read at the time of reading


# --- The standard's forms of a document ------------------------------------

def plain(doc: dict) -> dict:
    """The document with nothing of the system's left: no read rule and no
    mapping, and every example of a kind of the system left as a carrier of
    its starting facts."""
    content = {}
    for name, c in doc["content"].items():
        if c["form"] in D.SYSTEM_FORMS:
            continue
        if c["form"] == "example" and c.get("kind") in ("sees",) + D.MESSAGE_KINDS:
            c = {"form": "example", "kind": "compute", "title": c.get("title", name),
                 "explanation": c.get("explanation", name), "zone": c.get("zone", "+00:00"),
                 "facts": c.get("facts", {})}
        elif c["form"] == "property":
            c = {k: v for k, v in c.items() if k not in ("setting", "default")}
        elif "personal" in c:          # the standard marks a property only (CONCEPT-20)
            c = {k: v for k, v in c.items() if k != "personal"}
        content[name] = c
    return {"module": doc["module"], "version": doc["version"], "uses": doc.get("uses", {}),
            "content": content, "applies_to": doc.get("applies_to", {})}


_modules: dict = {}
_sets: dict = {}
_facts: dict = {}


def _read(docs: list[dict]):
    """The modules as the reference calculator reads them. Kept by content,
    since a fault planted in a read rule changes nothing of them."""
    keys = tuple(D.canonical(plain(d)) for d in docs)
    for key, d in zip(keys, docs):
        if key not in _modules:
            _modules[key] = F.read(N.module(plain(d)), markdown=False)[0]
    if keys not in _sets:
        _sets[keys] = ModuleSet([_modules[k] for k in keys] + M.library())
    return keys, [_modules[k] for k in keys], _sets[keys]


def named(node):
    """The condition with its two values written as names, which is how the
    reference calculator is given them."""
    if isinstance(node, dict):
        if node.get("op") in D.READ_VALUES:
            return {"op": "name", "name": node["op"]}
        return {k: named(v) for k, v in node.items()}
    return [named(v) for v in node] if isinstance(node, list) else node


@dataclasses.dataclass(eq=False)
class ReadRule:
    name: str
    module: object                     # the module that holds it
    closes: bool
    concept: str                       # the address of the concept
    properties: tuple | None           # the addresses named; None for the whole concept
    expression: object


# --- A set of modules, installed -------------------------------------------

class Installed:
    def __init__(self, docs: list[dict], own=OWN):
        self.docs = {d["module"]: d for d in docs}
        self.own = own
        self.key, modules, self.set = _read(docs)
        self.modules = {m.address: m for m in modules}
        self.rules = [self._rule(d, name, c) for d in docs for name, c in d["content"].items()
                      if c["form"] == "read_rule"]

    def _rule(self, doc: dict, name: str, c: dict) -> ReadRule:
        where = f"{doc['module']}/{name}"
        m = self.modules[doc["module"]]
        applies = c.get("applies_to", {})
        if "concept" not in applies or "condition" not in c:
            raise Problem(f"{where}: a read rule names its concept and has a condition")
        if "closes" in c and doc["module"] not in self.own:
            raise Problem(f"{where}: only a module of the organisation closes")
        try:
            concept = self.set.find(m, applies["concept"], (Concept,)).address
            properties = None
            if "properties" in applies:
                properties = tuple(self.address(m, p) for p in applies["properties"])
            expression = parse_text(N.one_line(named(c["condition"])))
        except (V.NotationError, N.CannotWrite) as e:
            raise Problem(f"{where}: {e}") from None
        return ReadRule(name, m, "closes" in c, concept, properties, expression)

    def address(self, m, name: str) -> str:
        """The address of a property or a computed property, by the name a
        module calls it."""
        try:
            entry = self.set.find(m, name, (Property, Rule))
        except V.NotationError as e:
            raise Problem(str(e)) from None
        if isinstance(entry, Rule) and entry.kind != "computed":
            raise Problem(f"{name} is not a property or a computed property")
        return entry.address

    def card(self, address: str) -> dict:
        module, _, name = address.rpartition("/")
        if module not in self.docs:
            raise Problem(f"{address} is not of this set")
        return self.docs[module]["content"][name]

    def personal(self, address: str) -> bool:
        c = self.card(address)
        if c["form"] == "property" and not isinstance(c.get("personal"), bool):
            raise Problem(f"{address}: the card does not say whether it is personal data (CONCEPT-20)")
        return c.get("personal") is True

    def knows(self, m, address: str) -> bool:
        """What a module can name: its own content, and that of the modules
        it uses."""
        return address.rpartition("/")[0] in [x.address for x in [m] + self.set.used_modules(m)]

    def at_installing(self) -> dict:
        """What the decision asks to be shown apart when a set is installed,
        and the Studio's warning."""
        other, personal = [], []
        for r in self.rules:
            if r.closes:
                continue
            if any(a.rpartition("/")[0] != r.module.address for a in (r.concept,) + (r.properties or ())):
                other.append(r.name)
            if any(self.personal(a) for a in r.properties or ()):
                personal.append(r.name)
        installed = list(self.modules.values())
        opened = {r.concept for r in self.rules if not r.closes and r.properties is None}
        unopened = [f"{d['module']}/{name}" for d in self.docs.values() for name, c in d["content"].items()
                    if c["form"] == "concept"
                    and not any(self.set.is_a(f"{d['module']}/{name}", o, installed) for o in opened)]
        return {"openings on another owner's content": sorted(other),
                "openings of personal data": sorted(personal),
                "concepts that no rule opens": sorted(unopened)}


# --- The stand-in for the read gate ----------------------------------------

class Reading:
    """One example: its facts as the reference calculator holds them, and
    the rules of the modules installed for it."""

    def __init__(self, installed: Installed, module: str, name: str, options: Options = Options()):
        self.i, self.options, self.module, self.name = installed, options, module, name
        self.card = installed.docs[module]["content"][name]
        self.zone = self.card.get("zone", "+00:00")
        key = (installed.key, module, name)
        if key not in _facts:
            run = _Run(installed.set, installed.set.find(installed.modules[module], name, (Example,)))
            _facts[key] = (run, FactStore(run.facts(), run.zone))
        self.run, self.store = _facts[key]
        self.rules = [r for r in installed.rules if r.module in self.run.installed]
        self.asked = collections.Counter()
        self.outcomes = []      # what each question gave, for the core's comparison (Q-15-core)

    def instant(self, text: str):
        return SF.instant(text, self.zone)

    def entity(self, name: str, known: bool = True):
        if name in self.run.entities:
            return self.run.entities[name]
        if known:
            raise Problem(f"no such entity: {name}")
        return V.Entity(name, name)        # someone of whom nothing is known

    def property(self, name: str) -> str:
        return self.i.address(self.run.module, name)

    def _is(self, rule: ReadRule, entity, now, T, R) -> bool:
        """Whether the entity is of the concept the rule applies to."""
        at, known = (T, R) if self.options.concept_at == "question" else (now, now)
        ev = Evaluator(self.i.set, self.run.installed, self.store, known)
        if self.options.below:
            return ev.is_a(entity, rule.concept, at)
        return any(f.value == rule.concept for f in ev.type_facts(entity, at))

    def _holds(self, rule: ReadRule, entity, reader, now, T):
        """The condition, asked of the reference calculator: yes, no, or
        None where it is empty or not computable."""
        self.asked["conditions asked of the reference calculator"] += 1
        when = now if self.options.rights_at == "reading" else T
        ev = Evaluator(self.i.set, self.run.installed, self.store, now)
        env = Env(when, rule.module, this=entity, names={"reader": reader, "question_time": T})
        try:
            v = ev.evaluate(rule.expression, env)
        except V.NotComputable:
            self.asked["conditions not computable"] += 1
            return None
        except V.NotationError as e:
            raise Problem(f"{rule.name}: {e}") from None
        if v is V.EMPTY:
            self.asked["conditions empty"] += 1
            return None
        if not isinstance(v, bool):
            raise Problem(f"{rule.name}: the condition gives no yes or no")
        return v

    def judge(self, reader, now, entity, prop: str | None, T, R) -> tuple[bool, str, dict]:
        """Visible or closed, and why: in words, and as an example states it
        (D-181, D-186). `prop` is an address, or None for "is the entity there
        for the reader"."""
        applies = [r for r in self.rules if self._is(r, entity, now, T, R)]
        yes = lambda r: self._holds(r, entity, reader, now, T) is True

        def closes(r):
            held = self._holds(r, entity, reader, now, T)
            return held is True or (held is None and self.options.closing_cannot_tell)

        def closed_by(rules):
            r = next(r for r in rules if r.closes and closes(r))
            return {"closed_by": self.written(r)}

        whole = [r for r in applies if r.properties is None]
        there = any(yes(r) for r in whole if not r.closes)
        hidden = any(closes(r) for r in whole if r.closes)
        if prop is None:
            if not there:
                return False, "no rule opens the entity", {"closed": "no_opening"}
            if hidden:
                return False, "the organisation closes the entity", closed_by(whole)
            return True, "open", {"visible": True}
        if hidden:
            return False, "the organisation closes the entity", closed_by(whole)
        if self.options.existence_needed and not there:
            return False, "the entity is not there for the reader", {"closed": "not_there"}
        personal = self.i.personal(prop)

        def covers(r):
            if r.properties is not None:
                return prop in r.properties
            return not personal and (not self.options.known_only or self.i.knows(r.module, prop))

        if not any(yes(r) for r in applies if not r.closes and covers(r)):
            return False, "no rule opens the property", {"closed": "no_opening"}
        named = [r for r in applies if r.closes and r.properties is not None and covers(r)]
        if any(closes(r) for r in named):
            return False, "the organisation closes the property", closed_by(named)
        return True, "open", {"visible": True}

    def written(self, rule: ReadRule) -> str:
        """A rule named as the example's module names it (principle 6): by
        its name in the same module, by its address otherwise."""
        if rule.module.address == self.run.module.address:
            return rule.name
        return f"{rule.module.address}/{rule.name}"

    # An example of the kind `sees`

    def sees(self) -> list[str]:
        c = self.card
        if "reader" not in c or "read_at" not in c:
            return ["an example of the kind 'sees' names its reader and the time of reading"]
        reader, now = self.entity(c["reader"], known=False), self.instant(c["read_at"])
        found = []
        for k, q in enumerate(c.get("questions", []), 1):
            what = q.get("entity", "?") + ("." + q["property"] if "property" in q else "")
            if not all(part in q for part in ("entity", "T", "R", "result")):
                found.append(f"question {k}: a question names its entity, its two times, and its result")
                self.outcomes.append({"problem": True})
                continue
            T, R = self.instant(q["T"]), self.instant(q["R"])
            if R > now:
                found.append(f"question {k}: asked as known after the time of reading")
                self.outcomes.append({"problem": True})
                continue
            visible, why, answer = self.judge(reader, now, self.entity(q["entity"]),
                                              self.property(q["property"]) if "property" in q else None, T, R)
            self.asked["questions"] += 1
            self.asked["answers: " + why] += 1
            self.outcomes.append({"visible": visible, "why": why})
            if visible != ("visible" in q["result"]):
                found.append(f"question {k}: {what} is {'visible' if visible else 'closed'} ({why}), "
                             "and the example states the other")
            elif q["result"] != answer:
                found.append(f"question {k}: {what} is closed ({why}), and the example states another "
                             f"reason: {json.dumps(q['result'])}")
        return found

    # A message out, with the one who receives it as the reader

    def closed_parts(self, mapping: dict, about, reader, now) -> list[list[str]]:
        """The fields of a message that are closed to the one who receives
        it. A field is one property, under its own read rule."""
        ev = Evaluator(self.i.set, self.run.installed, self.store, now)
        closed = []

        def note(path):
            if path not in closed:
                closed.append(path)

        def walk(fields: dict, e, path: list):
            for key, f in fields.items():
                here = path + [key]
                if "property" in f:
                    self.asked["fields judged"] += 1
                    if not self.judge(reader, now, e, self.property(f["property"]), now, now)[0]:
                        note(here)
                elif "each" in f:
                    self.asked["fields judged"] += 1
                    if not self.judge(reader, now, e, self.property(f["each"]), now, now)[0]:
                        note(here)
                        continue
                    v = ev.read_property(e, f["each"], None, now, self.run.module, query=True)
                    members = [] if v is V.EMPTY else list(v.members) if isinstance(v, V.Collection) else [v]
                    for m in members:
                        if not self.judge(reader, now, m, None, now, now)[0]:
                            note(here)       # a member that is not there for the reader
                        else:
                            walk(f.get("fields", {}), m, here)
                elif "fields" in f:
                    walk(f["fields"], e, here)

        walk(mapping.get("fields", {}), about, [])
        path = mapping.get("http", {}).get("path", "")
        for i, part in enumerate(path if isinstance(path, list) else []):
            if isinstance(part, dict):           # D-216: a property in the path is content
                self.asked["fields judged"] += 1
                if not self.judge(reader, now, about, self.property(part["property"]), now, now)[0]:
                    note(["http", "path", str(i)])
        return closed

    def message(self) -> list[str]:
        c, doc = self.card, self.i.docs[self.module]
        calculator = object.__new__(M.Calculator)        # the set is already read
        calculator.doc, calculator.set, calculator.module = doc, self.i.set, self.run.module
        stated = c.get("result", {})
        try:
            sent = calculator.sent(self.name)
        except M.Problem as p:
            return [f"cannot be sent: {p}"]
        to = sent.get("recipient", sent.get("system"))
        if to is None:
            return ["a message with no one to receive it has no reader"]
        mapping = doc["content"][c["send"]["mapping"]]
        now = self.instant(c["send"]["at"])
        closed = self.closed_parts(mapping, self.entity(c["send"]["about"]), self.entity(to), now)
        self.asked["messages"] += 1
        if not closed:
            if "closed" in stated:
                return ["no part is closed to the one who receives, and the example states one"]
            self.asked["messages released"] += 1
            return M.Calculator.message_out(calculator, self.name)
        self.asked["messages not sent"] += 1
        found = []
        if sorted(stated.get("closed", [])) != sorted(closed):
            found.append("the parts closed are not those stated: " + json.dumps(closed))
        for part in ("recipient", "system"):
            if stated.get(part) != sent.get(part):
                found.append(f"{part} is not as stated: {sent.get(part)}")
        return found


# --- All of it, for one set ------------------------------------------------

def examples(docs: list[dict], kinds=("sees", "message_out")) -> list[tuple[str, str]]:
    return [(d["module"], n) for d in docs for n, c in d["content"].items()
            if c["form"] == "example" and c.get("kind") in kinds]


def problems(docs: list[dict], options: Options = Options(), own=OWN, count=None) -> dict:
    """Every example of a set, with what is wrong with it."""
    names = examples(docs)
    try:
        installed = Installed(docs, own)
    except Problem as p:
        return {n: [f"the set cannot be installed: {p}"] for n in names}
    except Exception as e:
        return {n: [f"the set cannot be read: {type(e).__name__}: {e}"] for n in names}
    found = {}
    for module, name in names:
        try:
            reading = Reading(installed, module, name, options)
            kind = installed.docs[module]["content"][name]["kind"]
            found[(module, name)] = reading.sees() if kind == "sees" else reading.message()
            if count is not None:
                count.update(reading.asked)
        except Problem as p:
            found[(module, name)] = [str(p)]
        except Exception as e:
            found[(module, name)] = [f"cannot be judged: {type(e).__name__}: {e}"]
    return found


def caught(docs: list[dict], options: Options = Options(), own=OWN) -> bool:
    if any(D.check(d) for d in docs):
        return True
    return any(problems(docs, options, own).values())


# --- V5: what is shown at installing ---------------------------------------
# Written before the run, from the cards.

AT_INSTALLING = {
    "hr and payroll": {
        "openings on another owner's content": [
            "a_lead_sees_the_pay_grade_of_the_team", "auditors_see_salaries",
            "finance_sees_employees", "finance_sees_what_is_paid"],
        "openings of personal data": [
            "a_lead_sees_the_salaries_of_the_team", "an_employee_sees_their_own_data",
            "auditors_see_salaries", "finance_sees_what_is_paid",
            "names_are_open_to_colleagues", "personnel_staff_see_personal_data"],
        "concepts that no rule opens": ["nusantara/app/Auditor"]},
    "school": {
        "openings on another owner's content": [],
        "openings of personal data": [
            "a_person_sees_their_own_name", "guardians_see_the_name_of_their_child",
            "the_teacher_sees_the_names"],
        "concepts that no rule opens": []},
    "clinic": {
        "openings on another owner's content": [],
        "openings of personal data": [
            "a_doctor_sees_the_names_of_their_patients", "a_doctor_sees_their_own_data",
            "the_attending_doctor_sees_whose_it_is"],
        "concepts that no rule opens": []},
    "pricing": {
        "openings on another owner's content": [],
        "openings of personal data": [],
        "concepts that no rule opens": []},
}


# --- V6: every rule is proved by an example --------------------------------

# A rule that opens a property and not its concept opens nothing, as long as
# a value is read only where the entity is there for the reader.
DEAD = {("nusantara/app", "auditors_see_salaries")}


def rule_faults(docs: list[dict], own=OWN):
    """For every read rule of a set: the set without it, with its condition
    turned round, with its closing made an opening (or, in a module of the
    organisation, its opening a closing), and with its properties dropped."""
    for i, d in enumerate(docs):
        for name, c in d["content"].items():
            if c["form"] != "read_rule":
                continue

            def changed(change):
                other = copy.deepcopy(docs)
                change(other[i]["content"])
                return other

            def drop(content):
                del content[name]

            def turn(content):
                content[name]["condition"] = {"op": "not", "x": content[name]["condition"]}

            def flip(content):
                if "closes" in content[name]:
                    del content[name]["closes"]
                else:
                    content[name]["closes"] = True

            def whole(content):
                del content[name]["applies_to"]["properties"]

            yield (d["module"], name), "dropped", changed(drop)
            yield (d["module"], name), "its condition turned round", changed(turn)
            if d["module"] in own:
                yield (d["module"], name), "opens and closes exchanged", changed(flip)
            if "properties" in c.get("applies_to", {}):
                yield (d["module"], name), "its properties dropped", changed(whole)


# --- V7: faults planted by hand --------------------------------------------

def _set(module, path, value):
    def plant(docs):
        node = next(d for d in docs if d["module"] == module)
        for key in path[:-1]:
            node = node[key]
        assert node.get(path[-1]) != value if isinstance(node, dict) else node[path[-1]] != value
        node[path[-1]] = value
    return plant


def _drop(module, path):
    def plant(docs):
        node = next(d for d in docs if d["module"] == module)
        for key in path[:-1]:
            node = node[key]
        del node[path[-1]]
    return plant


def _move(rule, source, target):
    def plant(docs):
        by = {d["module"]: d for d in docs}
        by[target]["content"][rule] = by[source]["content"].pop(rule)
        by[target]["forms"]["read_rule"] = "1"
        by[target]["forms"]["formula"] = "1"
    return plant


def _replace(module, rule, old, new):
    """One node of a condition replaced by another."""
    def plant(docs):
        doc = next(d for d in docs if d["module"] == module)
        hits = []

        def walk(x):
            if isinstance(x, dict):
                for k, v in x.items():
                    if v == old:
                        x[k] = copy.deepcopy(new)
                        hits.append(k)
                    else:
                        walk(v)
            elif isinstance(x, list):
                for k, v in enumerate(x):
                    if v == old:
                        x[k] = copy.deepcopy(new)
                        hits.append(k)
                    else:
                        walk(v)
        holder = {"c": doc["content"][rule]["condition"]}
        walk(holder)
        doc["content"][rule]["condition"] = holder["c"]
        assert hits, (rule, old)
    return plant


def _question(module, example, k, part, value):
    return _set(module, ["content", example, "questions", k, part], value)


CHOICE = lambda name: {"op": "name", "name": name}
THE_TEACHER = {"op": "get", "from": {"op": "get", "from": {"op": "get", "from": {"op": "this"}, "name": "pupil"},
                                     "name": "in_class"}, "name": "teacher"}
AT_THE_QUESTION = {"op": "call", "name": "at", "args": [{"op": "question_time"}, THE_TEACHER]}

FAULTS = [
    # A card of the standard that a rule leans on.
    ("hr and payroll", "the salary is no longer marked personal: the rule for the concept opens it",
     _set("demo/hr", ["content", "salary", "personal"], False)),
    ("hr and payroll", "an intern is no longer below an employee",
     _drop("demo/hr", ["content", "Intern", "parent"])),
    ("clinic", "the name on a result is no longer marked personal",
     _drop("demo/clinic", ["content", "patient_label", "personal"])),
    ("pricing", "a property whose card does not say whether it is personal",
     _drop("nusantara/pricing", ["content", "cost", "personal"])),
    # What a rule applies to.
    ("hr and payroll", "the rule for departments applies to employees",
     _set("demo/hr", ["content", "staff_see_departments", "applies_to", "concept"], "Employee")),
    ("hr and payroll", "the personnel rule no longer names the salary",
     _set("demo/hr", ["content", "personnel_staff_see_personal_data", "applies_to", "properties"],
          ["full_name", "birth_date"])),
    ("hr and payroll", "the closing names the bank account, not the salary",
     _set("nusantara/app", ["content", "directors_salaries_are_closed_to_finance", "applies_to", "properties"],
          ["bank_account"])),
    ("pricing", "the closing names the cost only: the markup gives it away",
     _set("nusantara/pricing", ["content", "cost_is_for_purchasing", "applies_to", "properties"], ["cost"])),
    ("hr and payroll", "a rule names a property that does not exist",
     _set("demo/payroll", ["content", "finance_sees_what_is_paid", "applies_to", "properties"],
          ["salary", "bonus"])),
    ("school", "a rule names a concept that does not exist",
     _set("demo/school", ["content", "classes_are_open", "applies_to", "concept"], "Room")),
    # Who closes.
    ("hr and payroll", "the closing of directors' salaries moved to a vendor's module",
     _move("directors_salaries_are_closed_to_finance", "nusantara/app", "demo/payroll")),
    ("pricing", "a vendor's module that closes (the module is not the organisation's)", None),
    # The condition.
    ("hr and payroll", "personnel written as finance",
     _replace("demo/hr", "personnel_staff_see_personal_data", CHOICE("personnel"), CHOICE("finance"))),
    ("hr and payroll", "the closing reads staff, not director",
     _replace("nusantara/app", "directors_salaries_are_closed_to_finance", CHOICE("director"), CHOICE("staff"))),
    ("school", "the former teacher's rule reads the teacher of now",
     _replace("demo/school", "a_former_teacher_sees_the_grades_of_their_time", AT_THE_QUESTION, THE_TEACHER)),
    ("school", "the former teacher's rule reads at the time of reading, written as T",
     _replace("demo/school", "a_former_teacher_sees_the_grades_of_their_time",
              {"op": "question_time"}, {"op": "T"})),
    ("school", "classes are open to no one",
     _set("demo/school", ["content", "classes_are_open", "condition"],
          {"op": "value", "value": {"yes_no": False}})),
    ("school", "a condition that gives a text, not yes or no",
     _set("demo/school", ["content", "classes_are_open", "condition"],
          {"op": "get", "from": {"op": "this"}, "name": "class_name"})),
    ("school", "a rule with no condition",
     _drop("demo/school", ["content", "classes_are_open", "condition"])),
    ("clinic", "the doctor on duty's rule reads the attending doctor",
     _replace("demo/clinic", "the_doctor_on_duty_sees_results",
              {"op": "get", "from": {"op": "get", "from": {"op": "get", "from": {"op": "this"}, "name": "patient"},
                                     "name": "ward"}, "name": "doctor_on_duty"},
              {"op": "get", "from": {"op": "get", "from": {"op": "this"}, "name": "patient"}, "name": "attending"})),
    ("pricing", "the cost is closed to purchasing, not to the others",
     _set("nusantara/pricing", ["content", "cost_is_for_purchasing", "condition", "op"], "equal")),
    # An example.
    ("hr and payroll", "another reader", _set("demo/hr", ["content", "the_lead_of_now_sees_the_whole_history", "reader"], "ani")),
    ("hr and payroll", "read in November, not in May",
     _set("demo/hr", ["content", "while_in_personnel", "read_at"], "2026-11-16")),
    ("hr and payroll", "asked as known on the 16th, not on the 8th",
     _question("demo/hr", "as_known_at_the_time_asked", 0, "R", "2026-11-16")),
    ("hr and payroll", "asked as known after the time of reading",
     _question("demo/hr", "a_colleague_sees_what_is_open", 0, "R", "2026-12-01")),
    ("school", "asked of today, not of March",
     _question("demo/school", "a_former_teacher_sees_their_own_time", 0, "T", "2026-11-16")),
    ("school", "an entity the example does not have",
     _question("demo/school", "a_guardian_sees_their_own_child", 0, "entity", "nobody")),
    ("school", "a property the module does not have",
     _question("demo/school", "a_guardian_sees_their_own_child", 1, "property", "nickname")),
    ("clinic", "a closed part stated, and the message is released",
     _set("demo/clinic", ["content", "a_critical_result_goes_to_the_doctor_on_duty", "result"],
          {"recipient": "dr_adi", "closed": [["patient"]]})),
    ("clinic", "another part stated as closed",
     _set("demo/clinic", ["content", "a_message_with_a_closed_part_is_not_sent", "result", "closed"], [["test"]])),
    ("clinic", "the content stated, and a part is closed",
     _set("demo/clinic", ["content", "a_message_with_a_closed_part_is_not_sent", "result"],
          {"recipient": "dr_adi", "fields": {"test": {"text": "troponin"}}})),
    ("clinic", "another recipient stated for a message not sent",
     _set("demo/clinic", ["content", "a_message_with_a_closed_part_is_not_sent", "result", "recipient"], "dr_bela")),
    ("clinic", "the list stated as closed as a whole",
     _set("demo/clinic", ["content", "one_closed_part_in_a_list_stops_the_message", "result", "closed"],
          [["results"]])),
    # D-216: a property in the path of a call is judged, as a field
    ("clinic", "the path of the call holds the name on the result",
     _set("demo/clinic", ["content", "critical_result_notice", "http", "path"], ["/results/", {"property": "patient_label"}])),
    ("clinic", "the path of the call holds the test",
     _set("demo/clinic", ["content", "critical_result_notice", "http", "path"], ["/results/", {"property": "test"}])),
    ("clinic", "a field of the message reads another property",
     _set("demo/clinic", ["content", "critical_result_notice", "fields", "patient", "property"], "test")),
    ("pricing", "a field of the quote reads another property",
     _set("nusantara/pricing", ["content", "quote_message", "fields", "amount", "property"], "item_label")),
]

STAND_IN = [
    ("hr and payroll", "a rule for a concept opens every property, also of a module it does not know",
     Options(known_only=False)),
    ("hr and payroll", "a value is read though the entity is not there for the reader",
     Options(existence_needed=False)),
    ("hr and payroll", "a closing that cannot tell does not close", Options(closing_cannot_tell=False)),
    ("hr and payroll", "a rule for a concept does not hold for the concepts below it", Options(below=False)),
    ("hr and payroll", "the concept of the entity is read at the time of reading", Options(concept_at="reading")),
    ("hr and payroll", "rights are judged at the time of the question", Options(rights_at="question")),
    ("school", "rights are judged at the time of the question", Options(rights_at="question")),
]


# --- V8: not well formed ---------------------------------------------------

def _card(card: str, forms: str = '"read_rule":"1","formula":"1"') -> str:
    return '{"module":"a/b","version":"v1","forms":{"module":"1",' + forms + '},"content":{"m":' + card + '}}'


def _rule(parts: str) -> str:
    return _card('{"form":"read_rule",' + parts + '}')


def _sees(parts: str, forms: str = '"read_rule":"1","example":"1"', kind: str = "sees") -> str:
    return _card('{"form":"example","kind":"' + kind + '",' + parts + '}', forms)


READER = '{"op":"reader"}'
NOT_WELL_FORMED = [
    ("what it applies to written as text with a dot", _rule('"applies_to":"Employee.salary"')),
    ("a list of properties with no member", _rule('"applies_to":{"concept":"E","properties":[]}')),
    ("a property named twice", _rule('"applies_to":{"concept":"E","properties":["a","a"]}')),
    ("properties written as one text", _rule('"applies_to":{"concept":"E","properties":"salary"}')),
    ("a list of concepts", _rule('"applies_to":{"concept":["E","F"]}')),
    ("an unknown part of what it applies to", _rule('"applies_to":{"concept":"E","except":["a"]}')),
    ("'closes' written as false", _rule('"closes":false')),
    ("'opens' written out", _rule('"opens":true')),
    ("a condition written as text", _rule('"condition":"this = reader"')),
    ("a condition written as true", _rule('"condition":true')),
    ("the reader with parts", _rule('"condition":{"op":"reader","of":"task"}')),
    ("an unknown value: the subject of the task", _rule('"condition":{"op":"subject"}')),
    ("a list of readers on the card", _rule('"readers":["hana"]')),
    ("a formula on a read rule", _rule('"formula":{"op":"this"}')),
    ("the reader in a computed property",
     _card('{"form":"computed","formula":{"op":"equal","a":{"op":"this"},"b":' + READER + '}}',
           '"computed":"1","formula":"1","read_rule":"1"')),
    ("the time of the question in a constraint",
     _card('{"form":"constraint","formula":{"op":"question_time"}}',
           '"constraint":"1","formula":"1","read_rule":"1"')),
    ("the reader in the condition of a reaction",
     _card('{"form":"reaction","condition":' + READER + '}', '"reaction":"1","formula":"1","read_rule":"1"')),
    ("the reader in a helper",
     _card('{"form":"helper","formula":' + READER + '}', '"helper":"1","formula":"1","read_rule":"1"')),
    ("a result that is visible and closed", _sees('"questions":[{"result":{"visible":true,"closed":"no_opening"}}]')),
    ("a closed answer with no reason", _sees('"questions":[{"result":{"closed":true}}]')),
    ("a closed answer with a reason not on the list", _sees('"questions":[{"result":{"closed":"secret"}}]')),
    ("a closed answer closed by no rule named", _sees('"questions":[{"result":{"closed_by":true}}]')),
    ("a result that is neither", _sees('"questions":[{"result":{}}]')),
    ("'visible' written as false", _sees('"questions":[{"result":{"visible":false}}]')),
    ("a result that is a value", _sees('"questions":[{"result":{"value":{"op":"this"}}}]')),
    ("a result written as text", _sees('"questions":[{"result":"closed"}]')),
    ("a question with arguments", _sees('"questions":[{"entity":"a","property":"p","args":[]}]')),
    ("visible as the result of a question of another kind",
     _sees('"questions":[{"result":{"visible":true}}]', '"example":"1"', "compute")),
    ("a reader on an example of another kind", _sees('"reader":"hana"', '"example":"1","read_rule":"1"', "compute")),
    ("a time of reading on an example of another kind",
     _sees('"read_at":"2026-11-16"', '"example":"1","read_rule":"1"', "compute")),
    ("an example of the kind sees with an action", _sees('"action":{"facts":[]}')),
    ("an example of the kind sees with a message", _sees('"message":{"text":"{}"}')),
    ("a time of reading that is no time", _sees('"read_at":"today"')),
    ("several readers", _sees('"reader":["hana","ani"]')),
    ("a message not sent that states its fields",
     _sees('"result":{"closed":[["a"]],"fields":{"a":{"text":"x"}}}',
           '"example":"1","outgoing_mapping":"1","read_rule":"1"', "message_out")),
    ("a message not sent that states its address",
     _sees('"result":{"closed":[["a"]],"address":{"text":"x"}}',
           '"example":"1","outgoing_mapping":"1","read_rule":"1"', "message_out")),
    ("closed parts with no member",
     _sees('"result":{"closed":[]}', '"example":"1","outgoing_mapping":"1","read_rule":"1"', "message_out")),
    ("a closed part written as text with a dot",
     _sees('"result":{"closed":["results.patient"]}', '"example":"1","outgoing_mapping":"1","read_rule":"1"',
           "message_out")),
    ("a closed part named twice",
     _sees('"result":{"closed":[["a"],["a"]]}', '"example":"1","outgoing_mapping":"1","read_rule":"1"',
           "message_out")),
    ("a closed part on a message in",
     _sees('"result":{"closed":[["a"]]}', '"example":"1","incoming_mapping":"1","read_rule":"1"', "message_in")),
    ("the form read_rule used and not stated", _card('{"form":"read_rule"}', '"example":"1"')),
    ("an example of the kind sees, its form not stated", _sees('"reader":"hana"', '"example":"1"')),
    ("closed parts of a message, the form not stated",
     _sees('"result":{"closed":[["a"]]}', '"example":"1","outgoing_mapping":"1"', "message_out")),
    ("a condition, the form formula not stated",
     _card('{"form":"read_rule","condition":' + READER + '}', '"read_rule":"1"')),
]
HALF_DONE = _card('{"form":"read_rule","label":{"en":"Not done"},"applies_to":{}}', '"read_rule":"1"')


# --- The run ---------------------------------------------------------------

def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    X.install()
    rng = random.Random(20261116)
    count, different = collections.Counter(), collections.Counter()
    docs = {}
    for f in SAMPLES:
        doc = D.load(f.read_text(encoding="utf-8"))
        docs[doc["module"]] = doc
        count["documents"] += 1
        for c in doc["content"].values():
            if c["form"] == "read_rule":
                count["read rules"] += 1
                count["read rules that close"] += "closes" in c
                count["read rules that name properties"] += "properties" in c.get("applies_to", {})
            if c["form"] == "example" and c.get("kind") in ("sees", "message_out"):
                count["examples: " + c["kind"]] += 1
        # V1
        bad = D.check(doc)
        different["V1. not well formed"] += bool(bad)
        for p in bad[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        # V2
        other = json.dumps(shuffled(doc, rng), indent=rng.choice([None, 1, 7]), ensure_ascii=rng.choice([True, False]))
        different["V2. fingerprint differs in another writing"] += (
            D.fingerprint(D.load(other)) != D.fingerprint(doc)
            or D.fingerprint(D.load(D.pretty(doc))) != D.fingerprint(doc))
        # V9
        try:
            N.module(doc)
            different["V9. written back, though it cannot be"] += 1
        except N.CannotWrite:
            different["V9. written back, though it cannot be"] += 0

    sets = {title: [docs[m] for m in modules] for title, modules in SETS}
    assert sorted(m for _, modules in SETS for m in modules) == sorted(docs), "a sample is in no set"
    for title, members in sets.items():
        count["sets of modules"] += 1
        # V3, V4
        asked = collections.Counter()
        for (module, name), found in problems(members, count=asked).items():
            kind = docs[module]["content"][name]["kind"]
            key = ("V3. an answer is not what its example states" if kind == "sees"
                   else "V4. a message is not what its example states")
            different[key] += bool(found)
            for p in found:
                print(f"  {key[:2]} {module} {name}: {p}")
        for k, n in asked.items():
            head = "V4. " if k.startswith(("fields", "messages")) else "" if k.startswith("conditions") else "V3. "
            count[head + k] += n
        # V5
        try:
            shown = Installed(members).at_installing()
        except Problem as p:
            shown = {"problem": str(p)}
        for what, expected in AT_INSTALLING[title].items():
            count["V5. " + what] += len(expected)
            if shown.get(what) != expected:
                different["V5. not as expected at installing"] += 1
                print(f"  V5 {title}: {what}: {shown.get(what)}")
        # V6
        proved = collections.defaultdict(list)
        for rule, what, changed in rule_faults(members):
            hit = caught(changed)
            proved[rule].append((what, hit))
        for rule, tried in proved.items():
            count["V6. read rules tried"] += 1
            count["V6. changes of a rule tried"] += len(tried)
            if rule in DEAD:
                count["V6. dead rules, as expected"] += 1
                if any(hit for what, hit in tried if what == "dropped"):
                    different["V6. a rule is not proved by an example"] += 1
                    print(f"  V6 {rule[0]} {rule[1]}: expected to be dead, and an example sees it dropped")
                continue
            for what, hit in tried:
                if not hit:
                    different["V6. a rule is not proved by an example"] += 1
                    print(f"  V6 {rule[0]} {rule[1]}: {what}, and no example fails")
    for key in ("V3. an answer is not what its example states", "V4. a message is not what its example states",
                "V5. not as expected at installing", "V6. a rule is not proved by an example"):
        different[key] += 0
    # V7
    for title, what, plant in FAULTS:
        count["V7. faults planted by hand"] += 1
        if plant is None:                      # the same documents, the module not the organisation's
            hit = caught(sets[title], own=frozenset())
        else:
            changed = copy.deepcopy(sets[title])
            plant(changed)
            assert [D.canonical(d) for d in changed] != [D.canonical(d) for d in sets[title]], what
            hit = caught(changed)
        if not hit:
            different["V7. fault not caught"] += 1
            print(f"  NOT CAUGHT {title}: {what}")
    for title, members in sets.items():
        for i, d in enumerate(members):
            for name, c in d["content"].items():
                if c["form"] != "example" or c.get("kind") != "sees":
                    continue
                for k, q in enumerate(c["questions"]):
                    changed = copy.deepcopy(members)
                    changed[i]["content"][name]["questions"][k]["result"] = (
                        {"closed": "no_opening"} if "visible" in q["result"] else {"visible": True})
                    count["V7. answers stated the other way"] += 1
                    if not caught(changed):
                        different["V7. fault not caught"] += 1
                        print(f"  NOT CAUGHT {d['module']} {name}: question {k + 1} stated the other way")
                    if "visible" in q["result"]:
                        continue
                    # D-181: an answer closed for another reason than the example states fails.
                    other = {"closed": "not_there"} if q["result"] == {"closed": "no_opening"} else {"closed": "no_opening"}
                    changed = copy.deepcopy(members)
                    changed[i]["content"][name]["questions"][k]["result"] = other
                    count["V7. reasons of a closed answer changed"] += 1
                    if not caught(changed):
                        different["V7. fault not caught"] += 1
                        print(f"  NOT CAUGHT {d['module']} {name}: question {k + 1} with another reason")
    for title, what, options in STAND_IN:
        count["V7. readings of the stand-in turned the other way"] += 1
        if not caught(sets[title], options):
            different["V7. fault not caught"] += 1
            print(f"  NOT CAUGHT {title}: {what}")
    different["V7. fault not caught"] += 0
    # V8
    for what, text in NOT_WELL_FORMED:
        try:
            refused = bool(D.check(D.load(text)))
        except D.DocumentError:
            refused = True
        count["V8. not well formed, tried"] += 1
        different["V8. not well formed, yet accepted"] += not refused
        if not refused:
            print(f"  ACCEPTED: {what}")
    different["V8. half-done draft refused"] = int(bool(D.check(D.load(HALF_DONE))))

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
