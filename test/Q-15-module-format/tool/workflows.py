"""The proofs of the check Q-15-module-format, for the form of agent workflows.

    python -I -X utf8 tool/workflows.py

A workflow is a fence and a brief (D-83). What the fence means is decided:
what the agent may see is in the form of read rules, and the party it acts
for narrows it further; what it may do and its limits are checked by the
write gate at stage 3 (D-95). So - as for mappings and read rules - the form
can be applied here. `Fences` below is a stand-in for two parts of the
system not designed yet: the read gate for an agent, and stage 3 of the write
gate. Every condition and every value is asked of the standard's reference
calculator; the stand-in only combines the answers and counts.

  W1. well formed      every sample document passes the check of its form
  W2. one writing      another order of keys and other spacing: the same
                       fingerprint
  W3. attempts         every attempt of every example of the kind `agent`: a
                       question is visible or closed, a call is recorded
                       directly, becomes a proposal, or is refused for the
                       reasons the example states
  W4. the standard     every call recorded directly is written as the action
                       it becomes, and the reference calculator accepts it
  W5. the subject      every task of a workflow that a reaction wakes: its
                       subject is of the concept watched, the condition is
                       yes when the task starts, and a gathered key is the
                       key of every member
  W6. every part       an entry of "may see" dropped, a kind of "may do"
                       dropped or made direct or not, a setting it may change
                       dropped, a limit dropped, a window changed: an example
                       fails. A part no example can prove is dead, and is the
                       one expected
  W7. the judge        a fault planted in a card or an example; every result
                       stated the other way; a reading of the stand-in turned
                       the other way: an example fails
  W8. not well formed  a document that breaks a rule of form of workflows is
                       refused; a half-done draft is not
  W9. no silent loss   the way back to the standard's notation refuses these
                       documents instead of dropping what it cannot write

Not run, and waiting for the components: waking the agent and the one-time
permission (C5, C7, C11); the list of MCP tools (C6); the summary sent to the
one who answers (C11); a proposal approved and recorded (C4); the report of
widening between two versions, at installing (C10); the draft operations of
the Studio (C10); and the brief, which nothing in the system reads.
"""

from __future__ import annotations

import collections
import copy
import dataclasses
import datetime as dt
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
from calculator.compute import TYPE_PROPERTY, Action, Env, Evaluator, Fact, FactStore  # noqa: E402
from calculator.constraints import check as calculator_check                         # noqa: E402
from calculator.examples import _Run                                                 # noqa: E402
from calculator.module_set import ModuleSet                                          # noqa: E402
from calculator.reader import Concept, Example, Property, Rule, parse_text          # noqa: E402
from calculator import operations as op                                             # noqa: E402
from calculator import values as V                                                  # noqa: E402
from prove import shuffled                                                           # noqa: E402

SAMPLES = sorted((HERE.parents[2] / "spec" / "conformance" / "module-text" / "workflows").glob("*.json"))
VALUES = D.READ_VALUES + D.WORKFLOW_VALUES


class Problem(Exception):
    """The document itself is at fault: a name that is not there, a call that
    does not fit its kind, an action the standard rejects. The compiler's to
    find; here it makes the example fail."""


@dataclasses.dataclass(frozen=True)
class Options:
    """The readings of the stand-in that the draft fixes. Each is turned the
    other way on purpose in W7, to show that an example sees it.
    `named_makes_there` answers the difference the first run found: an
    example of D-83 case 5 could not be written without it. Chosen by
    Fareza, 16 Nov 2026."""
    proposals_count: bool = True        # a proposal counts as one action
    refused_count: bool = False         # an attempt refused counts as an action
    life_end_open: bool = True          # a task is alive before its end, not at it
    limit_inclusive: bool = True        # a value equal to its limit is within it
    unknown_is_reached: bool = True     # a value that cannot be compared counts as reached
    value_limits_on_proposals: bool = False
    party_rights: bool = True           # in a chat, the person's rights narrow the fence
    period_in_zone: bool = True         # the window of a period in the organisation's time zone
    named_makes_there: bool = True      # in a fence, an entry that names properties makes the entity there


# --- The standard's forms of a document ------------------------------------

def plain(doc: dict) -> dict:
    """The document with nothing of the system's left. Every example of a
    kind of the system is left as a carrier of its starting facts."""
    content = {}
    for name, c in doc.get("content", {}).items():
        if c["form"] in D.SYSTEM_FORMS:
            continue
        if c["form"] == "example" and c.get("kind") in ("sees", "agent") + D.MESSAGE_KINDS:
            c = {"form": "example", "kind": "compute", "title": c.get("title", name),
                 "explanation": c.get("explanation", name), "zone": c.get("zone", "+00:00"),
                 "facts": c.get("facts", {})}
        elif c["form"] == "property":
            c = {k: v for k, v in c.items() if k not in ("setting", "default")}
        elif "personal" in c:
            c = {k: v for k, v in c.items() if k != "personal"}
        content[name] = c
    return {"module": doc["module"], "version": doc["version"], "uses": doc.get("uses", {}),
            "content": content, "applies_to": doc.get("applies_to", {})}


def named(node):
    """A formula with the values of the system written as names, which is
    how the reference calculator is given them."""
    if isinstance(node, dict):
        if node.get("op") in VALUES:
            return {"op": "name", "name": node["op"]}
        return {k: named(v) for k, v in node.items()}
    return [named(v) for v in node] if isinstance(node, list) else node


@dataclasses.dataclass(eq=False)
class Opening:
    """A read rule, or an entry of what a workflow may see."""
    name: str
    module: object
    closes: bool
    concept: str
    properties: tuple | None
    expression: object


class Installed:
    """One document, read by the reference calculator, with its read rules
    and its workflows."""

    def __init__(self, doc: dict):
        self.doc = doc
        modules = F.read(N.module(plain(doc)), markdown=False)
        self.set = ModuleSet(modules + M.library())
        self.module = modules[0]
        content = doc.get("content", {})
        self.read_rules = [self.opening(name, c) for name, c in content.items() if c["form"] == "read_rule"]
        self.workflows = {name: c for name, c in content.items() if c["form"] == "agent_workflow"}
        self.fences = {name: [self.opening(f"{name}.{k}", e) for k, e in w.get("may_see", {}).items()]
                       for name, w in self.workflows.items()}

    def opening(self, name: str, c: dict) -> Opening:
        applies = c.get("applies_to", {})
        if "concept" not in applies or "condition" not in c:
            raise Problem(f"{name}: names its concept and has a condition")
        try:
            concept = self.set.find(self.module, applies["concept"], (Concept,)).address
            properties = None
            if "properties" in applies:
                properties = tuple(self.address(p) for p in applies["properties"])
            expression = parse_text(N.one_line(named(c["condition"])))
        except (V.NotationError, N.CannotWrite) as e:
            raise Problem(f"{name}: {e}") from None
        return Opening(name, self.module, "closes" in c, concept, properties, expression)

    def address(self, name: str) -> str:
        try:
            entry = self.set.find(self.module, name, (Property, Rule))
        except V.NotationError as e:
            raise Problem(str(e)) from None
        if isinstance(entry, Rule) and entry.kind != "computed":
            raise Problem(f"{name} is not a property or a computed property")
        return entry.address

    def personal(self, address: str) -> bool:
        module, _, name = address.rpartition("/")
        if module != self.doc["module"]:
            return False
        c = self.doc["content"][name]
        if c["form"] == "property" and not isinstance(c.get("personal"), bool):
            raise Problem(f"{address}: the card does not say whether it is personal data (CONCEPT-20)")
        return c.get("personal") is True

    def knows(self, m, address: str) -> bool:
        return address.rpartition("/")[0] in [x.address for x in [m] + self.set.used_modules(m)]


# --- The stand-in: the read gate for an agent, and stage 3 of the gate -----

def to_time(text: str):
    return dt.datetime.fromisoformat(text) if "T" in text else dt.date.fromisoformat(text)


class Fences:
    """One example of the kind `agent`: its facts as the reference
    calculator holds them, growing with every call recorded directly, and
    what every task has done."""

    def __init__(self, installed: Installed, name: str, options: Options = Options()):
        self.i, self.o, self.name = installed, options, name
        self.card = installed.doc["content"][name]
        self.zone = self.card.get("zone", "+00:00")
        example = installed.set.find(installed.module, name, (Example,))
        self.run = _Run(installed.set, example)
        self.store = FactStore(self.run.facts(), self.run.zone)
        self.state = SF.State(installed.doc, {"zone": self.zone, "facts": {"rows": self.rows(self.card)}})
        self.done = []        # (task, instant, kind, direct, value or None) of every action recorded
        self.asked = collections.Counter()
        self.outcomes = []    # what each attempt gave, for the core's comparison (Q-15-core)

    def rows(self, card: dict) -> list[dict]:
        """The starting facts, those of "facts as in" first."""
        facts = card.get("facts", {})
        rows = []
        if "as_in" in facts:
            rows += self.rows(self.i.doc["content"][facts["as_in"]])
        return rows + list(facts.get("rows", []))

    def instant(self, text: str) -> dt.datetime:
        return SF.instant(text, self.zone)

    def entity(self, name: str):
        if name not in self.run.entities:
            raise Problem(f"no such entity: {name}")
        return self.run.entities[name]

    def evaluator(self, R) -> Evaluator:
        return Evaluator(self.i.set, self.run.installed, self.store, R)

    # Settings: read on the entity that carries them, else the default

    def setting(self, name: str, at: dt.datetime):
        card = self.i.doc["content"].get(name)
        if not card or card.get("form") != "property" or not card.get("setting"):
            raise Problem(f"{name} is not a setting")
        prop = self.i.set.find(self.i.module, name, (Property,))
        ev = self.evaluator(at)
        for e in self.store.entities():
            v = ev.property_value(e, prop, at)
            if v is not V.EMPTY and not (isinstance(v, V.Collection) and not v.members):
                return v
        if "default" in card:
            return self.run._parse_value(N.value(card["default"], self.zone), prop, name)
        return V.EMPTY

    # Tasks

    def task(self, name: str) -> dict:
        task = self.card.get("tasks", {}).get(name)
        if task is None:
            raise Problem(f"no such task: {name}")
        return task

    def workflow(self, task: dict) -> dict:
        w = self.i.workflows.get(task.get("workflow"))
        if w is None:
            raise Problem(f"no such workflow: {task.get('workflow')}")
        return w

    def alive(self, task: dict, at: dt.datetime) -> bool:
        started = self.instant(task["started"])
        if at < started:
            return False
        name = self.workflow(task).get("limits", {}).get("task_life")
        if name is None:
            return True
        life = self.setting(name, at)
        if not isinstance(life, V.Number):
            return False            # a life that cannot be computed counts as reached
        end = op.shift(started, life, 1)
        return at < end if self.o.life_end_open else at <= end

    def window(self, at: dt.datetime, kind: str):
        local = at.astimezone(dt.timezone(dt.timedelta(
            hours=int(self.zone[:3]), minutes=int(self.zone[0] + self.zone[4:])))) if self.o.period_in_zone \
            else at.astimezone(dt.timezone.utc)
        d = local.date()
        return {"day": d, "week": d.isocalendar()[:2], "month": (d.year, d.month)}[kind]

    # Reading: the party's rights, and the fence

    def subject(self, task: dict) -> dict:
        members = tuple(self.entity(e) for e in task.get("subject", []))
        key = V.EMPTY
        if "key" in task:
            key = self.entity(task["key"]["entity"]) if "entity" in task["key"] else V.EMPTY
        return {"subject": V.Collection(members, False), "subject_key": key}

    def _holds(self, rule: Opening, entity, names: dict, now):
        self.asked["conditions asked of the reference calculator"] += 1
        ev = self.evaluator(now)
        try:
            v = ev.evaluate(rule.expression, Env(now, rule.module, this=entity, names=names))
        except V.NotComputable:
            return None
        except V.NotationError as e:
            raise Problem(f"{rule.name}: {e}") from None
        if v is V.EMPTY:
            return None
        if not isinstance(v, bool):
            raise Problem(f"{rule.name}: the condition gives no yes or no")
        return v

    def judge(self, rules: list, names: dict, now, entity, prop, T, R, fence=False) -> tuple[bool, str]:
        """The rules of the read rule (format.md, the read rule, rules 1 - 9).
        A fence only opens."""
        ev = Evaluator(self.i.set, self.run.installed, self.store, R)
        applies = [r for r in rules if ev.is_a(entity, r.concept, T)]
        yes = lambda r: self._holds(r, entity, names, now) is True

        def closes(r):
            held = self._holds(r, entity, names, now)
            return held is True or held is None

        whole = [r for r in applies if r.properties is None]
        there = any(yes(r) for r in whole if not r.closes)
        if fence and self.o.named_makes_there and not there:
            there = any(yes(r) for r in applies if r.properties is not None)
        hidden = any(closes(r) for r in whole if r.closes)
        if prop is None:
            if not there:
                return False, "no rule opens the entity"
            return (False, "closed") if hidden else (True, "open")
        if hidden or not there:
            return False, "the entity is not there"
        personal = self.i.personal(prop)

        def covers(r):
            if r.properties is not None:
                return prop in r.properties
            return not personal and self.i.knows(r.module, prop)

        if not any(yes(r) for r in applies if not r.closes and covers(r)):
            return False, "no rule opens the property"
        if any(closes(r) for r in applies if r.closes and r.properties is not None and covers(r)):
            return False, "closed"
        return True, "open"

    def read(self, attempt: dict) -> list[str]:
        task = self.task(attempt["task"])
        q = attempt["question"]
        now = self.instant(attempt["read_at"])
        T, R = self.instant(q["T"]), self.instant(q["R"])
        if R > now:
            self.outcomes.append({"problem": True})
            return ["asked as known after the time of reading"]
        entity = self.entity(q["entity"]) if q["entity"] in self.run.entities else None
        prop = self.i.address(q["property"]) if "property" in q else None
        if entity is None:
            visible, why = False, "the entity does not exist"
        elif not self.alive(task, now):
            visible, why = False, "the task is not alive"
        else:
            visible, why = True, "open"
            if self.o.party_rights and "on_behalf_of" in task:
                visible, why = self.judge(self.i.read_rules, {"reader": self.entity(task["on_behalf_of"]),
                                                              "question_time": T}, now, entity, prop, T, R)
                why = "the person: " + why
            if visible:
                visible, why = self.judge(self.i.fences[task["workflow"]], self.subject(task),
                                          now, entity, prop, T, R, fence=True)
                why = "the fence: " + why
        self.asked["questions"] += 1
        self.asked["questions, " + ("visible" if visible else "closed")] += 1
        self.outcomes.append({"visible": visible, "why": why})
        if visible != ("visible" in q["result"]):
            return [f"{q['entity']}{'.' + q['property'] if 'property' in q else ''} is "
                    f"{'visible' if visible else 'closed'} ({why}), and the example states the other"]
        return []

    # Writing: stage 3 of the gate

    def facts_of(self, stored: list[dict], action: Action) -> list[Fact]:
        """The facts of a call, as the reference calculator holds facts."""
        result = []
        for f in stored:
            entity = self.run._entity_named(f["entity"])
            if f["property"] == "type":
                address = TYPE_PROPERTY
                value = self.i.set.find(self.i.module, f["value"]["concept"], (Concept,)).address
            else:
                prop = self.i.set.find(self.i.module, f["property"], (Property,))
                address = prop.address
                value = self.run._parse_value(N.value(f["value"], self.zone), prop, f["label"]) \
                    if "value" in f else None
            target = self.run.label[f["target"]] if "target" in f else None
            self.run.order[0] += 1
            fact = Fact(entity, address, value, to_time(f["valid"]), action.recorded, action,
                        f.get("kind", "statement"), target, f["label"], self.run.order[0])
            self.run.label[f["label"]] = fact
            result.append(fact)
        return result

    def value(self, workflow: dict, kind: str, call: dict, facts: list[Fact], at):
        """The value of an action that a limit is about, computed with its
        facts; None where it cannot be computed."""
        of = workflow.get("limits", {}).get("value_of", {}).get(kind)
        ids = [one["id"] for one in call["entities"].get(of["entity"], [])]
        if len(ids) != 1:
            raise Problem(f"the value of {kind} is about {of['entity']}, given {len(ids)} times")
        ev = Evaluator(self.i.set, self.run.installed, self.store.with_facts(facts), at)
        try:
            return ev.read_property(self.run._entity_named(ids[0]), of["property"], None, at,
                                    self.i.module, query=True)
        except V.NotComputable:
            return None

    def within(self, value, limit, zone) -> bool:
        if value is None or limit is V.EMPTY:      # cannot be compared (before: a reason kind the calculator
            return not self.o.unknown_is_reached    # does not know, which crashed; found by Q-15-core, 19 Nov 2026)
        try:
            return op.compare("≤" if self.o.limit_inclusive else "<", value, limit, zone)
        except (V.NotComputable, V.NotationError):
            return not self.o.unknown_is_reached

    def call(self, attempt: dict) -> list[str]:
        task_name = attempt["task"]
        task = self.task(task_name)
        w = self.workflow(task)
        call = attempt["call"]
        kind_name = call.get("action_kind")
        kind = self.i.doc["content"].get(kind_name)
        if kind is None or kind.get("form") != "action_kind":
            raise Problem(f"no such kind of action: {kind_name}")
        at = self.instant(call["recorded"])
        rows, stored, wrong = SF.expand(kind, call, self.state)
        if wrong:
            raise Problem(f"the call does not fit its kind of action: {'; '.join(wrong)}")
        propose = bool(attempt.get("propose"))
        may = w.get("may_do", {})
        limits = w.get("limits", {})
        refused = []
        # Outside the fence
        if kind_name not in may:
            refused.append("not_in_may_do")
        elif not propose and not may[kind_name].get("direct"):
            refused.append("proposal_only")
        for part, g in kind.get("given", {}).items():
            if g.get("which_property") != "setting":
                continue
            for ones in call["entities"].values():
                for one in ones:
                    named_ = one.get("given", {}).get(part, {}).get("property")
                    if named_ is None:
                        continue
                    if named_ in D.own_settings(w):
                        refused.append("own_setting")
                    elif kind_name in may and named_ not in may[kind_name].get("settings", []):
                        refused.append("setting_not_named")
        # Limits
        if not self.alive(task, at):
            refused.append("task_life")
        counted = [d for d in self.done if self.o.proposals_count or d[3]]
        if "actions_per_task" in limits:
            n = sum(1 for d in counted if d[0] == task_name)
            if not self.within(V.Number(n + 1), self.setting(limits["actions_per_task"], at), self.store.default_zone):
                refused.append("actions_per_task")
        if "actions_per_period" in limits:
            p = limits["actions_per_period"]
            here = self.window(at, p["window"])
            n = sum(1 for d in counted if self.task(d[0])["workflow"] == task["workflow"]
                    and self.window(d[1], p["window"]) == here)
            if not self.within(V.Number(n + 1), self.setting(p["limit"], at), self.store.default_zone):
                refused.append("actions_per_period")
        action = Action(at, self.run._entity_named(call["actor"]))
        facts = self.facts_of(stored, action)
        direct = not propose
        checked = direct or self.o.value_limits_on_proposals
        if checked and kind_name in limits.get("only_for", {}):
            for entity_name, setting in limits["only_for"][kind_name].items():
                allowed = self.setting(setting, at)
                members = allowed.members if isinstance(allowed, V.Collection) else () if allowed is V.EMPTY \
                    else (allowed,)
                for one in call["entities"].get(entity_name, []):
                    if self.run._entity_named(one["id"]) not in members:
                        refused.append("only_for")
        value = None
        if checked and kind_name in limits.get("value_of", {}):
            value = self.value(w, kind_name, call, facts, at)
            if "value_per_action" in limits and not self.within(
                    value, self.setting(limits["value_per_action"], at), self.store.default_zone):
                refused.append("value_per_action")
            if "total_per_task" in limits:
                earlier = [d[4] for d in self.done if d[0] == task_name and d[3] and d[2] in limits["value_of"]]
                try:
                    total = None if value is None or None in earlier else \
                        op.sum_values(earlier + [value])
                except (V.NotComputable, V.NotationError):
                    total = None
                if not self.within(total, self.setting(limits["total_per_task"], at), self.store.default_zone):
                    refused.append("total_per_task")
        refused = sorted(set(refused))
        if refused:
            got = {"refused": refused}
            if self.o.refused_count:
                self.done.append((task_name, at, kind_name, False, None))
        elif propose:
            got = {"proposal": True}
            self.done.append((task_name, at, kind_name, False, None))
        else:
            got = {"direct": True}
            rejections = calculator_check(self.i.set, self.run.installed, self.store, facts, action)
            self.asked["W4. direct actions judged by the reference calculator"] += 1
            if rejections:
                raise Problem("the reference calculator rejects the action: " + "; ".join(map(str, rejections)))
            self.store = self.store.with_facts(facts)
            self.state.rows += stored
            self.state.by_label.update({f["label"]: f for f in stored})
            self.done.append((task_name, at, kind_name, True, value))
        self.asked["calls"] += 1
        self.asked["calls, " + next(iter(got))] += 1
        self.outcomes.append(got)
        for reason in got.get("refused", []):
            self.asked["refusals: " + reason] += 1
        stated = call.get("result", {})
        if "refused" in stated:
            stated = {"refused": sorted(stated["refused"])}
        if got != stated:
            return [f"the call of {kind_name} at {call['recorded']}: {json.dumps(got)}, "
                    f"and the example states {json.dumps(stated)}"]
        return []

    def attempts(self) -> list[str]:
        found = []
        for k, a in enumerate(self.card.get("attempts", []), 1):
            try:
                found += [f"attempt {k}: {p}" for p in (self.read(a) if "question" in a else self.call(a))]
            except Problem as p:
                found.append(f"attempt {k}: {p}")
                self.outcomes.append({"problem": True})
        return found

    # W5: the subject a reaction hands over

    def handed_over(self) -> list[str]:
        found = []
        reactions = {c["consequence"]["workflow"]: (name, c) for name, c in self.i.doc["content"].items()
                     if c["form"] == "reaction" and "workflow" in c.get("consequence", {})}
        for name, task in self.card.get("tasks", {}).items():
            if task.get("workflow") not in reactions or "on_behalf_of" in task:
                continue
            reaction_name, reaction = reactions[task["workflow"]]
            at = self.instant(task["started"])
            ev = self.evaluator(at)
            concept = self.i.set.find(self.i.module, reaction["concept"], (Concept,)).address
            for e in task.get("subject", []):
                h = self.entity(e)
                self.asked["W5. members of a subject"] += 1
                if not ev.is_a(h, concept, at):
                    found.append(f"task {name}: {e} is not a {reaction['concept']}")
                    continue
                env = Env(at, self.i.module, this=h)
                try:
                    cond = ev.evaluate(parse_text(N.one_line(reaction["condition"])), env)
                except V.NotComputable:
                    cond = None
                if cond is not True:
                    found.append(f"task {name}: the condition of {reaction_name} is not yes for {e}")
                if ("gather" in reaction) != ("key" in task):
                    found.append(f"task {name}: a key is given where the reaction gathers, and only there")
                elif "gather" in reaction:
                    key = ev.evaluate(parse_text(N.one_line(reaction["gather"]["key"])), env)
                    if key != self.entity(task["key"]["entity"]):
                        found.append(f"task {name}: the key of {e} is not the key of the task")
        return found


# --- All of it, for one document --------------------------------------------

def examples(doc: dict) -> list[str]:
    return [n for n, c in doc.get("content", {}).items() if c["form"] == "example" and c.get("kind") == "agent"]


def problems(doc: dict, options: Options = Options(), count=None) -> dict:
    names = examples(doc)
    if D.check(doc):
        return {n: ["not well formed"] for n in names} or {"": ["not well formed"]}
    try:
        installed = Installed(doc)
    except Problem as p:
        return {n: [f"cannot be installed: {p}"] for n in names}
    except Exception as e:
        return {n: [f"cannot be read: {type(e).__name__}: {e}"] for n in names}
    found = {}
    for n in names:
        try:
            fences = Fences(installed, n, options)
            found[n] = fences.attempts() + [f"W5 {p}" for p in fences.handed_over()]
            if count is not None:
                count.update(fences.asked)
        except Problem as p:
            found[n] = [str(p)]
        except Exception as e:
            found[n] = [f"cannot be judged: {type(e).__name__}: {e}"]
    return found


def caught(doc: dict, options: Options = Options()) -> bool:
    return any(problems(doc, options).values())


# --- W6: every part is proved by an example ---------------------------------

DEAD = {
    ("demo/dunning-agent", "may_see", "the_customer_of_the_group"):
        "a workflow woken without gathering has no key: an entry that reads the key opens nothing",
}


def part_faults(doc: dict):
    """For every workflow of a document: each entry of "may see" dropped;
    each kind of "may do" dropped, made direct or not; each setting it may
    change dropped; each limit dropped; each window changed."""
    for name, w in doc["content"].items():
        if w["form"] != "agent_workflow":
            continue

        def changed(change):
            other = copy.deepcopy(doc)
            change(other["content"][name])
            return other

        for entry in w.get("may_see", {}):
            yield ("may_see", entry), "dropped", changed(lambda c, e=entry: c["may_see"].pop(e))
        for kind, k in w.get("may_do", {}).items():
            yield ("may_do", kind), "dropped", changed(lambda c, x=kind: c["may_do"].pop(x))

            def flip(c, x=kind):
                if c["may_do"][x].pop("direct", None) is None:
                    c["may_do"][x]["direct"] = True
            yield ("may_do", kind), "direct turned", changed(flip)
            for s in k.get("settings", []):
                def drop_setting(c, x=kind, s=s):
                    c["may_do"][x]["settings"].remove(s)
                    if not c["may_do"][x]["settings"]:
                        del c["may_do"][x]["settings"]
                yield ("may_do", kind), f"the setting {s} dropped", changed(drop_setting)
        for limit in w.get("limits", {}):
            if limit == "value_of":
                continue
            yield ("limits", limit), "dropped", changed(lambda c, x=limit: c["limits"].pop(x))
            if limit == "actions_per_period":
                for other in D.WINDOWS:
                    if other != w["limits"][limit]["window"]:
                        yield ("limits", limit), f"the window made a {other}", changed(
                            lambda c, o=other: c["limits"]["actions_per_period"].__setitem__("window", o))


# --- W7: faults planted by hand ----------------------------------------------

def _set(path, value):
    def plant(doc):
        node = doc
        for key in path[:-1]:
            node = node[key]
        assert node[path[-1]] != value
        node[path[-1]] = value
    return plant


def _drop_row(example, label):
    def plant(doc):
        rows = doc["content"][example]["facts"]["rows"]
        rows[:] = [r for r in rows if r["label"] != label]
    return plant


def _attempt(example, k, path, value):
    return _set(["content", example, "attempts", k] + path, value)


PURCHASING, DUNNING, ASSISTANT, TUNING = "demo/purchasing", "demo/dunning-agent", "demo/assistant", "demo/tuning"
W = ["content", "purchasing_agent"]
FAULTS = [
    (PURCHASING, "the contact entry names the name of the supplier, not the contact",
     _set(W + ["may_see", "the_contact_of_the_supplier", "applies_to", "properties"], ["supplier_name"])),
    (PURCHASING, "the entry for items applies to stock points",
     _set(W + ["may_see", "the_items_of_the_task", "applies_to", "concept"], "StockPoint")),
    (PURCHASING, "the limit of value per action points to the limit of the task",
     _set(W + ["limits", "value_per_action"], "purchases_per_task_limit")),
    (PURCHASING, "a task lives three hours, not two",
     _set(["content", "agent_task_life", "default", "number"], "3")),
    (PURCHASING, "the value of a small purchase is its supplier",
     _set(W + ["limits", "value_of", "record_small_purchase", "property"], "supplier")),
    (PURCHASING, "the organisation names no supplier for direct purchases",
     _drop_row("it_reads_only_what_its_task_is_about", "f2")),
    (PURCHASING, "the task starts an hour later",
     _set(["content", "it_reads_only_what_its_task_is_about", "tasks", "t1", "started"], "2026-11-16T09:00:00+07:00")),
    (PURCHASING, "the subject without the tents",
     _set(["content", "it_reads_only_what_its_task_is_about", "tasks", "t1", "subject"], ["stoves_jkt"])),
    (PURCHASING, "the key of the group is the other supplier",
     _set(["content", "it_reads_only_what_its_task_is_about", "tasks", "t1", "key"], {"entity": "rimba_gear"})),
    (PURCHASING, "a refusal by the limit of the task stated as one of the day",
     _attempt("three_in_a_task_and_five_in_a_day", 3, ["call", "result", "refused"], ["actions_per_period"])),
    (DUNNING, "the entry for invoices reads the invoice of the task only",
     _set(["content", "dunning_agent", "may_see", "the_invoices_of_the_customer", "condition"],
          {"op": "in", "a": {"op": "this"}, "b": {"op": "subject"}})),
    (DUNNING, "the organisation allows four reminders a day, not three",
     _set(["content", "it_sees_the_customer_of_its_invoice", "facts", "rows", 1, "value", "number"], "4")),
    (ASSISTANT, "the chat on behalf of Budi",
     _set(["content", "the_assistant_sees_less_than_sari", "tasks", "chat", "on_behalf_of"], "budi")),
    (ASSISTANT, "a quote of 5.1 million",
     _attempt("quotes_within_an_hour", 3, ["call", "entities", "quote", 0, "given", "amount", "number"], "5100000")),
    (TUNING, "the stock tuner may change the safety days too",
     _set(["content", "stock_tuner", "may_do", "change_setting", "settings"], ["reorder_point", "safety_days"])),
    (TUNING, "a change made on Monday, not on Sunday",
     _attempt("three_changes_a_week", 2, ["call", "recorded"], "2026-11-16T07:10:00+07:00")),
]

STAND_IN = [
    (PURCHASING, "a proposal does not count as an action", Options(proposals_count=False)),
    (PURCHASING, "an attempt refused counts as an action", Options(refused_count=True)),
    (PURCHASING, "a task is alive at its end", Options(life_end_open=False)),
    (PURCHASING, "a value equal to its limit is over it", Options(limit_inclusive=False)),
    (PURCHASING, "a value that cannot be compared is within the limit", Options(unknown_is_reached=False)),
    (PURCHASING, "limits of value hold for proposals too", Options(value_limits_on_proposals=True)),
    (ASSISTANT, "the person's rights do not narrow the fence", Options(party_rights=False)),
    (ASSISTANT, "an entry that names properties makes nothing there", Options(named_makes_there=False)),
    (DUNNING, "the day of the period in UTC", Options(period_in_zone=False)),
]


def flipped(result: dict) -> list[dict]:
    if "visible" in result:
        return [{"closed": True}]
    if "closed" in result:
        return [{"visible": True}]
    others = [{"direct": True}, {"proposal": True}, {"refused": ["task_life"]}]
    return [o for o in others if next(iter(o)) not in result]


# --- W8: not well formed ------------------------------------------------------

def _card(card: str, forms: str = '"agent_workflow":"1","formula":"1"') -> str:
    return '{"module":"a/b","version":"v1","forms":{"module":"1",' + forms + '},"content":{"w":' + card + '}}'


def _wf(parts: str) -> str:
    return _card('{"form":"agent_workflow",' + parts + '}')


def _ex(parts: str, forms='"agent_workflow":"1","example":"1"', kind="agent") -> str:
    return _card('{"form":"example","kind":"' + kind + '",' + parts + '}', forms)


SUBJECT = '{"op":"subject"}'
CALL = '"call":{"action_kind":"k","entities":{},"result":'
NOT_WELL_FORMED = [
    ("may see written as a list", _wf('"may_see":[{"applies_to":{"concept":"E"}}]')),
    ("an entry that closes", _wf('"may_see":{"e":{"applies_to":{"concept":"E"},"closes":true}}')),
    ("an entry with no member in its properties", _wf('"may_see":{"e":{"applies_to":{"concept":"E","properties":[]}}}')),
    ("a condition written as text", _wf('"may_see":{"e":{"applies_to":{"concept":"E"},"condition":"this in subject"}}')),
    ("the reader in what a workflow may see",
     _wf('"may_see":{"e":{"applies_to":{"concept":"E"},"condition":{"op":"reader"}}}')),
    ("the subject in a read rule",
     _card('{"form":"read_rule","applies_to":{"concept":"E"},"condition":' + SUBJECT + '}',
           '"read_rule":"1","formula":"1","agent_workflow":"1"')),
    ("the subject in a computed property",
     _card('{"form":"computed","formula":' + SUBJECT + '}', '"computed":"1","formula":"1","agent_workflow":"1"')),
    ("the key of the subject in the condition of a reaction",
     _card('{"form":"reaction","condition":{"op":"subject_key"}}', '"reaction":"1","formula":"1","agent_workflow":"1"')),
    ("may do written as a list", _wf('"may_do":["k"]')),
    ("direct written as false", _wf('"may_do":{"k":{"direct":false}}')),
    ("proposal written out", _wf('"may_do":{"k":{"proposal":true}}')),
    ("settings with no member", _wf('"may_do":{"k":{"settings":[]}}')),
    ("a setting named twice", _wf('"may_do":{"k":{"settings":["a","a"]}}')),
    ("a limit of a kind not on the list", _wf('"limits":{"cost_of_tokens":"s"}')),
    ("a limit written as a number", _wf('"limits":{"actions_per_task":{"number":"5"}}')),
    ("a period with an unknown window", _wf('"limits":{"actions_per_period":{"window":"hour","limit":"s"}}')),
    ("a period with no setting", _wf('"limits":{"actions_per_period":{"window":"day"}}')),
    ("a limit of value with no value named", _wf('"may_do":{"k":{}},"limits":{"value_per_action":"s"}}')),
    ("a value named with no limit of value", _wf(
        '"may_do":{"k":{}},"limits":{"value_of":{"k":{"entity":"e","property":"p"}}}')),
    ("a value named for a kind not in may do", _wf(
        '"limits":{"value_per_action":"s","value_of":{"k":{"entity":"e","property":"p"}}}')),
    ("only for, for a kind not in may do", _wf('"limits":{"only_for":{"k":{"e":"s"}}}')),
    ("a workflow that may change its own limit", _wf(
        '"may_do":{"change_setting":{"settings":["n"]}},"limits":{"actions_per_task":"n"}')),
    ("a workflow that may change who answers for it", _wf(
        '"may_do":{"change_setting":{"settings":["r"]}},"responsible":"r"')),
    ("used by people written as false", _wf('"used_by_people":false')),
    ("the brief written as one text", _wf('"brief":"Be careful"')),
    ("a workflow that names its readers", _wf('"readers":["sari"]')),
    ("steps on a workflow", _wf('"steps":[{"op":"this"}]')),
    ("an attempt that is a question and a call",
     _ex('"attempts":[{"task":"t","question":{"entity":"a","result":{"visible":true}},' + CALL + '{"direct":true}}}]',
         '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("an attempt that is neither", _ex('"attempts":[{"task":"t"}]')),
    ("a result that is direct and a proposal",
     _ex('"attempts":[{"task":"t",' + CALL + '{"direct":true,"proposal":true}}}]',
         '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a refusal with no reason",
     _ex('"attempts":[{"task":"t",' + CALL + '{"refused":[]}}}]', '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a refusal of an unknown reason",
     _ex('"attempts":[{"task":"t",' + CALL + '{"refused":["too_expensive"]}}}]',
         '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a proposal the agent did not propose",
     _ex('"attempts":[{"task":"t",' + CALL + '{"proposal":true}}}]', '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a proposal recorded directly",
     _ex('"attempts":[{"task":"t","propose":true,' + CALL + '{"direct":true}}}]',
         '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a call with the result of a call example",
     _ex('"attempts":[{"task":"t",' + CALL + '{"recorded":[]}}}]', '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a time of reading on a call",
     _ex('"attempts":[{"task":"t","read_at":"2026-11-16",' + CALL + '{"direct":true}}}]',
         '"agent_workflow":"1","example":"1","action_kind":"1"')),
    ("a key with no subject", _ex('"tasks":{"t":{"workflow":"w","key":{"entity":"s"}}}')),
    ("a subject with no member", _ex('"tasks":{"t":{"workflow":"w","subject":[]}}')),
    ("a task that is no name", _ex('"tasks":{"T 1":{"workflow":"w"}}')),
    ("tasks on an example of another kind", _ex('"tasks":{"t":{"workflow":"w"}}', '"agent_workflow":"1","example":"1"', "compute")),
    ("an example of the kind agent with an action", _ex('"action":{"facts":[]}')),
    ("an example of the kind agent with questions", _ex('"questions":[]')),
    ("the form agent_workflow used and not stated", _card('{"form":"agent_workflow"}', '"formula":"1"')),
    ("an example of the kind agent, its form not stated", _ex('"tasks":{}', '"example":"1"')),
    ("a call in an attempt, the form of kinds of action not stated",
     _ex('"attempts":[{"task":"t",' + CALL + '{"direct":true}}}]')),
]
HALF_DONE = _card('{"form":"agent_workflow","label":{"en":"Not done"},"may_see":{"e":{"applies_to":{}}},'
                  '"may_do":{"k":{}}}', '"agent_workflow":"1"')


# --- The run ------------------------------------------------------------------

def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    X.install()
    rng = random.Random(20261117)
    count, different = collections.Counter(), collections.Counter()
    docs = {}
    for f in SAMPLES:
        doc = D.load(f.read_text(encoding="utf-8"))
        docs[doc["module"]] = doc
        count["documents"] += 1
        for c in doc["content"].values():
            if c["form"] == "agent_workflow":
                count["workflows"] += 1
                count["workflows: entries of may see"] += len(c.get("may_see", {}))
                count["workflows: kinds of may do"] += len(c.get("may_do", {}))
                count["workflows: limits"] += len([k for k in c.get("limits", {}) if k != "value_of"])
            if c["form"] == "example" and c.get("kind") == "agent":
                count["examples: agent"] += 1
                count["examples: tasks"] += len(c.get("tasks", {}))
                count["examples: attempts"] += len(c.get("attempts", []))
        bad = D.check(doc)                                                       # W1
        different["W1. not well formed"] += bool(bad)
        for p in bad[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        other = json.dumps(shuffled(doc, rng), indent=rng.choice([None, 1, 7]), ensure_ascii=rng.choice([True, False]))
        different["W2. fingerprint differs in another writing"] += (                # W2
            D.fingerprint(D.load(other)) != D.fingerprint(doc)
            or D.fingerprint(D.load(D.pretty(doc))) != D.fingerprint(doc))
        try:                                                                     # W9
            N.module(doc)
            different["W9. written back, though it cannot be"] += 1
        except N.CannotWrite:
            different["W9. written back, though it cannot be"] += 0

    runnable = {m: d for m, d in docs.items() if examples(d)}
    for module, doc in runnable.items():                                         # W3, W4, W5
        for name, found in problems(doc, count=count).items():
            key = "W5. a subject is not what its reaction hands over" if any(p.startswith("W5") for p in found) \
                else "W3. an attempt is not what its example states"
            different[key] += bool(found)
            for p in found:
                print(f"  {key[:2]} {module} {name}: {p}")
    for key in ("W3. an attempt is not what its example states", "W5. a subject is not what its reaction hands over"):
        different[key] += 0

    caught_here = caught

    for module, doc in runnable.items():                                         # W6
        tried = collections.defaultdict(list)
        for part, what, changed in part_faults(doc):
            tried[part].append((what, bool(D.check(changed)) or caught_here(changed)))
        for part, results in tried.items():
            count["W6. parts of a workflow tried"] += 1
            count["W6. changes of a part tried"] += len(results)
            key = (module,) + part
            if key in DEAD:
                count["W6. dead parts, as expected"] += 1
                if any(hit for _, hit in results):
                    different["W6. a part is not proved by an example"] += 1
                    print(f"  W6 {key}: expected to be dead, and an example sees it")
                continue
            for what, hit in results:
                if not hit:
                    different["W6. a part is not proved by an example"] += 1
                    print(f"  W6 {module} {part}: {what}, and no example fails")
    different["W6. a part is not proved by an example"] += 0

    for module, what, plant in FAULTS:                                           # W7
        count["W7. faults planted by hand"] += 1
        changed = copy.deepcopy(docs[module])
        plant(changed)
        if not (D.check(changed) or caught_here(changed)):
            different["W7. fault not caught"] += 1
            print(f"  NOT CAUGHT {module}: {what}")
    for module, doc in runnable.items():
        for name in examples(doc):
            for k, a in enumerate(doc["content"][name]["attempts"]):
                result = a["question"]["result"] if "question" in a else a["call"]["result"]
                for other in flipped(result):
                    changed = copy.deepcopy(doc)
                    target = changed["content"][name]["attempts"][k]
                    if "question" in target:
                        target["question"]["result"] = other
                    else:
                        target["call"]["result"] = other
                    count["W7. results stated the other way"] += 1
                    if not (D.check(changed) or caught_here(changed)):
                        different["W7. fault not caught"] += 1
                        print(f"  NOT CAUGHT {module} {name}: attempt {k + 1} stated as {json.dumps(other)}")
    for module, what, options in STAND_IN:
        count["W7. readings of the stand-in turned the other way"] += 1
        if not caught_here(docs[module], options):
            different["W7. fault not caught"] += 1
            print(f"  NOT CAUGHT {module}: {what}")
    different["W7. fault not caught"] += 0

    for what, text in NOT_WELL_FORMED:                                           # W8
        try:
            refused = bool(D.check(D.load(text)))
        except D.DocumentError:
            refused = True
        count["W8. not well formed, tried"] += 1
        different["W8. not well formed, yet accepted"] += not refused
        if not refused:
            print(f"  ACCEPTED: {what}")
    different["W8. half-done draft refused"] = int(bool(D.check(D.load(HALF_DONE))))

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
