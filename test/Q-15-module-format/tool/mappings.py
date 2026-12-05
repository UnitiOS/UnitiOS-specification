"""The proofs of the check Q-15-module-format, for the forms of mappings.

    python -I -X utf8 tool/mappings.py

A mapping is a table: field <-> part, through one change from a fixed list
(D-81). What a table means is decided, so - other than for reactions - it can
be applied here. `apply` below is a stand-in for the parts of the system that
will do it, none of them designed yet: the outside door reads the message,
the write gate finds or creates the entities (D-96). Nothing is sent and
nothing is received: the messages are texts in the examples.

  M1. well formed      every sample document passes the check of its form
  M2. one writing      another order of keys and other spacing: the same
                       fingerprint
  M3. message in       every example of the kinds `message_in` and `answer`:
                       the call the mapping makes of the message, or the
                       reason it rejects it, is what the example states
  M4. the standard     every call so made is written as the action it becomes
                       (by the rule "from a call to facts") and the standard's
                       reference calculator accepts it, or rejects it by the
                       rule the example names
  M5. message out      every example of the kinds `message_out` and `answer`:
                       the recipient, the address, and every field are what
                       the reference calculator gives at the time of the
                       decision to send
  M6. the pair         the message one side of a pair sends is the message the
                       other side's example reads
  M7. the judge        a fault planted in a mapping, in a rule it names, in an
                       example, or in the stand-in makes an example fail
  M8. does not fit     a message spoiled in one way is rejected, with the
                       reason worked out from the mapping
  M9. not well formed  a document that breaks a rule of form of mappings is
                       refused; a half-done draft is not
  M10. no silent loss  the way back to the standard's notation refuses these
                       documents instead of dropping what it cannot write

Not run, and waiting for the outside doors, the write gate, the read gate,
and the keeper of secrets: sending and receiving; the request key that keeps
a message from being recorded twice; the advance approval of the installer;
the order of two messages that arrive together; the release of the content
with the recipient as reader; how a channel writes the fields.
"""

from __future__ import annotations

import collections
import copy
import dataclasses
import datetime as dt
import decimal
import json
import random
import re
import sys
import urllib.parse
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import extensions as X        # noqa: E402
import from_notation as F     # noqa: E402
import system_forms as SF     # noqa: E402
import to_notation as N       # noqa: E402
from calculator.compute import Evaluator, FactStore                        # noqa: E402
from calculator.examples import _Run, run_all                              # noqa: E402
from calculator.module_set import ModuleSet                                # noqa: E402
from calculator.reader import Example                                      # noqa: E402
from calculator import values as V                                         # noqa: E402
from prove import shuffled                                                 # noqa: E402

SAMPLES = sorted((HERE.parent / "samples" / "mappings").glob("*.json"))
UTC = dt.timezone.utc
EPOCH = dt.datetime(1970, 1, 1, tzinfo=UTC)
MISSING = object()

_library = None


def library() -> list:
    global _library
    if _library is None:
        _library = [m for f in sorted((F.REFERENCE.parent / "content").rglob("*.md"))
                    for m in F.read(f.read_text(encoding="utf-8"), markdown=True)]
    return _library


class Rejected(Exception):
    """The mapping rejects the message, before any action exists."""

    def __init__(self, reason: str, detail: str = ""):
        super().__init__(f"{reason}: {detail}" if detail else reason)
        assert reason in D.REJECTIONS, reason
        self.reason = reason


class Problem(Exception):
    """The document itself is at fault: a mapping that does not fit its kind
    of action, or an example that names what is not there. The compiler's to
    find; here it makes the example fail."""


@dataclasses.dataclass(frozen=True)
class Options:
    """The two readings of the stand-in that the draft fixes. Each is turned
    the other way on purpose in M7, to show that an example sees it."""
    exact: bool = True            # a number is read from its digits, never as a machine fraction
    find_at: str = "received"     # an identifier is looked up as known now, not at the valid time


# --- Reading a message -----------------------------------------------------

class Digits(str):
    """A JSON number of a message, kept as it is written."""


def _no_duplicates(pairs):
    result = {}
    for k, v in pairs:
        if k in result:
            raise ValueError(f"key written twice: {k!r}")
        result[k] = v
    return result


def _no_constant(text):
    raise ValueError(f"not a JSON value: {text}")


def read_message(text: str) -> dict:
    try:
        root = json.loads(text, parse_int=Digits, parse_float=Digits, parse_constant=_no_constant,
                          object_pairs_hook=_no_duplicates)
    except (ValueError, RecursionError) as e:
        raise Rejected("not_readable", str(e)) from None
    if not isinstance(root, dict):
        raise Rejected("not_readable", "a message is an object")
    return root


def write_message(x) -> str:
    """A message as JSON text, with its numbers as they are written."""
    if isinstance(x, Digits):
        return str(x)
    if isinstance(x, dict):
        return "{" + ",".join(json.dumps(k, ensure_ascii=False) + ":" + write_message(v) for k, v in x.items()) + "}"
    if isinstance(x, list):
        return "[" + ",".join(write_message(v) for v in x) + "]"
    return json.dumps(x, ensure_ascii=False)


def at(node, path: list):
    """The field at a path; MISSING where it is not there, or is null."""
    for name in path:
        if not isinstance(node, dict) or name not in node:
            return MISSING
        node = node[name]
    return MISSING if node is None else node


_PLAIN_NUMBER = re.compile(r"^-?[0-9]+(\.[0-9]+)?$")
_DATE = re.compile(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$")


def as_text(v) -> str:
    """A text as it is; a number as its digits are written."""
    if isinstance(v, bool) or not isinstance(v, str):
        raise Rejected("not_a_value", "a text or a number is expected")
    return str(v)


def as_number(v) -> Fraction:
    """A JSON number, or a text written as a number: read from its digits."""
    if isinstance(v, Digits) or (isinstance(v, str) and _PLAIN_NUMBER.match(v)):
        try:
            return Fraction(decimal.Decimal(str(v)))
        except (decimal.InvalidOperation, ValueError):
            pass
    raise Rejected("not_a_number", repr(v))


def number_value(x: Fraction, unit: dict | None = None) -> dict:
    return {"number": X.number_text(x), **({"unit": unit} if unit else {})}


def zone_of(offset: str) -> dt.tzinfo:
    return dt.datetime.fromisoformat("2000-01-01T00:00:00" + offset).tzinfo


def as_time(v, fmt: str, zone: str) -> dict:
    """A date or an instant, from one of the four formats. An instant is
    written in the zone of the example, to the second: what is finer is cut."""
    try:
        if fmt == "iso_date":
            if isinstance(v, str) and not isinstance(v, Digits) and _DATE.match(v):
                return {"date": dt.date.fromisoformat(v).isoformat()}
        elif fmt == "iso_instant":
            if isinstance(v, str) and not isinstance(v, Digits) and "T" in v:
                t = dt.datetime.fromisoformat(v)
                if t.tzinfo is not None:      # an instant with no offset is no instant
                    return {"instant": t.astimezone(zone_of(zone)).replace(microsecond=0).isoformat()}
        else:
            n = as_number(v) / (1000 if fmt == "unix_milliseconds" else 1)
            t = EPOCH + dt.timedelta(seconds=n.numerator // n.denominator)
            return {"instant": t.astimezone(zone_of(zone)).isoformat()}
    except (Rejected, ValueError, OverflowError):
        pass
    raise Rejected("not_a_time", f"{v!r} as {fmt}")


# --- What is known when the message arrives --------------------------------

def entities_of(state: SF.State) -> list[str]:
    return list(dict.fromkeys(r["entity"] for r in state.rows))


def find(state: SF.State, concept: str | None, property_name: str, text: str, T: str) -> list[str]:
    """The entities of a concept, or below it, that hold an outside
    identifier."""
    hits = []
    for e in entities_of(state):
        types = [r["value"].get("concept") for r in state.in_force(e, "type", T)]
        if concept is not None and not any(state.below(t, concept) for t in types):
            continue
        if any(r.get("value", {}).get("text") == text for r in state.in_force(e, property_name, T)):
            hits.append(e)
    return hits


def setting_entity(state: SF.State, setting: str, T: str) -> str:
    """The entity an organisation's setting names: an outside system."""
    values = {r["value"]["entity"] for e in entities_of(state) for r in state.in_force(e, setting, T)
              if "entity" in r.get("value", {})}
    if len(values) != 1:
        raise Problem(f"the setting {setting!r} names {len(values)} entities, not one")
    return values.pop()


def setting_text(state: SF.State, setting: str, T: str):
    """The text an organisation's setting holds: the address of an outside
    system (D-209); empty where none is set."""
    values = {r["value"]["text"] for e in entities_of(state) for r in state.in_force(e, setting, T)
              if "text" in r.get("value", {})}
    if len(values) > 1:
        raise Problem(f"the setting {setting!r} holds {len(values)} texts, not one")
    return {"text": values.pop()} if values else V.EMPTY


# --- A message -> the call of a kind of action -----------------------------

def matches(mapping: dict, root: dict) -> bool:
    for m in mapping.get("match", []):
        v = at(root, m["field"])
        if v is MISSING or isinstance(v, bool) or not isinstance(v, str) or str(v) != m["equals"]:
            return False
    return True


def answers(doc: dict) -> set[str]:
    """The incoming mappings that read answers: never chosen for a message
    that arrives by itself."""
    return {c["answer"] for c in doc["content"].values()
            if c["form"] == "outgoing_mapping" and "answer" in c}


def apply(doc: dict, name: str, options: Options = Options()) -> dict:
    """The call that the message of an example becomes. Raises Rejected with
    the reason, where the mapping rejects it."""
    content = doc["content"]
    c = content[name]
    zone = c.get("zone", "+00:00")
    state = SF.State(doc, c)
    received = c["message"]["received"]
    root = read_message(c["message"]["text"])
    incoming = {n: m for n, m in content.items() if m["form"] == "incoming_mapping"}

    about = None
    if c["kind"] == "answer":
        out = content.get(c["send"]["mapping"], {})
        if out.get("form") != "outgoing_mapping" or "answer" not in out:
            raise Problem("the message sent names no mapping for its answer")
        chosen = out["answer"]
        if chosen not in incoming:
            raise Problem(f"no incoming mapping {chosen!r}")
        sender = out.get("destination", {}).get("system")
        if sender is None or incoming[chosen].get("sender") != sender:
            raise Problem("the answer is read by a mapping of another sender")
        about = c["send"]["about"]
    else:
        sender = c["message"]["sender"]
        fitting = [n for n, m in incoming.items()
                   if m.get("sender") == sender and n not in answers(doc) and matches(m, root)]
        if not fitting:
            raise Rejected("no_mapping")
        if len(fitting) > 1:
            raise Rejected("several_mappings", ", ".join(fitting))
        chosen = fitting[0]
    mapping = incoming[chosen]
    kind = content.get(mapping.get("action_kind"), {})
    if kind.get("form") != "action_kind":
        raise Problem(f"{chosen}: its kind of action is not in the document")

    call = {"mapping": chosen, "action_kind": mapping["action_kind"],
            "actor": setting_entity(state, sender, received)}
    if "number" in mapping:
        if isinstance(mapping["number"], dict):      # D-215: the number in a header of the call
            wanted = mapping["number"]["header"].lower()
            v = next((h["value"] for h in c["message"].get("headers", []) if h["name"].lower() == wanted), MISSING)
        else:
            v = at(root, mapping["number"])
        if v is MISSING:
            raise Rejected("field_missing", "the number of the message")
        call["number"] = as_text(v)
    call["valid"] = received
    if "valid" in mapping:
        v = at(root, mapping["valid"]["field"])
        if v is MISSING:
            raise Rejected("field_missing", "the valid time")
        call["valid"] = next(iter(as_time(v, mapping["valid"]["time"], zone).values()))
    T_find = received if options.find_at == "received" else call["valid"]

    declared, parts_of_kind = kind.get("entities", {}), kind.get("given", {})
    sources, parts = mapping.get("entities", {}), mapping.get("given", {})
    for part in parts:
        if part not in parts_of_kind:
            raise Problem(f"{chosen}: {part!r} is not a part of its kind of action")
    for e in sources:
        if e not in declared:
            raise Problem(f"{chosen}: {e!r} is not an entity of its kind of action")
    made = iter(f"new_{k}" for k in range(1, 10**6))

    def value_of(part: str, src: dict, context):
        g = parts_of_kind[part]
        if "value" in src:
            return src["value"]
        v = at(context, src["field"])
        if v is MISSING:
            return MISSING
        if "codes" in src:
            text = as_text(v)
            for row in src["codes"]:
                if row["code"] == text:
                    return {"choice": row["choice"]}
            if "otherwise" in src:
                return {"choice": src["otherwise"]}
            raise Rejected("unknown_code", text)
        if "scale" in src or "unit" in src:
            n, scale = as_number(v), Fraction(decimal.Decimal(src.get("scale", "1")))
            if not options.exact:     # the fault of M7: through a machine fraction
                return number_value(Fraction(str(float(n) * float(scale))), src.get("unit"))
            return number_value(n * scale, src.get("unit"))
        if "time" in src:
            return as_time(v, src["time"], zone)
        card = content.get(g.get("property"), {})
        if card.get("form") != "property":
            raise Problem(f"{chosen}: the property of the part {part!r} is not in the document")
        if "find" in src:
            found = find(state, card.get("type", {}).get("to"), src["find"], as_text(v), T_find)
            if len(found) != 1:
                raise Rejected("several_entities" if found else "entity_not_found", f"{src['find']} = {v}")
            return {"entity": found[0]}
        # Direct: the value as it is, read by the type of the property.
        kind_of_value = card.get("type", {}).get("type")
        if kind_of_value == "text":
            return {"text": as_text(v)}
        if kind_of_value == "number":
            return number_value(as_number(v))
        if kind_of_value == "yes_no":
            if not isinstance(v, bool):
                raise Rejected("not_a_value", "yes or no is expected")
            return {"yes_no": v}
        raise Problem(f"{chosen}: the part {part!r} is a {kind_of_value}, and needs a change")

    instances: dict[str, list[tuple[dict, object]]] = {e: [] for e in declared}

    def build(e: str, context, parent: str | None) -> None:
        d, s = declared[e], sources.get(e, {})
        one, created = {}, False
        if "about" in s:
            if about is None:
                raise Problem(f"{chosen}: only an answer has an entity the message sent was about")
            one["id"] = about
        elif "find" in s or "find_or_create" in s:
            v = at(context, s["field"])
            if v is MISSING:
                raise Rejected("field_missing", f"the identifier of {e}")
            by = s.get("find") or s["find_or_create"]
            found = find(state, d.get("concept"), by, as_text(v), T_find)
            if len(found) > 1:
                raise Rejected("several_entities", f"{by} = {v}")
            if found:
                if d.get("is") == "new":
                    raise Problem(f"{chosen}: {e!r} is always created; it cannot be found")
                one["id"] = found[0]
            elif "find" in s:
                raise Rejected("entity_not_found", f"{by} = {v}")
            else:
                if d.get("is") != "existing_or_new":
                    raise Problem(f"{chosen}: the kind of action does not allow {e!r} to be created")
                one.update(id=next(made), new=True)
                created = True
        else:
            if d.get("is") != "new":
                raise Problem(f"{chosen}: nothing says which {e!r} is meant")
            one["id"] = next(made)
            created = True
        if parent is not None:
            one["within"] = parent
        given = {}
        for part, src in parts.items():
            g = parts_of_kind[part]
            if g.get("entity") != e or ("when_new" in src and not created):
                continue
            value = value_of(part, src, context)
            if value is MISSING:
                if g.get("required"):
                    raise Rejected("field_missing", f"the part {part}")
                continue
            given[part] = value
        if created and "find_or_create" in s and not any(
                parts_of_kind[p].get("property") == s["find_or_create"] for p in given):
            raise Problem(f"{chosen}: the {e} created would not hold the identifier it is found by")
        if given:
            one["given"] = given
        instances[e].append((one, context))

    def members(e: str, context) -> list:
        s = sources.get(e, {})
        if "each" not in s:
            raise Problem(f"{chosen}: {e!r} repeats, and no list of the message gives it")
        v = at(context, s["each"])
        if v is MISSING:
            raise Rejected("field_missing", f"the list of {e}")
        if not isinstance(v, list) or not all(isinstance(m, dict) for m in v):
            raise Rejected("not_a_value", f"the list of {e}")
        return v

    done: set[str] = set()
    while len(done) < len(declared):
        ready = [e for e, d in declared.items() if e not in done
                 and (not d.get("repeats") or d.get("within") is None or d["within"] in done)]
        if not ready:
            raise Problem(f"{chosen}: the entities of its kind of action are within each other in a circle")
        for e in ready:
            d = declared[e]
            if not d.get("repeats"):
                if "each" in sources.get(e, {}):
                    raise Problem(f"{chosen}: {e!r} does not repeat, and is given a list")
                build(e, root, None)
            elif d.get("within") is None:
                for m in members(e, root):
                    build(e, m, None)
            else:
                outer_repeats = declared[d["within"]].get("repeats")
                for outer, context in instances[d["within"]]:
                    for m in members(e, context):
                        build(e, m, outer["id"] if outer_repeats else None)
            done.add(e)
    entities = {e: [one for one, _ in ones] for e, ones in instances.items() if ones}
    if entities:
        call["entities"] = entities
    return call


def _utc(text: str) -> str:
    return dt.datetime.fromisoformat(text).astimezone(UTC).isoformat() if "T" in text else text


def normal(call: dict, kind: dict) -> bytes:
    """A call with one writing of every instant, and with the entities it
    creates named by their place: an example names them as it likes."""
    c = copy.deepcopy(call)
    if "valid" in c:
        c["valid"] = _utc(c["valid"])
    names, k = {}, 0
    for e in sorted(c.get("entities", {})):
        for one in c["entities"][e]:
            if kind.get("entities", {}).get(e, {}).get("is") == "new" or one.get("new"):
                k += 1
                names[one["id"]] = f"*{k}"

    def walk(x):
        if isinstance(x, dict):
            if set(x) == {"instant"}:
                return {"instant": _utc(x["instant"])}
            return {key: (names.get(v, v) if key in ("id", "within") and isinstance(v, str) else walk(v))
                    for key, v in x.items()}
        return [walk(v) for v in x] if isinstance(x, list) else x
    return D.canonical(walk(c))


def message_in(doc: dict, name: str, options: Options = Options()) -> list[str]:
    """What is wrong with an example of the kind `message_in` or `answer`, as
    far as the mapping goes; empty if the message becomes what it states."""
    c = doc["content"][name]
    expected = c.get("result", {})
    try:
        call = apply(doc, name, options)
    except Rejected as r:
        if expected.get("rejected") == r.reason:
            return []
        return [f"rejected by the mapping: {r}; the example states {expected.get('rejected', 'a call')}"]
    except Problem as p:
        return [f"cannot be applied: {p}"]
    if "call" not in expected:
        return [f"becomes a call of {call['action_kind']}; the example states the rejection {expected.get('rejected')}"]
    kind = doc["content"][call["action_kind"]]
    if normal(call, kind) != normal(expected["call"], kind):
        return ["the call is not the call stated: " + json.dumps(call, ensure_ascii=False, sort_keys=True)]
    return []


# --- The calls, and the content sent, by the reference calculator ----------

def as_calls(doc: dict) -> dict:
    """The document with its mappings taken out, and every message that
    becomes a call written as an example of the kind `call`; the others are
    left as carriers of their starting facts."""
    plain = copy.deepcopy(doc)
    content = plain["content"]
    for name, c in list(content.items()):
        if c["form"] in ("incoming_mapping", "outgoing_mapping", "reaction"):
            del content[name]
        elif c["form"] == "example" and c.get("kind") in D.MESSAGE_KINDS:
            head = {"form": "example", "title": c.get("title", name),
                    "explanation": c.get("explanation", name), "zone": c.get("zone", "+00:00")}
            result = c.get("result", {})
            if c["kind"] == "message_out" or "call" not in result:
                content[name] = {**head, "kind": "compute", "facts": c.get("facts", {})}
                continue
            stated = result["call"]
            call = {k: stated[k] for k in ("action_kind", "actor", "valid", "entities") if k in stated}
            call["recorded"] = c["message"]["received"]
            call["result"] = ({k: result[k] for k in ("rejected_by", "entity", "at") if k in result}
                              if "rejected_by" in result else {"recorded": []})
            content[name] = {**head, "kind": "call", "facts": c.get("facts", {}), "call": call}
    return plain


def bag_equal(got, expected) -> bool:
    """Equal, where a group from a collection with no order is compared
    without its order (as the standard compares two collections)."""
    if isinstance(got, tuple):           # ("bag", members)
        if not isinstance(expected, list) or len(expected) != len(got[1]):
            return False
        left = list(expected)
        for m in got[1]:
            hit = next((i for i, e in enumerate(left) if bag_equal(m, e)), None)
            if hit is None:
                return False
            del left[hit]
        return True
    if isinstance(got, list):
        return (isinstance(expected, list) and len(got) == len(expected)
                and all(bag_equal(g, e) for g, e in zip(got, expected)))
    if isinstance(got, dict):
        if set(got) == {"instant"} and isinstance(expected, dict) and set(expected) == {"instant"}:
            return _utc(got["instant"]) == _utc(expected["instant"])
        return (isinstance(expected, dict) and set(got) == set(expected)
                and all(bag_equal(got[k], expected[k]) for k in got))
    if isinstance(got, Digits) or isinstance(expected, Digits):
        try:
            return as_number(got) == as_number(expected)
        except Rejected:
            return False
    return got == expected


class Calculator:
    """One document, read by the standard's reference calculator."""

    def __init__(self, doc: dict):
        self.doc = doc
        self.calls = as_calls(doc)
        modules = F.read(N.module(SF.as_the_standard_writes_it(self.calls)), markdown=False)
        self.set = ModuleSet(modules + library())
        self.module = modules[0]
        self._statuses = None

    def statuses(self) -> dict[str, tuple[str, str]]:
        if self._statuses is None:
            self._statuses = {r.example.rpartition("/")[2]: (r.status, r.detail or "")
                              for r in run_all(self.set)
                              if r.example.rpartition("/")[0] == self.doc["module"]}
        return self._statuses

    def judged(self, name: str) -> list[str]:
        """What the reference calculator says of the call a message becomes."""
        c = self.calls["content"][name]
        if c.get("kind") != "call":
            return []
        kind = self.doc["content"].get(c["call"].get("action_kind"), {})
        _, _, wrong = SF.expand(kind, c["call"], SF.State(self.calls, c))
        if wrong:
            return ["the call does not fit its kind of action: " + "; ".join(wrong)]
        status, detail = self.statuses().get(name, ("not run", ""))
        return [] if status == "passed" else [f"the reference calculator: {status} {detail}"]

    def sent(self, name: str) -> dict:
        """See _sent; a message not sent (D-210) is its result, not a problem."""
        try:
            return self._sent(name)
        except NotSent as n:
            return {"not_sent": n.result}

    def _sent(self, name: str) -> dict:
        """The recipient, the address, and the content of a message, computed
        at the time of the decision to send."""
        c = self.doc["content"][name]
        zone, send = c.get("zone", "+00:00"), c["send"]
        mapping = self.doc["content"].get(send["mapping"], {})
        if mapping.get("form") != "outgoing_mapping":
            raise Problem(f"no outgoing mapping {send['mapping']!r}")
        run = _Run(self.set, self.set.find(self.module, name, (Example,)))
        store = FactStore(run.facts(), run.zone)
        entity = run.entities.get(send["about"])
        if entity is None:
            raise Problem(f"no such entity: {send['about']}")
        state = SF.State(self.doc, c)
        if not any(state.below(r["value"].get("concept"), mapping.get("concept"))
                   for r in state.in_force(send["about"], "type", send["at"])):
            raise Problem(f"{send['about']} is not a {mapping.get('concept')} at the time of the decision")
        T = SF.instant(send["at"], zone)
        evaluator = Evaluator(self.set, run.installed, store, T)

        def read(e, property_name, path=None):
            try:
                return evaluator.read_property(e, property_name, None, T, run.module, query=True)
            except V.NotComputable as n:
                if path is None:
                    raise Problem(f"{property_name} is not computable: {n}") from None
                # D-210: a field not computable - the message is not sent
                raise NotSent({"reason": "not_computable", "fields": [path]}) from None

        def out(v, what):
            if isinstance(v, V.Text):
                return {"text": v.content, **({"lang": v.language} if v.language else {})}
            if isinstance(v, bool):
                return {"yes_no": v}
            if isinstance(v, V.Number):
                if not v.unit.dimensionless:
                    raise Problem(f"{what}: a number with a unit is not sent; the rule divides by the unit")
                if not V.terminates(v.value):
                    raise Problem(f"{what}: a number that does not terminate")
                return number_value(v.value)
            if isinstance(v, dt.datetime):
                return {"instant": v.astimezone(zone_of(zone)).replace(microsecond=0).isoformat()}
            if isinstance(v, dt.date):
                return {"date": v.isoformat()}
            raise Problem(f"{what}: a {type(v).__name__} cannot be a field of a message")

        def one(f, e, key, path):
            """One field, or MISSING where an empty value leaves it out."""
            if "value" in f:
                return f["value"]
            if "task_token" in f:             # D-212: the token is mechanism, not content
                return {"task_token": True}
            if "property" in f:
                v = read(e, f["property"], path)
                return MISSING if v is V.EMPTY else out(v, key)
            if "list" in f:                   # D-212: a list of fixed length; an empty member left out
                got = [one(m, e, key, path + [str(i)]) for i, m in enumerate(f["list"])]
                return {"list": [g for g in got if g is not MISSING]}
            return {"fields": fields(f.get("fields", {}), e, path)}

        def fields(declared: dict, e, at=()) -> dict:
            result = {}
            for key, f in declared.items():
                if "each" not in f:
                    v = one(f, e, key, list(at) + [key])
                    if v is not MISSING:
                        result[key] = v
                else:
                    v = read(e, f["each"], list(at) + [key])
                    ones = [] if v is V.EMPTY else list(v.members) if isinstance(v, V.Collection) else [v]
                    if not all(isinstance(m, V.Entity) for m in ones):
                        raise Problem(f"{key}: 'each' names a property that gives entities")
                    listed = [fields(f.get("fields", {}), m, list(at) + [key]) for m in ones]
                    ordered = isinstance(v, V.Collection) and v.ordered
                    result[key] = listed if ordered or len(listed) < 2 else ("bag", listed)
            return result

        def call_path(p) -> str:
            """D-216: a fixed text, or parts - a property's value put in as one
            segment; an empty one leaves the call with no address."""
            if isinstance(p, str):
                return p
            got = ""
            for i, part in enumerate(p):
                if isinstance(part, str):
                    got += part
                    continue
                v = read(entity, part["property"], ["http", "path", str(i)])
                if v is V.EMPTY:
                    raise NotSent({"reason": "no_address"})
                v = out(v, "a part of the path")
                if "text" in v:
                    got += urllib.parse.quote(v["text"], safe="")
                elif "number" in v and re.fullmatch(r"-?[0-9]+", v["number"]):
                    got += v["number"]
                else:
                    raise Problem("a part of the path is a text or a whole number")
            return got

        result = {}
        d = mapping.get("destination", {})
        receiver = None
        if "recipient" in d:
            receiver = read(entity, d["recipient"])
            if not isinstance(receiver, V.Entity):
                raise Problem("the recipient is not an entity")
            result["recipient"] = receiver.identifier
        if "system" in d:
            result["system"] = setting_entity(state, d["system"], send["at"])
        if "address" in d:
            if receiver is not None:          # D-184, D-210: a property of the recipient's entity
                v = read(receiver, d["address"], ["address"])
                address = V.EMPTY if v is V.EMPTY else out(v, "the address")
            else:                             # D-209, D-215: for an outside system, a setting
                if self.doc["content"].get(d["address"], {}).get("setting") is not True:
                    raise Problem(f"the address of an outside system is a setting: {d['address']!r} is not")
                address = setting_text(state, d["address"], send["at"])
            if address is V.EMPTY:            # D-210: no address - the message is not sent
                raise NotSent({"reason": "no_address"})
            if "text" not in address:
                raise Problem("the address is a text")
            result["address"] = {"text": address["text"] + call_path(mapping.get("http", {}).get("path", ""))}
        result["fields"] = fields(mapping.get("fields", {}), entity)
        return result

    def message_out(self, name: str) -> list[str]:
        """What is wrong with the content an example states; empty if it is
        what the calculator gives."""
        c = self.doc["content"][name]
        stated = c.get("result", {})
        if c["kind"] == "answer" and not any(k in stated for k in ("fields", "recipient", "system", "address")):
            stated = None             # an answer states what comes back, not what was sent
        try:
            got = self.sent(name)
        except Problem as p:
            return [f"cannot be sent: {p}"]
        except Exception as e:
            return [f"cannot be computed: {type(e).__name__}: {e}"]
        if stated is None:
            return []
        if "not_sent" in got or "not_sent" in stated:
            if got.get("not_sent") != stated.get("not_sent"):
                return [f"not as stated: {show(got.get('not_sent', 'sent'))}"]
            return []
        found = []
        for part in ("recipient", "system", "address", "fields"):
            if part in got and not bag_equal(got[part], stated.get(part, MISSING)):
                found.append(f"{part} is not as stated: {show(got[part])}")
            elif part not in got and part in stated:
                found.append(f"{part} is stated, and the mapping has none")
        return found


class NotSent(Exception):
    """A message that is not sent, with its reason (D-210)."""
    def __init__(self, result: dict):
        super().__init__(result["reason"])
        self.result = result


def show(x) -> str:
    def plain(v):
        if isinstance(v, tuple):
            return [plain(m) for m in v[1]]
        if isinstance(v, dict):
            return {k: plain(w) for k, w in v.items()}
        return [plain(w) for w in v] if isinstance(v, list) else v
    return json.dumps(plain(x), ensure_ascii=False, sort_keys=True)


def on_the_wire(content):
    """The fields of a message as a tree of JSON. A stand-in for the channel,
    which is not designed: a text as a string, a number as its digits, a
    date and an instant as ISO 8601, a group as an object or an array."""
    def one(x):
        if isinstance(x, tuple):
            return ("bag", [on_the_wire(m) for m in x[1]])
        if isinstance(x, list):
            return [on_the_wire(m) for m in x]
        if set(x) == {"fields"}:
            return on_the_wire(x["fields"])
        if "number" in x:
            return Digits(x["number"])
        return next(x[k] for k in ("text", "yes_no", "date", "instant") if k in x)
    return {name: one(x) for name, x in content.items()}


# --- All of it, for one document -------------------------------------------

def examples(doc: dict, kinds=D.MESSAGE_KINDS) -> list[str]:
    return [n for n, c in doc["content"].items() if c["form"] == "example" and c.get("kind") in kinds]


def problems(doc: dict, options: Options = Options()) -> dict[str, list[str]]:
    """Every example of a message, with what is wrong with it."""
    found = {name: [] for name in examples(doc)}
    for name in examples(doc, ("message_in", "answer")):
        found[name] += message_in(doc, name, options)
    try:
        calculator = Calculator(doc)
    except Exception as e:
        return {name: [f"the document cannot be read: {type(e).__name__}: {e}"] for name in found}
    for name in found:
        kind = doc["content"][name]["kind"]
        if kind in ("message_in", "answer") and not found[name]:
            try:
                found[name] += calculator.judged(name)
            except Exception as e:
                found[name].append(f"cannot be judged: {type(e).__name__}: {e}")
        if kind in ("message_out", "answer"):
            found[name] += calculator.message_out(name)
    # A reaction that sends through a mapping of this document watches the
    # concept the mapping is about (the compiler's check, tried here).
    for r, card in doc["content"].items():
        target = doc["content"].get(card.get("consequence", {}).get("mapping")) if card["form"] == "reaction" else None
        if target is not None and target.get("concept") != card.get("concept"):
            for name in found:
                found[name].append(f"the reaction {r} watches another concept than its mapping is about")
    return found


def caught(doc: dict, options: Options = Options()) -> bool:
    try:
        return bool(D.check(doc)) or any(problems(doc, options).values())
    except Exception:
        return True


# --- M6: the pair ----------------------------------------------------------

PAIRS = [("demo/trade", "a_purchase_order_goes_out", "the_supplier_reads_it")]


def pair(doc: dict, sends: str, reads: str) -> list[str]:
    try:
        sent = on_the_wire(Calculator(doc).sent(sends)["fields"])
        read = read_message(doc["content"][reads]["message"]["text"])
    except (Problem, Rejected) as e:
        return [str(e)]
    return [] if bag_equal(sent, read) else ["the message sent is not the message read: " + show(sent)]


# --- M7: faults planted ----------------------------------------------------

def _set(path: list, value):
    def plant(doc):
        x = doc["content"]
        for key in path[:-1]:
            x = x[key]
        x[path[-1]] = value
    return plant


def _drop(path: list):
    def plant(doc):
        x = doc["content"]
        for key in path[:-1]:
            x = x[key]
        del x[path[-1]]
    return plant


def _formula_number(card, old, new):
    def plant(doc):
        hits = []

        def walk(x):
            if isinstance(x, dict):
                v = x.get("value") if x.get("op") == "value" else None
                if isinstance(v, dict) and v.get("number") == old:
                    hits.append(v)
                for w in x.values():
                    walk(w)
            elif isinstance(x, list):
                for w in x:
                    walk(w)
        walk(doc["content"][card]["formula"])
        assert hits, (card, old)
        for v in hits:
            v["number"] = new
    return plant


def _formula_text(card, old, new):
    def plant(doc):
        hits = []

        def walk(x):
            if isinstance(x, dict):
                v = x.get("value") if x.get("op") == "value" else None
                if isinstance(v, dict) and v.get("text") == old:
                    hits.append(v)
                for w in x.values():
                    walk(w)
            elif isinstance(x, list):
                for w in x:
                    walk(w)
        walk(doc["content"][card]["formula"])
        assert hits, (card, old)
        for v in hits:
            v["text"] = new
    return plant


def _code(mapping, part, code, choice):
    def plant(doc):
        for row in doc["content"][mapping]["given"][part]["codes"]:
            if row["code"] == code:
                row["choice"] = choice
                return
        raise AssertionError(code)
    return plant


S, P, C, T, R = "demo/stripe", "demo/shop", "demo/courier", "demo/trade", "demo/reminder"
PAYMENT, ORDER, STATUS = "stripe_payment_received", "shop_order_received", "courier_status"
FAULTS = [
    (S, "cents read as whole rupiah: no scale", _drop([PAYMENT, "given", "amount", "scale"])),
    (S, "the amount given another unit", _set([PAYMENT, "given", "amount", "unit"], {"USD": "1"})),
    (S, "the invoice found by another property", _set([PAYMENT, "entities", "invoice", "find"], "document_number")),
    (S, "the invoice read from another field", _set([PAYMENT, "entities", "invoice", "field"], ["data", "object", "customer"])),
    (S, "the mapping is for another type of message", _set([PAYMENT, "match", 0, "equals"], "invoice.created")),
    (S, "the valid time read as milliseconds", _set([PAYMENT, "valid", "time"], "unix_milliseconds")),
    (S, "no valid time on the card: the time received", _drop([PAYMENT, "valid"])),
    (S, "the number of the message read from another field", _set([PAYMENT, "number"], ["type"])),
    (S, "the mapping names another sender", _set([PAYMENT, "sender"], "web_shop")),
    (S, "a field of the invoice sent names another property",
     _set(["create_stripe_invoice", "fields", "amount", "property"], "total_in_rupiah")),
    (S, "a fixed value of the invoice sent changed",
     _set(["create_stripe_invoice", "fields", "currency", "value"], {"text": "usd"})),
    (S, "a field in a group of the invoice sent dropped",
     _drop(["create_stripe_invoice", "fields", "metadata", "fields", "invoice_number"])),
    (S, "the invoice sent to another path",
     _set(["create_stripe_invoice", "http", "path"], "/v1/customers")),
    (S, "the path of the call reads our number of the invoice, not Stripe's",
     _set(["finalize_stripe_invoice", "http", "path", 1, "property"], "document_number")),
    (S, "the part of the path read from the property left out",
     _set(["finalize_stripe_invoice", "http", "path"], "/v1/invoices/finalize")),
    (S, "a rule of the content: cents worked out by 0.1, not 0.01", _formula_number("total_in_cents", "0.01", "0.1")),
    (S, "the answer read by no mapping", _drop(["create_stripe_invoice", "answer"])),
    (S, "the answer no longer about the invoice sent: found by a field",
     _set(["stripe_invoice_created", "entities", "invoice"], {"field": ["id"], "find": "stripe_invoice_number"})),
    (S, "an example states another amount",
     _set(["a_payment_from_stripe", "result", "call", "entities", "payment", 0, "given", "amount", "number"], "1500000")),
    (S, "an example states a rejection where a call is made",
     _set(["a_payment_from_stripe", "result"], {"rejected": "entity_not_found"})),
    (S, "an example states another rule that rejects",
     _set(["a_payment_of_more_than_the_invoice", "result", "rejected_by"], "FACT-10")),
    (P, "the customer only found, never created",
     _set([ORDER, "entities", "customer"], {"field": ["order", "customer", "id"], "find": "shop_customer_number"})),
    (P, "the name given also for a customer found", _drop([ORDER, "given", "customer_name", "when_new"])),
    (P, "the identifier not given to a customer created", _drop([ORDER, "given", "customer_number"])),
    (P, "the lines read from another list", _set([ORDER, "entities", "line", "each"], ["order", "items"])),
    (P, "the item found by its name, not its SKU", _set([ORDER, "given", "item", "find"], "display_name")),
    (P, "the price with no unit", _drop([ORDER, "given", "unit_price", "unit"])),
    (P, "the quantity read from the price", _set([ORDER, "given", "quantity", "field"], ["price"])),
    (P, "the origin of a new customer: another choice", _set([ORDER, "given", "origin", "value"], {"choice": "walk_in"})),
    (P, "the valid time read as a date", _set([ORDER, "valid", "time"], "iso_date")),
    (P, "an example leaves out a line",
     lambda doc: doc["content"]["a_new_customer_arrives_with_the_order"]["result"]["call"]["entities"]["line"].pop()),
    (P, "an example names another rule of the standard for the late order",
     _set(["an_order_valid_before_its_customer", "result", "rejected_by"], "FACT-10")),
    (P, "an example states the late order as accepted",
     _drop(["an_order_valid_before_its_customer", "result", "rejected_by"])),
    (P, "an example states a customer as found, not new",
     _drop(["a_new_customer_arrives_with_the_order", "result", "call", "entities", "customer", 0, "new"])),
    (C, "a code mapped to another choice", _code(STATUS, "status", "RTS", "delivered")),
    (C, "the row 'otherwise' mapped to another choice", _set([STATUS, "given", "status", "otherwise"], "in_transit")),
    (C, "the row 'otherwise' dropped", _drop([STATUS, "given", "status", "otherwise"])),
    (C, "the time read as seconds, not milliseconds", _set([STATUS, "valid", "time"], "unix_seconds")),
    (C, "the shipment found by another property", _set([STATUS, "entities", "shipment", "find"], "reference")),
    (C, "an example states another status",
     _set(["a_delivery_reported", "result", "call", "entities", "shipment", 0, "given", "status"], {"choice": "returned"})),
    (T, "a field of a line sent names another property",
     _set(["purchase_order_out", "fields", "lines", "fields", "code", "property"], "own_item_code")),
    (T, "the lines sent as one group, not one for each line",
     _drop(["purchase_order_out", "fields", "lines", "each"])),
    (T, "the order sent to another address of the supplier",
     _set(["purchase_order_out", "destination", "address"], "account_number")),
    (T, "the date read as an instant", _set(["sales_order_in", "given", "ordered", "time"], "iso_instant")),
    (T, "the item found by another property", _set(["sales_order_in", "given", "item", "find"], "supplier_code")),
    (T, "the customer found by another field", _set(["sales_order_in", "entities", "customer", "field"], ["number"])),
    (T, "an example of the buyer states another quantity",
     _set(["a_purchase_order_goes_out", "result", "fields", "lines", 0, "quantity", "number"], "999")),
    (R, "the subject from the rule of the body", _set(["reminder_email", "fields", "subject", "property"], "reminder_body")),
    (R, "the recipient is the customer, not its contact", _set(["reminder_email", "destination", "recipient"], "customer")),
    (R, "the address from another property of the contact",
     _set(["reminder_email", "destination", "address"], "display_name")),
    (R, "a rule of the content: another word in the subject", _formula_text("reminder_subject", "Reminder: invoice ", "Invoice ")),
    (R, "the mapping is about another concept than its reaction watches", _set(["reminder_email", "concept"], "Customer")),
    (R, "an example states another address",
     _set(["a_reminder_in_english", "result", "address", "text"], "someone@else.example")),
]
# The stand-in read the other way: each must be seen by an example.
STAND_IN = [
    (S, "a number read through a machine fraction", Options(exact=False)),
    (P, "an identifier looked up at the valid time, not as known now", Options(find_at="valid")),
]


# --- M8: messages that do not fit ------------------------------------------

def _without(root, path):
    x = root
    for name in path[:-1]:
        x = x[name]
    del x[path[-1]]


def _with(root, path, value):
    x = root
    for name in path[:-1]:
        x = x[name]
    x[path[-1]] = value


def spoiled_messages(doc: dict, name: str):
    """Messages that differ from the one of an example in one way, each with
    the reason the mapping must reject it for: worked out from the card."""
    c = doc["content"][name]
    call = c["result"]["call"]
    mapping = doc["content"][call["mapping"]]
    kind = doc["content"][mapping["action_kind"]]
    declared = kind.get("entities", {})
    text = c["message"]["text"]
    root = read_message(text)

    def prefix(e):
        """The path to the first member that gives the entity `e`."""
        d = declared[e]
        own = mapping.get("entities", {}).get(e, {}).get("each")
        outer = prefix(d["within"]) if d.get("repeats") and d.get("within") else []
        return outer + (own + [0] if own else [])

    def walk(path):
        x = root
        for key in path:
            x = x[key]
        return x

    def changed(path, value=MISSING):
        other = copy.deepcopy(root)
        x = other
        for key in path[:-1]:
            x = x[key]
        if value is MISSING:
            del x[path[-1]]
        else:
            x[path[-1]] = value
        return write_message(other)

    yield "not JSON", text[:-1], "not_readable"
    yield "a list, not an object", "[" + text + "]", "not_readable"
    matched = [tuple(m["field"]) for m in mapping.get("match", [])]
    for m in mapping.get("match", []):
        yield f"the field {m['field']} of the match left out", changed(m["field"]), "no_mapping"
        yield f"the field {m['field']} of the match with another value", changed(m["field"], "something.else"), "no_mapping"
    if isinstance(mapping.get("number"), list) and tuple(mapping["number"]) not in matched:
        yield "the number of the message left out", changed(mapping["number"]), "field_missing"
        yield "the number of the message an object", changed(mapping["number"], {}), "not_a_value"
    if "valid" in mapping:
        yield "the valid time left out", changed(mapping["valid"]["field"]), "field_missing"
        yield "the valid time no time", changed(mapping["valid"]["field"], "yesterday"), "not_a_time"
        yield "the valid time a list", changed(mapping["valid"]["field"], []), "not_a_time"
    for e, s in mapping.get("entities", {}).items():
        if "each" in s:
            where = prefix(e)[:-1]
            if walk(where):
                outer = where[:-len(s["each"])]
                yield f"the list of {e} left out", changed(where), "field_missing"
                yield f"the list of {e} a text", changed(where, "none"), "not_a_value"
                del outer
        if "field" in s:
            where = prefix(e) + s["field"]
            yield f"the identifier of {e} left out", changed(where), "field_missing"
            yield f"the identifier of {e} set to null", changed(where, None), "field_missing"
            if "find" in s:
                yield f"the identifier of {e} unknown", changed(where, "no-such-identifier"), "entity_not_found"
            yield f"the identifier of {e} yes or no", changed(where, True), "not_a_value"
    for part, src in mapping.get("given", {}).items():
        g = kind["given"][part]
        e = g["entity"]
        if "field" not in src:
            continue
        ones = call.get("entities", {}).get(e, [])
        if not ones or part not in ones[0].get("given", {}):
            continue          # not read for this message
        where = prefix(e) + src["field"]
        if g.get("required"):
            yield f"the field of the required part {part} left out", changed(where), "field_missing"
        if "scale" in src or "unit" in src:
            yield f"the field of {part} not a number", changed(where, "12.5k"), "not_a_number"
            yield f"the field of {part} a number with a comma", changed(where, "1,5"), "not_a_number"
            yield f"the field of {part} yes or no", changed(where, True), "not_a_number"
        elif "time" in src:
            yield f"the field of {part} no time", changed(where, "31/10/2026"), "not_a_time"
        elif "find" in src:
            yield f"the field of {part} names no entity", changed(where, "no-such-identifier"), "entity_not_found"
        elif "codes" in src:
            yield f"the field of {part} an object", changed(where, {}), "not_a_value"
        else:
            yield f"the field of {part} an object", changed(where, {"x": "y"}), (
                "not_a_number" if doc["content"][g["property"]]["type"]["type"] == "number" else "not_a_value")


def reason_for(doc: dict, name: str, text: str) -> str:
    changed = copy.deepcopy(doc)
    changed["content"][name]["message"]["text"] = text
    try:
        apply(changed, name)
    except Rejected as r:
        return r.reason
    except Problem as p:
        return f"a problem: {p}"
    return "a call"


def with_a_twin(doc: dict, mapping: str) -> dict:
    changed = copy.deepcopy(doc)
    changed["content"][mapping + "_twin"] = copy.deepcopy(changed["content"][mapping])
    return changed


# --- M9: not well formed ---------------------------------------------------

def _card(card: str, forms: str = '"incoming_mapping":"1","outgoing_mapping":"1"') -> str:
    return '{"module":"a/b","version":"v1","forms":{"module":"1",' + forms + '},"content":{"m":' + card + '}}'


def _in(parts: str) -> str:
    return _card('{"form":"incoming_mapping",' + parts + '}')


def _out(parts: str) -> str:
    return _card('{"form":"outgoing_mapping",' + parts + '}')


def _example(kind: str, parts: str, forms: str = '"incoming_mapping":"1","outgoing_mapping":"1","example":"1"') -> str:
    return _card('{"form":"example","kind":"' + kind + '",' + parts + '}', forms)


NOT_WELL_FORMED = [
    ("a channel that is not on the list", _out('"channel":"fax"')),
    # D-208 - D-213, the parts added by the doors out
    ("a call with no shape", _out('"channel":"http"')),
    ("a method not on the list", _out('"channel":"http","http":{"method":"HEAD"}')),
    ("a GET with a body", _out('"channel":"http","http":{"method":"GET","body":"json"}')),
    ("a POST with no body", _out('"channel":"http","http":{"method":"POST"}')),
    ("a body in XML", _out('"channel":"http","http":{"method":"POST","body":"xml"}')),
    ("a header written as an object", _out('"channel":"http","http":{"method":"GET","headers":{"X-A":"1"}}')),
    ("a way of proving not on the list", _out('"destination":{"proof":{"way":"oauth_client"}}')),
    ("a header named for a signature", _out('"destination":{"proof":{"way":"body_signature","header":"X-Sig"}}')),
    ("an e-mail with a call's shape", _out('"channel":"email","http":{"method":"GET"}')),
    ("an e-mail with a body, not a text", _out('"channel":"email","fields":{"subject":{"property":"s"},"body":{"property":"b"}}')),
    ("an e-mail with a proof", _out('"channel":"email","destination":{"proof":{"way":"name_and_password"}}')),
    ("\"safe to send again\" written as false", _out('"safe_to_send_again":false')),
    ("a ceiling of 0", _out('"ceiling":"0"')),
    ("a ceiling that is not whole", _out('"ceiling":"2.5"')),
    ("a list of no fields", _out('"fields":{"a":{"list":[]}}')),
    ("a list and a property in one field", _out('"fields":{"a":{"list":[{"property":"p"}],"property":"p"}}')),
    ("a task token written as false", _out('"fields":{"a":{"task_token":false}}')),
    ("\"not sent\" with a reason not on the list",
     _example("message_out", '"result":{"not_sent":{"reason":"closed"}}')),
    ("\"no address\" naming fields",
     _example("message_out", '"result":{"not_sent":{"reason":"no_address","fields":[["a"]]}}')),
    ("\"not computable\" naming no field",
     _example("message_out", '"result":{"not_sent":{"reason":"not_computable"}}')),
    ("\"not sent\" with fields sent",
     _example("message_out", '"result":{"not_sent":{"reason":"no_address"},"fields":{"a":{"text":"x"}}}')),
    # D-216: the path of a call from a property
    ("a path of no parts", _out('"channel":"http","http":{"method":"GET","path":[]}')),
    ("a path of fixed parts only, as a list", _out('"channel":"http","http":{"method":"GET","path":["/a","/b"]}')),
    ("a part of the path that is a fixed value",
     _out('"channel":"http","http":{"method":"GET","path":["/a/",{"value":{"text":"b"}}]}')),
    ("a part of the path that is a number", _out('"channel":"http","http":{"method":"GET","path":["/a/",7]}')),
    ("a recipient and an outside system", _out('"destination":{"recipient":"contact","system":"stripe"}')),
    ("a secret held, not named: an unknown part", _out('"destination":{"key":"sk_live_1"}')),
    ("a field that is a property and a fixed value", _out('"fields":{"a":{"property":"p","value":{"text":"x"}}}')),
    ("a field that is a formula", _out('"fields":{"a":{"op":"this"}}')),
    ("a fixed value with a unit", _out('"fields":{"a":{"value":{"number":"5","unit":{"IDR":"1"}}}}')),
    ("a fixed value that is a percent", _out('"fields":{"a":{"value":{"percent":"5"}}}')),
    ("a fixed value that is a JSON number", _out('"fields":{"a":{"value":{"number":5}}}')),
    ("'each' on a field that is no group", _out('"fields":{"a":{"each":"lines","property":"p"}}')),
    ("a path written as text with dots", _in('"number":"data.id"')),
    ("a path with no part", _in('"number":[]')),
    # D-215: the number of a message in a header of the call
    ("a number in a header with no name", _in('"number":{"header":""}')),
    ("a number in a header and a field at once", _in('"number":{"header":"Idempotency-Key","field":["id"]}')),
    ("a header of a message written as an object",
     _example("message_in", '"message":{"text":"{}","headers":{"Idempotency-Key":"d1"}}')),
    ("a header of a message with no value",
     _example("message_in", '"message":{"text":"{}","headers":[{"name":"Idempotency-Key"}]}')),
    ("a match that is a formula", _in('"match":[{"op":"equal"}]')),
    ("a match with no value", _in('"match":[{"field":["type"]}]')),
    ("a time format that is not on the list", _in('"valid":{"field":["at"],"time":"dd/mm/yyyy"}')),
    ("a valid time with no format", _in('"valid":{"field":["at"]}')),
    ("two changes on one field", _in('"given":{"a":{"field":["x"],"scale":"0.01","time":"iso_date"}}')),
    ("a code table and a search", _in('"given":{"a":{"field":["x"],"codes":[],"find":"p"}}')),
    ("'otherwise' with no code table", _in('"given":{"a":{"field":["x"],"otherwise":"c"}}')),
    ("a code written twice", _in('"given":{"a":{"field":["x"],"codes":[{"code":"A","choice":"a"},{"code":"A","choice":"b"}]}}')),
    ("a code table as an object of codes", _in('"given":{"a":{"field":["x"],"codes":{"A":"a"}}}')),
    ("a scale of zero", _in('"given":{"a":{"field":["x"],"scale":"0"}}')),
    ("a scale of one written out", _in('"given":{"a":{"field":["x"],"scale":"1"}}')),
    ("a scale that is a JSON number", _in('"given":{"a":{"field":["x"],"scale":0.01}}')),
    ("a field and a fixed value", _in('"given":{"a":{"field":["x"],"value":{"text":"y"}}}')),
    ("a fixed value through a change", _in('"given":{"a":{"value":{"text":"y"},"time":"iso_date"}}')),
    ("'when_new' written as false", _in('"given":{"a":{"field":["x"],"when_new":false}}')),
    ("a part created by 'find_or_create'", _in('"given":{"a":{"field":["x"],"find_or_create":"p"}}')),
    ("an entity found and found or created", _in('"entities":{"c":{"field":["x"],"find":"p","find_or_create":"p"}}')),
    ("an entity found with no field", _in('"entities":{"c":{"find":"p"}}')),
    ("an entity given a field and no search", _in('"entities":{"c":{"field":["x"]}}')),
    ("the entity sent, and a search", _in('"entities":{"c":{"about":true,"field":["x"],"find":"p"}}')),
    ("'about' written as false", _in('"entities":{"c":{"about":false}}')),
    ("a formula in an incoming mapping", _in('"given":{"a":{"op":"this"}}')),
    ("a message in with a decision to send", _example("message_in", '"send":{"mapping":"m"}')),
    ("a message out with a message received", _example("message_out", '"message":{"text":"{}"}')),
    ("an answer that names its sender", _example("answer", '"message":{"sender":"stripe","text":"{}"}')),
    ("a message with an action", _example("message_in", '"action":{"facts":[]}')),
    ("a message with questions", _example("message_out", '"questions":[]')),
    ("a result that is a call and a rejection by the mapping",
     _example("message_in", '"result":{"call":{"mapping":"m"},"rejected":"no_mapping"}')),
    ("a result that is neither", _example("message_in", '"result":{}')),
    ("a rejection for a reason that is not on the list", _example("message_in", '"result":{"rejected":"bad_luck"}')),
    ("a rejection by the mapping, and a rule", _example("message_in", '"result":{"rejected":"no_mapping","rejected_by":"c"}')),
    ("a content stated with a unit", _example("message_out", '"result":{"fields":{"a":{"number":"5","unit":{"IDR":"1"}}}}')),
    ("a content stated as an entity", _example("message_out", '"result":{"fields":{"a":{"entity":"x"}}}')),
    ("a message kept as a JSON object, not as text", _example("message_in", '"message":{"text":{"id":"1"}}')),
    ("a result on an example of another kind", _card('{"form":"example","kind":"compute","result":{"rejected":"no_mapping"}}', '"example":"1"')),
    ("the form incoming_mapping used and not stated", _card('{"form":"incoming_mapping"}', '"example":"1"')),
    ("the form outgoing_mapping used and not stated", _card('{"form":"outgoing_mapping"}', '"example":"1"')),
    ("an example of a message in, its form not stated", _example("message_in", '"message":{"text":"{}"}', '"example":"1"')),
    ("an example of a message out, its form not stated", _example("message_out", '"send":{"mapping":"m"}', '"example":"1"')),
]
HALF_DONE = _card('{"form":"incoming_mapping","sender":"stripe","given":{"amount":{}},"entities":{"invoice":{}}}')


# --- The run ---------------------------------------------------------------

def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    X.install()
    rng = random.Random(20261114)
    count, different = collections.Counter(), collections.Counter()
    docs = {}
    for f in SAMPLES:
        doc = D.load(f.read_text(encoding="utf-8"))
        docs[doc["module"]] = doc
        count["documents"] += 1
        for c in doc["content"].values():
            if c["form"] in ("incoming_mapping", "outgoing_mapping"):
                count["mappings: " + c["form"]] += 1
            if c["form"] == "example" and c.get("kind") in D.MESSAGE_KINDS:
                count["examples: " + c["kind"]] += 1
                result = c.get("result", {})
                count["examples that state a rejection by the mapping"] += "rejected" in result
                count["examples that state a rejection by a rule"] += "rejected_by" in result
        # M1
        bad = D.check(doc)
        different["M1. not well formed"] += bool(bad)
        for p in bad[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        # M2
        other = json.dumps(shuffled(doc, rng), indent=rng.choice([None, 1, 7]), ensure_ascii=rng.choice([True, False]))
        different["M2. fingerprint differs in another writing"] += (
            D.fingerprint(D.load(other)) != D.fingerprint(doc)
            or D.fingerprint(D.load(D.pretty(doc))) != D.fingerprint(doc))
        # M10
        try:
            N.module(doc)
            different["M10. written back, though it cannot be"] += 1
        except N.CannotWrite:
            different["M10. written back, though it cannot be"] += 0
        # M3, M4, M5
        calculator = Calculator(doc)
        for name in examples(doc):
            kind = doc["content"][name]["kind"]
            if kind in ("message_in", "answer"):
                found = message_in(doc, name)
                count["M3. messages read"] += 1
                different["M3. a message does not become what its example states"] += bool(found)
                for p in found:
                    print(f"  M3 {f.name} {name}: {p}")
                if not found and "call" in doc["content"][name]["result"]:
                    found = calculator.judged(name)
                    count["M4. calls judged by the reference calculator"] += 1
                    different["M4. the reference calculator does not agree"] += bool(found)
                    for p in found:
                        print(f"  M4 {f.name} {name}: {p}")
            if kind in ("message_out", "answer"):
                found = calculator.message_out(name)
                count["M5. messages computed"] += 1
                if not found:
                    sent = calculator.sent(name)
                    count["M5. fields and parts of a destination compared"] += _leaves(sent)
                different["M5. a content is not what its example states"] += bool(found)
                for p in found:
                    print(f"  M5 {f.name} {name}: {p}")
        # M8
        for name in examples(doc, ("message_in",)):
            if "call" not in doc["content"][name]["result"]:
                continue
            for what, text, reason in spoiled_messages(doc, name):
                count["M8. messages spoiled"] += 1
                got = reason_for(doc, name, text)
                if got != reason:
                    different["M8. a spoiled message not rejected as expected"] += 1
                    print(f"  M8 {f.name} {name}: {what}: expected {reason}, got {got}")
            mapping = doc["content"][name]["result"]["call"]["mapping"]
            count["M8. messages spoiled"] += 1
            twin = with_a_twin(doc, mapping)
            try:
                apply(twin, name)
                got = "a call"
            except Rejected as r:
                got = r.reason
            if got != "several_mappings":
                different["M8. a spoiled message not rejected as expected"] += 1
                print(f"  M8 {f.name} {name}: a second mapping that fits: got {got}")
    for key in ("M3. a message does not become what its example states",
                "M4. the reference calculator does not agree",
                "M5. a content is not what its example states",
                "M8. a spoiled message not rejected as expected"):
        different[key] += 0
    # M6
    for module, sends, reads in PAIRS:
        count["M6. pairs"] += 1
        found = pair(docs[module], sends, reads)
        different["M6. the message sent is not the message read"] += bool(found)
        for p in found:
            print(f"  M6 {module}: {p}")
    # M7
    for module, what, plant in FAULTS:
        changed = copy.deepcopy(docs[module])
        plant(changed)
        assert D.canonical(changed) != D.canonical(docs[module]), what
        count["M7. faults planted in a document"] += 1
        if not caught(changed):
            different["M7. fault not caught"] += 1
            print(f"  NOT CAUGHT {module}: {what}")
    for module, what, options in STAND_IN:
        count["M7. readings of the stand-in turned the other way"] += 1
        if not caught(docs[module], options):
            different["M7. fault not caught"] += 1
            print(f"  NOT CAUGHT {module}: {what}")
    different["M7. fault not caught"] += 0
    # M9
    for what, text in NOT_WELL_FORMED:
        try:
            refused = bool(D.check(D.load(text)))
        except D.DocumentError:
            refused = True
        count["M9. not well formed, tried"] += 1
        different["M9. not well formed, yet accepted"] += not refused
        if not refused:
            print(f"  ACCEPTED: {what}")
    different["M9. half-done draft refused"] = int(bool(D.check(D.load(HALF_DONE))))

    for k in sorted(count):
        print(f"{k}: {count[k]}")
    print()
    for k in sorted(different):
        print(f"{k}: {different[k]}")
    total = sum(different.values())
    print(f"\nRESULT: {'PASS' if total == 0 else 'FAIL'} ({total} differences)")
    return 0 if total == 0 else 1


def _leaves(sent: dict) -> int:
    """The values compared: the parts of the destination, and every field."""
    def fields(content: dict) -> int:
        total = 0
        for x in content.values():
            if isinstance(x, tuple):
                x = x[1]
            if isinstance(x, list):
                total += sum(fields(m) for m in x)
            elif set(x) == {"fields"}:
                total += fields(x["fields"])
            else:
                total += 1
        return total
    return len([k for k in sent if k != "fields"]) + fields(sent.get("fields", {}))


if __name__ == "__main__":
    sys.exit(main())
