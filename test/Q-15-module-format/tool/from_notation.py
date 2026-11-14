"""The translator: the standard's reference notation -> module documents.

Built on the reader of the standard's reference calculator, so that the
notation is read by one program only. An importer, never a second compiler:
it does not look up what a name means, with one exception - the value of a
fact in an example is read according to the value type of its property, as
appendix A §2.9 requires, and for that the property is looked up with the
calculator's own lookup.

Whatever the document cannot hold stops the translation with an error.
Nothing is dropped silently.
"""

from __future__ import annotations

import datetime as dt
import re
import sys
from contextlib import contextmanager
from fractions import Fraction
from pathlib import Path

REFERENCE = Path(__file__).resolve().parents[4] / "uniti-standard" / "reference"
sys.path.insert(0, str(REFERENCE))

from calculator import reader as R                                    # noqa: E402
from calculator.examples import _ASK_RE, _FACT_LINE, _FACT_TAIL, KIND_WORDS, _normalize  # noqa: E402
from calculator.module_set import ModuleSet                            # noqa: E402
from calculator.values import (                                        # noqa: E402
    UTC, Number, NotationError, Text, Unit, parse_numeral, parse_time, parse_unit, parse_zone, terminates)


class CannotHold(Exception):
    """The notation says something the document has no place for."""


# --- Percent ---------------------------------------------------------------
# The reader turns `5%` into the number 0.05 and forgets the percent sign. The
# document keeps it, so that a card shows `5%` again. The reader is wrapped
# here, not changed: a percent token carries a Number of this kind.

class Percent(Number):
    """A number written as a percent; its value is already divided by 100."""


_tokenize_line = R._tokenize_line


def _tokenize_keeping_percent(content, lineno, default_zone):
    return [R.Token(t.kind, t.text, Percent(t.value.value), t.lineno)
            if t.kind == "value" and isinstance(t.value, Number) and t.text.endswith("%") else t
            for t in _tokenize_line(content, lineno, default_zone)]


@contextmanager
def percent_kept():
    """While translating only: the calculator itself must run on the reader
    as it is."""
    R._tokenize_line = _tokenize_keeping_percent
    try:
        yield
    finally:
        R._tokenize_line = _tokenize_line


# --- Values ----------------------------------------------------------------

def number_text(x: Fraction) -> str:
    """One way of writing an exact number: digits, a point, no zeros to spare."""
    if not terminates(x):
        raise CannotHold(f"a number that is not a finite decimal: {x}")
    sign, x = ("-" if x < 0 else ""), abs(x)
    whole, remaining = divmod(x.numerator, x.denominator)
    decimals = ""
    while remaining:
        remaining *= 10
        d, remaining = divmod(remaining, x.denominator)
        decimals += str(d)
    return sign + str(whole) + ("." + decimals if decimals else "")


def powers(unit: Unit) -> dict:
    return {code: str(p) for code, p in unit.parts}


def time_text(t) -> str:
    """ISO 8601: a date, or an instant that always names its offset."""
    if isinstance(t, dt.datetime):
        if t.microsecond or t.utcoffset() is None or t.utcoffset().seconds % 60:
            raise CannotHold(f"an instant finer than a second, or without a zone: {t}")
        return t.isoformat(timespec="seconds")
    return t.isoformat()


def value(x) -> dict:
    """A fixed value (appendix A §2.3)."""
    if isinstance(x, Percent):
        return {"percent": number_text(x.value * 100)}
    if isinstance(x, Number):
        result = {"number": number_text(x.value)}
        if not x.unit.dimensionless:
            result["unit"] = powers(x.unit)
        return result
    if isinstance(x, Text):
        return {"text": x.content, "lang": x.language} if x.language else {"text": x.content}
    if isinstance(x, bool):
        return {"yes_no": x}
    if isinstance(x, dt.datetime):
        return {"instant": time_text(x)}
    if isinstance(x, dt.date):
        return {"date": time_text(x)}
    raise CannotHold(f"a fixed value of an unknown kind: {x!r}")


# --- Formulas --------------------------------------------------------------

BINARY = {"+": "add", "−": "subtract", "×": "multiply", "÷": "divide", "=": "equal",
          "≠": "not_equal", "<": "less", "≤": "at_most", ">": "greater", "≥": "at_least",
          "in": "in", "and": "and", "or": "or"}


def tree(n) -> dict:
    """The expression tree of the reader, node for node."""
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
    raise CannotHold(f"a node of an unknown kind: {n!r}")


def argument(a) -> dict:
    if isinstance(a, R.Binder):
        return {"bind": list(a.names), "body": tree(a.body)}
    if isinstance(a, R.UnitLiteral):
        return {"unit": powers(a.unit)}
    return tree(a)


# --- Cards -----------------------------------------------------------------

ONCE_BY_LANGUAGE = ("label", "definition", "message")
MANY_BY_LANGUAGE = ("includes", "excludes", "note")


def card_parts(entry: R.ContentItem, allowed: tuple[str, ...]) -> dict:
    """The parts of a card, as written (appendix A §2.8)."""
    result: dict = {}
    for keyword, text in entry.card:
        word, _, language = keyword.partition(".")
        where = f"{entry.address}: card part {keyword!r}"
        if word not in allowed:
            raise CannotHold(f"{where} has no place on this card")
        if word in ONCE_BY_LANGUAGE or word in MANY_BY_LANGUAGE:
            if not language:
                raise CannotHold(f"{where} names no language")
            if word in ONCE_BY_LANGUAGE:
                if language in result.setdefault(word, {}):
                    raise CannotHold(f"{where} is written twice")
                result[word][language] = text
            else:
                result.setdefault(word, {}).setdefault(language, []).append(text)
        elif language:
            raise CannotHold(f"{where} takes no language")
        elif word == "personal":
            if text not in ("yes", "no"):
                raise CannotHold(f"{where}: write yes or no")
            result["personal"] = text == "yes"
        elif word == "parent":
            result["parent"] = text
        elif word in R.BRIDGES:
            result.setdefault("bridges", []).append({"relation": word, "target": text})
        else:
            raise CannotHold(f"{where} is not known")
    if [(b["relation"], b["target"]) for b in result.get("bridges", [])] != entry.bridges:
        raise CannotHold(f"{entry.address}: the bridges were not all carried over")
    return result


def value_type(t: R.ValueType) -> dict:
    result = {"type": t.type_name}
    if t.to is not None:
        result["to"] = t.to
    if t.quantity is not None:
        result["quantity"] = {name: str(p) for name, p in t.quantity.items()}
    if t.direction is not None:
        result["direction"] = t.direction
    if t.many:
        result["many"] = True
    return result


TEXT_PARTS = ("label", "definition", "includes", "excludes", "note") + R.BRIDGES


def card(entry: R.ContentItem, module_set: ModuleSet) -> dict:
    if isinstance(entry, R.Concept):
        return {"form": "concept", **card_parts(entry, TEXT_PARTS + ("parent",))}
    if isinstance(entry, R.Property):
        return {"form": "property", "type": value_type(entry.value_type),
                **card_parts(entry, TEXT_PARTS + ("personal",))}
    if isinstance(entry, R.ChoiceList):
        kind = "code" if entry.code else "open" if entry.is_open else "closed"
        return {"form": "choice_list", "kind": kind, "choices": list(entry.choices),
                **card_parts(entry, TEXT_PARTS)}
    if isinstance(entry, R.ChoiceItem):
        return {"form": "choice", "list": entry.choice_list, **card_parts(entry, TEXT_PARTS)}
    if isinstance(entry, R.Rule):
        result = {"form": entry.kind, "formula": tree(entry.expression)}
        if entry.concept is not None:
            result["concept"] = entry.concept
        if entry.parameters:
            result["parameters"] = list(entry.parameters)
        if entry.result is not None:
            result["result"] = value_type(entry.result)
        if entry.is_open is not None:
            result["open"] = entry.is_open
        if entry.to is not None:
            result["to"] = {"concept": entry.to[0], "property": entry.to[1]}
        result.update(card_parts(entry, TEXT_PARTS + ("personal", "message")))
        if result.get("message", {}) != entry.messages:
            raise CannotHold(f"{entry.address}: the messages were not all carried over")
        return result
    if isinstance(entry, R.Example):
        return example(entry, module_set)
    raise CannotHold(f"{entry.address}: content of an unknown kind")


# --- Examples (appendix A §2.9) --------------------------------------------

SINGLE_PARTS = ("kind", "title", "explanation", "domain", "zone", "status", "reason", "replaced_by", "facts")
_TEXT_VALUE = re.compile(r'"((?:[^"]|"")*)"(?:@([A-Za-z]+(?:-[A-Za-z0-9]+)*))?')


class _Example:
    def __init__(self, entry: R.Example, module_set: ModuleSet):
        self.entry, self.module, self.module_set = entry, entry.module, module_set
        self.single: dict[str, R.Part] = {}
        self.following: list[R.Part] = []
        for b in entry.parts:
            if b.keyword in ("ask", "result", "action"):
                self.following.append(b)
            elif b.keyword in SINGLE_PARTS and b.keyword not in self.single:
                self.single[b.keyword] = b
            else:
                raise CannotHold(f"{entry.address}: example part {b.keyword!r} is unknown or written twice")
        z = self.single.get("zone")
        self.zone = parse_zone(z.text()) if z else UTC

    def time(self, text: str) -> str:
        return time_text(parse_time(_normalize(text), self.zone))

    def fact(self, line: R.Line) -> dict:
        where = f"{self.entry.address}, line {line.lineno}"
        m = _FACT_LINE.match(line.content)
        if not m:
            raise CannotHold(f"{where}: fact line cannot be read")
        label, entity, property_name, remaining = m.groups()
        value_text = ""
        if remaining.startswith('"'):
            mq = re.match(r'"(?:[^"]|"")*"(?:@\S+)?', remaining)
            value_text, remaining = mq.group(), remaining[mq.end():]
        mb = re.search(r"(?:^|\s)valid\s+", remaining)
        if not mb:
            raise CannotHold(f"{where}: a fact names its valid time")
        value_text = (value_text or remaining[:mb.start()]).strip()
        valid, recorded, kind_word, target = _FACT_TAIL.match(remaining[mb.end():]).groups()
        result = {"entity": entity, "property": property_name}
        if label:
            result["label"] = label
        if value_text:
            result["value"] = self.fact_value(value_text, property_name, where)
        result["valid"] = self.time(valid)
        if recorded:
            result["recorded"] = self.time(recorded)
        if kind_word:
            result["kind"], result["target"] = KIND_WORDS[kind_word], target
        return result

    def fact_value(self, text: str, property_name: str, where: str) -> dict:
        """Read according to the value type of the property (appendix A §2.9)."""
        if property_name == "type":
            return {"concept": text}
        t = self.module_set.find(self.module, property_name, (R.Property,)).value_type
        if t.type_name == "number":
            part = text.split(maxsplit=1)
            if part[0].endswith("%"):
                if len(part) > 1:
                    raise CannotHold(f"{where}: a percent has no unit")
                return {"percent": number_text(parse_numeral(part[0]) * 100)}
            unit = parse_unit(part[1]) if len(part) > 1 else Unit()
            return value(Number(parse_numeral(part[0]), unit))
        if t.type_name == "text":
            m = _TEXT_VALUE.fullmatch(text)
            if not m:
                raise CannotHold(f"{where}: text is written between quotation marks")
            return value(Text(m.group(1).replace('""', '"'), m.group(2)))
        if t.type_name == "yes_no":
            if text not in ("yes", "no"):
                raise CannotHold(f"{where}: write yes or no")
            return {"yes_no": text == "yes"}
        if t.type_name in ("date", "instant"):
            return value(parse_time(_normalize(text), self.zone))
        return {"choice" if t.type_name == "choice" else "entity": text}

    def result(self, b: R.Part, of_action: bool) -> dict:
        text = b.text()
        if of_action:
            if text == "accepted":
                return {"accepted": True}
            parts = [x.strip() for x in text.split(",")]
            if not parts[0].startswith("rejected by "):
                raise CannotHold(f"{self.entry.address}: the result of an action is accepted or rejected by")
            result = {"rejected_by": parts[0][len("rejected by "):].strip()}
            for x in parts[1:]:
                keyword, _, content = x.partition(" ")
                if keyword == "entity" and "entity" not in result:
                    result["entity"] = content.strip()
                elif keyword == "at" and "at" not in result:
                    result["at"] = self.time(content)
                else:
                    raise CannotHold(f"{self.entry.address}: result part {x!r}")
            return result
        if text == "empty":
            return {"empty": True}
        if text.startswith("not computable:"):
            return {"not_computable": text.split(":", 1)[1].strip()}
        return {"value": tree(R.parse_text(text, self.zone, b.lineno))}

    def document(self) -> dict:
        address = self.entry.address
        result: dict = {"form": "example"}
        for keyword in ("kind", "title", "explanation", "domain", "status", "reason", "replaced_by"):
            if keyword in self.single:
                b = self.single[keyword]
                result[keyword] = b.text()
        if "zone" in self.single:
            minutes = int(self.zone.utcoffset(None).total_seconds()) // 60
            result["zone"] = f"{'-' if minutes < 0 else '+'}{abs(minutes) // 60:02d}:{abs(minutes) % 60:02d}"
        if "facts" in self.single:
            b = self.single["facts"]
            facts: dict = {}
            if b.content.startswith("as in "):
                facts["as_in"] = b.content[len("as in "):].strip()
            elif b.content.startswith("recorded "):
                facts["recorded"] = self.time(b.content[len("recorded "):])
            elif b.content:
                raise CannotHold(f"{address}: write facts recorded … or facts as in …")
            facts["rows"] = [self.fact(line) for line in b.continuation]
            result["facts"] = facts

        keywords = [b.keyword for b in self.following]
        k = 0
        if keywords[:2] == ["action", "result"]:
            b = self.following[0]
            action: dict = {}
            for part_text in b.content.split(","):
                keyword, _, content = part_text.strip().partition(" ")
                if keyword not in ("recorded", "actor", "approver") or keyword in action:
                    raise CannotHold(f"{address}: action part {keyword!r}")
                action[keyword] = self.time(content) if keyword == "recorded" else content.strip()
            action["facts"] = [self.fact(line) for line in b.continuation]
            action["result"] = self.result(self.following[1], of_action=True)
            result["action"] = action
            k = 2
        if keywords[k:] != ["ask", "result"] * ((len(keywords) - k) // 2):
            raise CannotHold(f"{address}: an example holds an action with its result, "
                             f"then pairs of ask and result; found {keywords}")
        questions = []
        while k < len(self.following):
            b = self.following[k]
            m = _ASK_RE.match(b.text())
            if not m:
                raise CannotHold(f"{address}: write ask entity.property  T: …  R: …")
            n = R.parse_text(m.group(1), self.zone, b.lineno)
            if not (isinstance(n, R.Dot) and isinstance(n.base, R.Name)):
                raise CannotHold(f"{address}: a question is written entity.property")
            question = {"entity": n.base.name, "property": n.name}
            if n.arguments is not None:
                question["args"] = [tree(a) for a in n.arguments]
            question["T"], question["R"] = self.time(m.group(2)), self.time(m.group(3))
            question["result"] = self.result(self.following[k + 1], of_action=False)
            questions.append(question)
            k += 2
        if questions:
            result["questions"] = questions
        return result


def example(entry: R.Example, module_set: ModuleSet) -> dict:
    return _Example(entry, module_set).document()


# --- Modules ---------------------------------------------------------------

FORM_VERSIONS = {form: "1" for form in (
    "module", "concept", "property", "choice_list", "choice", "applies_to", "computed",
    "helper", "constraint", "contribution", "example", "formula")}


def name_the_facts(content: dict) -> None:
    """In the document every fact of an example has a label, so that a
    writing tool reaches it by name; the notation makes a label optional. A
    fact written without one is named after its example here: `rental_1`,
    `rental_2`, …. A plain `n1` would not do: "facts as in" shares the labels
    of the example it reads, also across modules (conformance 09), so a label
    must be unique along that chain - and the translator looks nothing up."""
    examples = {name: c for name, c in content.items() if c["form"] == "example"}
    facts = {name: c.get("facts", {}).get("rows", []) + c.get("action", {}).get("facts", [])
             for name, c in examples.items()}
    taken = {f["label"] for rows in facts.values() for f in rows if "label" in f}
    for name, rows in facts.items():
        n = 0
        for f in rows:
            if "label" not in f:
                n += 1
                while f"{name}_{n}" in taken:
                    n += 1
                f["label"] = f"{name}_{n}"
                if not re.fullmatch(r"[a-z][a-z0-9_]*", f["label"]):
                    raise CannotHold(f"{name}: no label can be made from this name")


def document(m: R.Module, module_set: ModuleSet) -> dict:
    """One module version as one document."""
    with percent_kept():
        return _document(m, module_set)


def _document(m: R.Module, module_set: ModuleSet) -> dict:
    doc: dict = {"module": m.address, "version": m.version}
    if len({a for a, _ in m.uses}) != len(m.uses):
        raise CannotHold(f"{m.full_name}: a module is used twice")
    if m.uses:
        doc["uses"] = dict(m.uses)

    in_lists = {(entry.name, c) for entry in m.content.values()
                if isinstance(entry, R.ChoiceList) for c in entry.choices}
    content = {}
    for name, entry in m.content.items():
        if isinstance(entry, R.ChoiceItem) and (entry.choice_list, name) in in_lists:
            continue  # written inside its list
        content[name] = card(entry, module_set)
    if content:
        doc["content"] = content
    name_the_facts(content)

    applies: dict = {}
    for a in m.applies_to:
        properties = applies.setdefault(a.concept, {})
        for name, required in a.properties:
            if name in properties:
                raise CannotHold(f"{m.full_name}: {name} applies to {a.concept} twice")
            properties[name] = {"required": True} if required else {}
    if applies:
        doc["applies_to"] = applies

    used = {"module"} | {c["form"] for c in content.values()}
    if applies:
        used.add("applies_to")
    if any("formula" in c or c["form"] == "example" for c in content.values()):
        used.add("formula")
    doc["forms"] = {form: FORM_VERSIONS[form] for form in sorted(used)}
    return doc


def read(text: str, *, markdown: bool) -> list[R.Module]:
    with percent_kept():
        return R.read(text, markdown=markdown)
