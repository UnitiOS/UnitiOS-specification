"""The proofs of the check Q-15-module-format, for the form of reactions.

    python -I -X utf8 tool/reactions.py

No part of the system runs a reaction yet: the reactions and clock are not
designed, and in the prototype this form is compiled only (D-127). So this is
no engine. A condition is an ordinary yes/no rule, and that much can be run:
the standard's reference calculator answers it at the times an example names.
What is proved here:

  F1. well formed      every sample document passes the check of its form
  F2. one writing      another order of keys and other spacing: the same
                       fingerprint
  F3. the examples     every example of the kind `react` agrees with the
                       conditions it speaks of, as far as the checks below
                       reach; every step that is an action is accepted by the
                       reference calculator
  F4. the judge        a fault planted in a document makes an example fail
  F5. what is not run  every firing dropped, and a firing added to every step
                       that states none: caught, but for the cases that rest
                       on a meaning not decided - they are named, and must be
                       exactly those expected
  F6. not well formed  a document that breaks a rule of form of reactions is
                       refused; a half-done draft is not
  F7. no silent loss   the way back to the standard's notation refuses these
                       documents instead of dropping what it cannot write

The checks of F3 use only what is decided: a reaction fires when its
condition goes from not yes to yes (D-80).

  a. A firing not marked late, at the time `at`: the condition is yes at
     (T = at, R = at), and not yes one second earlier in both.
  b. A firing marked late: the reaction says `fire_marked`; the condition is
     yes at `at` as known now, not yes one second before `at` as known now,
     and not yes at `at` as known then.
  c. A consequence that is a kind of action: the entities and the parts the
     firing states are those its formulas give.
  d. A firing that gathers: its reaction gathers; the key of every member is
     the key stated; the members lie within one window.
  e. A change from not yes to yes between the ends of a step must be listed.
     Not asked where the meaning is not decided: after an earlier change, for
     a reaction with a period; in a step that is an action, for `skip`.

What is not run, and waits for the reactions and clock: when exactly within
a step a reaction fires, the meaning of a period, of `skip`, when a window
opens and closes, the baseline at installing, and the consequence itself.
"""

from __future__ import annotations

import collections
import copy
import datetime as dt
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import from_notation as F     # noqa: E402
import to_notation as N       # noqa: E402
from calculator.compute import TYPE_PROPERTY, Env, Evaluator, FactStore   # noqa: E402
from calculator.examples import _Run, _same, run_example                  # noqa: E402
from calculator.module_set import ModuleSet                                # noqa: E402
from calculator.reader import Concept, Example, parse_text                 # noqa: E402
from calculator.values import NotComputable                                # noqa: E402
from prove import shuffled                                                 # noqa: E402

SAMPLES = sorted((HERE.parents[2] / "spec" / "conformance" / "module-text" / "reactions").glob("*.json"))
SECOND = dt.timedelta(seconds=1)
UNITS = {"second": "seconds", "minute": "minutes", "hour": "hours", "day": "days", "week": "weeks"}

_library = None


def library() -> list:
    global _library
    if _library is None:
        _library = [m for f in sorted((F.REFERENCE.parent / "content").rglob("*.md"))
                    for m in F.read(f.read_text(encoding="utf-8"), markdown=True)]
    return _library


# --- The document as the reference calculator can read it ------------------

def carried(doc: dict) -> dict:
    """The standard's forms of the document, with what is needed to ask the
    conditions: every reaction leaves a computed yes/no property that holds
    its condition; every example of the kind `react` leaves its starting
    facts, the same with the facts of all its actions, and one example of
    the kind `accept` for each step that is an action."""
    plain = copy.deepcopy(doc)
    content = plain["content"]
    for name, c in list(content.items()):
        if c["form"] == "action_kind":
            del content[name]
        elif c["form"] == "reaction":
            del content[name]
            assert "condition_of_" + name not in content
            content["condition_of_" + name] = {
                "form": "computed", "concept": c["concept"], "result": {"type": "yes_no"},
                "open": False, "formula": c["condition"]}
        elif c["form"] == "example" and c.get("kind") == "react":
            head = {"form": "example", "kind": "accept", "title": c.get("title", name),
                    "explanation": c.get("explanation", name), "zone": c["zone"]}
            content[name] = {**head, "kind": "compute", "facts": c["facts"]}
            before = []
            for k, step in enumerate(c.get("steps", []), 1):
                if "action" not in step:
                    continue
                action = step["action"]
                content[f"{name}_step_{k}"] = {
                    **head, "facts": {"as_in": name, "rows": copy.deepcopy(before)},
                    "action": {"recorded": action["recorded"], "facts": action.get("facts", []),
                               "result": {"accepted": True},
                               **{w: action[w] for w in ("actor", "approver") if w in action}}}
                before += [{**f, "recorded": action["recorded"]} for f in action.get("facts", [])]
            content[name + "_with_its_steps"] = {**head, "kind": "compute",
                                                 "facts": {"as_in": name, "rows": before}}
    return plain


def instant(text: str, zone: str) -> dt.datetime:
    """A date is the start of its day in the zone of the example."""
    if "T" not in text:
        text += "T00:00:00" + zone
    return dt.datetime.fromisoformat(text)


def amount(written: dict) -> dt.timedelta | None:
    """An amount of time written on a card, if its unit is exact."""
    (unit, power), = written["unit"].items() if len(written["unit"]) == 1 else [(None, None)]
    if unit not in UNITS or power != "1":
        return None
    return dt.timedelta(**{UNITS[unit]: float(written["number"])})


class Asked:
    """The conditions of one document, asked of the reference calculator."""

    def __init__(self, doc: dict):
        self.doc = doc
        modules = F.read(N.module(carried(doc)), markdown=False)
        self.set = ModuleSet(modules + library())
        self.module = modules[0]
        self.count = collections.Counter()

    def example(self, name: str) -> Example:
        return self.set.find(self.module, name, (Example,))

    def problems(self, name: str) -> list[str]:
        """What is wrong with an example of the kind `react`; empty if it
        agrees with the conditions as far as the checks reach."""
        try:
            return self._problems(name)
        except Exception as e:      # the example cannot be run at all
            return [f"cannot be run: {type(e).__name__}: {e}"]

    def _problems(self, name: str) -> list[str]:
        c = self.doc["content"][name]
        zone = c["zone"]
        reactions = {n: r for n, r in self.doc["content"].items() if r["form"] == "reaction"}
        steps = c.get("steps", [])
        found: list[str] = []

        # The starting facts end where the clock starts: the baseline.
        start = max(f.recorded for f in _Run(self.set, self.example(name)).facts())
        run = _Run(self.set, self.example(name + "_with_its_steps"))
        store = FactStore(run.facts(), run.zone)
        watched = collections.defaultdict(list)     # concept address -> entities
        for f in store.facts:
            if f.prop == TYPE_PROPERTY and f.entity not in watched[f.value]:
                watched[f.value].append(f.entity)

        def state(reaction: str, entity, T, R) -> bool:
            self.count["conditions asked"] += 1
            try:
                return Evaluator(self.set, run.installed, store, R).read_property(
                    entity, "condition_of_" + reaction, None, T, run.module, query=True) is True
            except NotComputable:
                return False

        def given(node: dict, entity, T, R):
            return Evaluator(self.set, run.installed, store, R).evaluate(
                parse_text(N.one_line(node), run.zone), Env(T, run.module, this=entity))

        def same(value: dict, result) -> bool:
            if "entity" in value:
                return result == run.entities.get(value["entity"])
            return _same(run._expected(N.value(value, zone)), result)

        def entities_of(reaction: str) -> list:
            concept = self.set.find(self.module, reactions[reaction]["concept"], (Concept,))
            return watched[concept.address]

        times = []
        for k, step in enumerate(steps, 1):
            times.append(instant(step["clock"] if "clock" in step else step["action"]["recorded"], zone))
            if times[-1] < (times[-2] if k > 1 else start):
                found.append(f"step {k}: its time is before the step before it")
            if "action" in step:
                self.count["steps that are an action"] += 1
                report = run_example(self.set, self.example(f"{name}_step_{k}"))
                if report.status != "passed":
                    found.append(f"step {k}: the action is not accepted: {report.status} {report.detail}")

        # Every firing stated.
        listed = []      # (step, reaction, entity name, at, late)
        for k, step in enumerate(steps, 1):
            now, before = times[k - 1], (times[k - 2] if k > 1 else start)
            for firing in step.get("fires", []):
                self.count["firings stated"] += 1
                r = firing["reaction"]
                where = f"step {k}, {r}"
                if r not in reactions:
                    found.append(f"{where}: no such reaction")
                    continue
                card = reactions[r]
                members = firing.get("members") or [firing]
                if ("members" in firing) != ("gather" in card):
                    found.append(f"{where}: the reaction {'gathers' if 'gather' in card else 'does not gather'}")
                    continue
                ats = []
                for m in members:
                    e = run.entities.get(m["entity"])
                    if e is None:
                        found.append(f"{where}: no such entity: {m['entity']}")
                        continue
                    if "at" not in m and "clock" in step:
                        found.append(f"{where}: a firing in a step of the clock states its time")
                        continue
                    at = instant(m["at"], zone) if "at" in m else now
                    late = "late" in m
                    ats.append(at)
                    listed.append((k, r, m["entity"], at, late))
                    if at > now:
                        found.append(f"{where}, {m['entity']}: its time is after the step")
                    if late:
                        if card.get("late") != "fire_marked":
                            found.append(f"{where}, {m['entity']}: marked late, and the reaction does not say fire_marked")
                        if not state(r, e, at, now):
                            found.append(f"{where}, {m['entity']}: the condition is not yes at its time, as known now")
                        if state(r, e, at - SECOND, now):
                            found.append(f"{where}, {m['entity']}: the condition is yes already before its time")
                        if state(r, e, at, at):
                            found.append(f"{where}, {m['entity']}: marked late, yet known at its time")
                    else:
                        if "members" not in firing and at <= before and "clock" in step:
                            found.append(f"{where}, {m['entity']}: its time is not within the step")
                        if not state(r, e, at, at):
                            found.append(f"{where}, {m['entity']}: the condition is not yes at its time")
                        if state(r, e, at - SECOND, at - SECOND):
                            found.append(f"{where}, {m['entity']}: the condition is yes already just before its time")
                    if "members" in firing:
                        self.count["keys compared"] += 1
                        if not same(firing["key"], given(card["gather"]["key"], e, at, now)):
                            found.append(f"{where}, {m['entity']}: its key is not the key stated")
                if "members" in firing and ats:
                    window = amount(card["gather"]["window"])
                    if window is not None and max(ats) - min(ats) > window:
                        found.append(f"{where}: the members do not lie within one window")
                consequence = card.get("consequence", {})
                if "action_kind" in consequence and "members" not in firing and ats:
                    e = run.entities[firing["entity"]]
                    for part in ("entities", "given"):
                        stated, formulas = firing.get(part, {}), consequence.get(part, {})
                        if set(stated) != set(formulas):
                            found.append(f"{where}: the {part} stated are not those of the consequence")
                            continue
                        for key, node in formulas.items():
                            self.count["parts of a consequence compared"] += 1
                            value = {"entity": stated[key]} if part == "entities" else stated[key]
                            if not same(value, given(node, e, ats[0], ats[0])):
                                found.append(f"{where}: {part}.{key} is not what the formula gives")
                elif "entities" in firing or "given" in firing:
                    found.append(f"{where}: only a kind of action takes entities and parts")

        # A change from not yes to yes between the ends of a step must be listed.
        changed = set()
        for k, step in enumerate(steps, 1):
            now, before = times[k - 1], (times[k - 2] if k > 1 else start)
            by_clock = "clock" in step
            earlier = before if by_clock else now - SECOND
            for r, card in reactions.items():
                for e in entities_of(r):
                    if state(r, e, earlier, earlier) or not state(r, e, now, now):
                        continue
                    first = (r, e.identifier) not in changed and not any(
                        j < k and (lr, le) == (r, e.identifier) for j, lr, le, _, _ in listed)
                    changed.add((r, e.identifier))
                    if "once_per" in card and not first:
                        continue     # the meaning of a period is not decided
                    if not by_clock and card.get("late") == "skip":
                        continue     # nor is the meaning of skip
                    self.count["changes that must be listed"] += 1

                    def fits(j, lr, le, at, late):
                        return (lr, le) == (r, e.identifier) and (late or (earlier < at <= now))
                    if "gather" in card:
                        window = amount(card["gather"]["window"])
                        if (window is None or times[-1] < now + window
                                or not state(r, e, now + window, now + window)):
                            continue
                        if not any(j >= k and fits(j, lr, le, at, late) for j, lr, le, at, late in listed):
                            found.append(f"step {k}: {r} changes to yes for {e.identifier}, and no firing gathers it")
                    elif not any(j == k and fits(j, lr, le, at, late) for j, lr, le, at, late in listed):
                        found.append(f"step {k}: {r} changes to yes for {e.identifier}, and no firing is stated")
        return found


def examples(doc: dict) -> list[str]:
    return [n for n, c in doc["content"].items() if c["form"] == "example" and c.get("kind") == "react"]


def judged(doc: dict) -> dict[str, list[str]]:
    asked = Asked(doc)
    return {name: asked.problems(name) for name in examples(doc)}


def caught(doc: dict) -> bool:
    try:
        return bool(D.check(doc)) or any(judged(doc).values())
    except Exception:
        return True


# --- Faults planted --------------------------------------------------------

def numbers(x, text):
    """Every fixed number `text` below `x`."""
    if isinstance(x, dict):
        v = x.get("value") if x.get("op") == "value" else None
        if isinstance(v, dict) and text in (v.get("number"), v.get("percent")):
            yield v
        for w in x.values():
            yield from numbers(w, text)
    elif isinstance(x, list):
        for w in x:
            yield from numbers(w, text)


def _number(card, part, old, new):
    def plant(doc):
        c = doc["content"][card]
        for v in list(numbers(c[part] if part else c, old)):
            v["number" if "number" in v else "percent"] = new
    return plant


def _op(card, part, old, new):
    def plant(doc):
        def walk(x):
            if isinstance(x, dict):
                if x.get("op") == old:
                    x["op"] = new
                for w in x.values():
                    walk(w)
            elif isinstance(x, list):
                for w in x:
                    walk(w)
        walk(doc["content"][card][part])
    return plant


def _drop(card, part):
    def plant(doc):
        del doc["content"][card][part]
    return plant


def _same_condition(doc):
    doc["content"]["tell_collector"]["condition"] = copy.deepcopy(doc["content"]["first_reminder"]["condition"])


def _paid_ignored(doc):
    doc["content"]["outstanding"]["formula"] = {"op": "get", "name": "amount", "from": {"op": "this"}}


def _not_rounded(doc):
    """The days overdue as a plain difference: at most instants it does not
    terminate, so it is not computable but at midnight."""
    then = doc["content"]["days_overdue"]["formula"]["then"]
    assert then["name"] == "floor_multiple"
    doc["content"]["days_overdue"]["formula"]["then"] = then["args"][0]


def _a_day_later(doc):
    doc["content"]["reminder_on_the_first_day"]["steps"][1]["fires"][0]["at"] = "2026-11-02"


def _key_is_the_item(doc):
    doc["content"]["reorder"]["gather"]["key"] = {"op": "get", "name": "item", "from": {"op": "this"}}


def _other_group(doc):
    fires = doc["content"]["two_points_of_one_supplier"]["steps"][3]["fires"]
    fires[1]["members"].append(fires[0]["members"].pop())


def _not_marked(doc):
    del doc["content"]["receipt_corrected"]["steps"][4]["fires"][0]["members"][0]["late"]


def _window(doc):
    doc["content"]["reorder"]["gather"]["window"]["number"] = "5"


def _not_gathered(doc):
    del doc["content"]["reorder"]["gather"]
    doc["content"]["reorder"]["late"] = "fire_marked"


def _price_stated(doc):
    step = doc["content"]["price_raised_at_most_once_a_day"]["steps"][0]
    step["fires"][0]["given"]["price"]["number"] = "10400"


def _part_not_stated(doc):
    del doc["content"]["price_raised_at_most_once_a_day"]["steps"][0]["fires"][0]["given"]


def _one_hour_is_two(doc):
    for v in numbers(doc["content"]["appointment_reminder"]["condition"], "1"):
        v["number"] = "2"


def _marked_without_fire_marked(doc):
    firing = doc["content"]["result_corrected_to_critical"]["steps"][1]["fires"][0]
    firing.update(at="2026-10-12T09:00:00+07:00", late=True)


FAULTS = [
    ("demo/dunning", "the first reminder after 2 days, not 1", _number("first_reminder", "condition", "1", "2")),
    ("demo/dunning", "the second reminder after 14 days, not 15", _number("second_reminder", "condition", "15", "14")),
    ("demo/dunning", "the collector told on the condition of the first reminder", _same_condition),
    ("demo/dunning", "a rule the condition reads: what is paid is ignored", _paid_ignored),
    ("demo/dunning", "a rule the condition reads: the days overdue not rounded", _not_rounded),
    ("demo/dunning", "an example states a firing a day later", _a_day_later),
    ("demo/reorder", "below the point stored as at or below", _op("reorder", "condition", "less", "at_most")),
    ("demo/reorder", "the key is the item, not its supplier", _key_is_the_item),
    ("demo/reorder", "an example puts a stock point with the other supplier", _other_group),
    ("demo/reorder", "an example does not mark a late firing", _not_marked),
    ("demo/reorder", "'fire_marked' dropped from the card", _drop("reorder", "late")),
    ("demo/reorder", "the window 5 minutes, not 15", _window),
    ("demo/reorder", "'gather' dropped from the card", _not_gathered),
    ("demo/pricing", "the margin below 7%, not 8%", _number("raise_price_on_low_margin", "condition", "8", "7")),
    ("demo/pricing", "the price raised by 5%, not 3%", _number("raise_price_on_low_margin", "consequence", "1.03", "1.05")),
    ("demo/pricing", "the price cut at a whole 1,000, not 100", _number("raise_price_on_low_margin", "consequence", "100", "1000")),
    ("demo/pricing", "'once per' dropped from the card", _drop("raise_price_on_low_margin", "once_per")),
    ("demo/pricing", "an example states another price", _price_stated),
    ("demo/pricing", "an example does not state the part given", _part_not_stated),
    ("demo/ward", "critical above 6.9, not 6.5", _number("critical_result", "condition", "6.5", "6.9")),
    ("demo/ward", "above stored as below", _op("critical_result", "condition", "greater", "less")),
    ("demo/ward", "the reminder two hours before, not one", _one_hour_is_two),
    ("demo/ward", "'skip' dropped from the card", _drop("appointment_reminder", "late")),
    ("demo/ward", "an example marks a firing late where the card does not say fire_marked", _marked_without_fire_marked),
]

# Dropped or added, and not caught: each rests on a meaning that is not decided.
NOT_RUN = {
    ("demo/pricing", "price_raised_at_most_once_a_day", 5, "dropped", "raise_price_on_low_margin", "tent"):
        "a period: whether the reaction fires again two days later",
    ("demo/ward", "appointment_learned_late", 2, "added", "appointment_reminder", "second_visit"):
        "skip: whether knowledge that arrives late fires",
}


def dropped_and_added(doc: dict):
    """Every firing dropped, one at a time; and to every step that states no
    firing, one added for every reaction and every entity of an action or of
    the starting facts that its condition is yes for at the end of the step."""
    for name in examples(doc):
        steps = doc["content"][name]["steps"]
        for k, step in enumerate(steps, 1):
            for i, firing in enumerate(step.get("fires", [])):
                spoiled = copy.deepcopy(doc)
                del spoiled["content"][name]["steps"][k - 1]["fires"][i]
                who = firing.get("entity") or "+".join(m["entity"] for m in firing["members"])
                yield (name, k, "dropped", firing["reaction"], who), spoiled
            if step.get("fires"):
                continue
            for r, card in doc["content"].items():
                if card["form"] != "reaction" or "gather" in card:
                    continue
                for entity in sorted(_entities(doc, name)):
                    firing = {"reaction": r, "entity": entity}
                    if "clock" in step:
                        firing["at"] = step["clock"]
                    if "action_kind" in card["consequence"]:
                        continue     # its parts would have to be worked out here
                    spoiled = copy.deepcopy(doc)
                    spoiled["content"][name]["steps"][k - 1]["fires"].append(firing)
                    yield (name, k, "added", r, entity), spoiled


def _entities(doc: dict, name: str) -> set:
    c = doc["content"][name]
    rows = list(c["facts"].get("rows", []))
    if "as_in" in c["facts"]:
        return _entities(doc, c["facts"]["as_in"]) | {f["entity"] for f in rows} | {
            f["entity"] for s in c.get("steps", []) for f in s.get("action", {}).get("facts", [])}
    return {f["entity"] for f in rows} | {
        f["entity"] for s in c.get("steps", []) for f in s.get("action", {}).get("facts", [])}


# --- Not well formed -------------------------------------------------------

def _card(card: str, forms: str = '"reaction":"1","formula":"1"') -> str:
    return ('{"module":"a/b","version":"v1","forms":{"module":"1",' + forms + '},"content":{"r":' + card + '}}')


def _example(steps: str, forms: str = '"reaction":"1","example":"1"', kind: str = "react") -> str:
    return ('{"module":"a/b","version":"v1","forms":{"module":"1",' + forms + '},"content":{"e":'
            '{"form":"example","kind":"' + kind + '","steps":' + steps + '}}}')


THIS = '{"op":"this"}'
MINUTES = '{"number":"15","unit":{"minute":"1"}}'
REACTION = '{"form":"reaction","concept":"X","condition":' + THIS + ',%s}'
NOT_WELL_FORMED = [
    ("a reaction card and the form not stated", _card(REACTION % '"consequence":{"mapping":"m"}', '"formula":"1"')),
    ("the form stated in a version this reader does not know",
     _card(REACTION % '"consequence":{"mapping":"m"}', '"reaction":"2","formula":"1"')),
    ("two consequences", _card(REACTION % '"consequence":{"mapping":"m","workflow":"w"}')),
    ("a consequence that names none of the three", _card(REACTION % '"consequence":{}')),
    ("a consequence of a kind not known", _card(REACTION % '"consequence":{"notify":"role"}')),
    ("a list of consequences", _card(REACTION % '"consequence":[{"mapping":"m"},{"mapping":"n"}]')),
    ("parts given to a mapping", _card(REACTION % '"consequence":{"mapping":"m","given":{"x":' + THIS + '}}')),
    ("a part of a consequence that is a value, not a formula",
     _card(REACTION % '"consequence":{"action_kind":"k","given":{"x":{"number":"1"}}}')),
    ("'late: current_only' written out", _card(REACTION % '"consequence":{"mapping":"m"},"late":"current_only"')),
    ("a way of being late that is not one of the fixed ones",
     _card(REACTION % '"consequence":{"mapping":"m"},"late":"fire_twice"')),
    ("'once per' with a key", _card(REACTION % '"consequence":{"mapping":"m"},"once_per":{"key":' + THIS + '}')),
    ("a period that is computed, not written",
     _card(REACTION % '"consequence":{"mapping":"m"},"once_per":{"period":' + THIS + '}')),
    ("a period with no unit",
     _card(REACTION % '"consequence":{"mapping":"m"},"once_per":{"period":{"number":"1"}}')),
    ("a period of zero",
     _card(REACTION % '"consequence":{"mapping":"m"},"once_per":{"period":{"number":"0","unit":{"day":"1"}}}')),
    ("gathering for a mapping",
     _card(REACTION % ('"consequence":{"mapping":"m"},"gather":{"window":' + MINUTES + ',"key":' + THIS + '}'))),
    ("gathering with no key",
     _card(REACTION % ('"consequence":{"workflow":"w"},"gather":{"window":' + MINUTES + '}'))),
    ("'evaluate', a part taken out of the form",
     _card(REACTION % '"consequence":{"mapping":"m"},"evaluate":"on actions"')),
    ("a condition that is text", _card('{"form":"reaction","concept":"X","condition":"this.overdue"}')),
    ("an example of the kind react and the form not stated",
     _example('[{"clock":"2026-10-12","fires":[]}]', '"example":"1"')),
    ("steps in an example of another kind",
     _example('[{"clock":"2026-10-12","fires":[]}]', kind="compute")),
    ("a step that is an action and the clock at once",
     _example('[{"clock":"2026-10-12","action":{"recorded":"2026-10-12"},"fires":[]}]')),
    ("a step that is neither", _example('[{"fires":[]}]')),
    ("a firing that names no reaction", _example('[{"clock":"2026-10-12","fires":[{"entity":"x"}]}]')),
    ("a firing with its entity and members at once",
     _example('[{"clock":"2026-10-12","fires":[{"reaction":"r","entity":"x","members":[{"entity":"y"}]}]}]')),
    ("a key on a firing that does not gather",
     _example('[{"clock":"2026-10-12","fires":[{"reaction":"r","entity":"x","key":{"entity":"s"}}]}]')),
    ("late knowledge in a step of the clock",
     _example('[{"clock":"2026-10-12","fires":[{"reaction":"r","entity":"x","at":"2026-10-11","late":true}]}]')),
    ("'late: no' written out",
     _example('[{"action":{"recorded":"2026-10-12"},"fires":[{"reaction":"r","entity":"x","late":false}]}]')),
    ("the time of a firing set off by an action written out",
     _example('[{"action":{"recorded":"2026-10-12"},"fires":[{"reaction":"r","entity":"x","at":"2026-10-12"}]}]')),
    ("a react example with a question",
     '{"module":"a/b","version":"v1","forms":{"module":"1","reaction":"1","example":"1"},"content":{"e":'
     '{"form":"example","kind":"react","steps":[],"questions":[]}}}'),
    ("a label written twice across two steps",
     _example('[{"action":{"recorded":"2026-10-12","facts":[{"label":"a","entity":"x","property":"p"}]}},'
              '{"action":{"recorded":"2026-10-13","facts":[{"label":"a","entity":"x","property":"p"}]}}]')),
]
HALF_DONE = ('{"module":"a/b","version":"draft","forms":{"module":"1","reaction":"1","example":"1"},"content":{'
             '"r":{"form":"reaction","concept":"X"},'
             '"e":{"form":"example","kind":"react","steps":[{"clock":"2026-10-12"}]}}}')


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    rng = random.Random(20261114)
    count = collections.Counter()
    different = collections.Counter()
    docs = [D.load(f.read_text(encoding="utf-8")) for f in SAMPLES]

    for f, d in zip(SAMPLES, docs):
        count["documents"] += 1
        for c in d["content"].values():
            count["cards: " + c["form"]] += 1
            if c["form"] == "reaction":
                count["reactions with the consequence: " + next(
                    k for k in D.CONSEQUENCES if k in c["consequence"])] += 1
                for part in ("once_per", "late", "gather"):
                    count["reactions with " + part] += part in c
        # F1
        problems = D.check(d)
        different["F1. not well formed"] += bool(problems)
        for p in problems[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        # F2
        other = json.dumps(shuffled(d, rng), indent=rng.choice([None, 1, 7]),
                           ensure_ascii=rng.choice([True, False]))
        same = (D.fingerprint(D.load(other)) == D.fingerprint(d)
                and D.fingerprint(D.load(D.pretty(d))) == D.fingerprint(d))
        different["F2. fingerprint differs in another writing"] += not same
        # F3
        asked = Asked(d)
        for name in examples(d):
            count["examples of the kind react"] += 1
            count["steps"] += len(d["content"][name]["steps"])
            problems = asked.problems(name)
            different["F3. example does not agree with its conditions"] += bool(problems)
            for p in problems:
                print(f"  EXAMPLE {d['module']} {name}: {p}")
        count.update(asked.count)
        # F5
        for (name, k, what, r, who), spoiled in dropped_and_added(d):
            count["firings " + what] += 1
            key = (d["module"], name, k, what, r, who)
            is_caught = caught(spoiled)
            if is_caught == (key in NOT_RUN):
                different["F5. not as expected"] += 1
                print(f"  NOT AS EXPECTED {key}: {'caught' if is_caught else 'not caught'}")
            elif key in NOT_RUN:
                count["firings " + what + ", not caught: a meaning not decided"] += 1
                print(f"  not run - {d['module']} {name}, step {k}, a firing of {r} for {who} {what}: {NOT_RUN[key]}")
        different["F5. not as expected"] += 0
        # F7
        try:
            N.module(d)
            different["F7. written back, though it cannot be"] += 1
        except N.CannotWrite:
            different["F7. written back, though it cannot be"] += 0

    # F4
    by_module = {d["module"]: d for d in docs}
    for module, what, plant in FAULTS:
        spoiled = copy.deepcopy(by_module[module])
        plant(spoiled)
        count["faults planted"] += 1
        if D.canonical(spoiled) == D.canonical(by_module[module]):
            print(f"  FAULT CHANGED NOTHING {module}: {what}")
            different["F4. fault not caught"] += 1
        elif not caught(spoiled):
            print(f"  FAULT NOT CAUGHT {module}: {what}")
            different["F4. fault not caught"] += 1
    different["F4. fault not caught"] += 0

    # F6
    for what, text in NOT_WELL_FORMED:
        count["not well formed, tried"] += 1
        try:
            accepted = not D.check(D.load(text))
        except D.DocumentError:
            accepted = False
        if accepted:
            print(f"  ACCEPTED, THOUGH NOT WELL FORMED: {what}")
        different["F6. not well formed, yet accepted"] += accepted
    problems = D.check(D.load(HALF_DONE))
    different["F6. half-done draft refused"] += bool(problems)
    for p in problems:
        print(f"  HALF-DONE DRAFT REFUSED: {p}")

    print()
    for k in sorted(count):
        print(f"{k}: {count[k]}")
    print()
    total = 0
    for k in sorted(different):
        print(f"{k}: {different[k]}")
        total += different[k]
    print()
    print(f"RESULT: {'PASS' if total == 0 else 'FAIL'} ({total} differences)")
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
