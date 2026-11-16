"""The way back: a module document -> the standard's reference notation.

This is the first generated view (the default view of a formula is the
standard's notation), and the second half of the proof "there and back".
It reads only the document, never the reader's objects.

A document that the notation cannot write - a rule with no formula yet, a
form of the system - raises CannotWrite.
"""

from __future__ import annotations

import datetime as dt
from fractions import Fraction


class CannotWrite(Exception):
    """The document holds something the standard's notation cannot write."""


# --- Values ----------------------------------------------------------------

MONTHS = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
SUPERSCRIPT = {1: "", 2: "²", 3: "³"}


def number(text: str) -> str:
    """With a thousands comma and the minus sign of the notation."""
    sign = "−" if text.startswith("-") else ""
    whole, _, decimals = text.lstrip("-").partition(".")
    return sign + f"{int(whole):,}" + ("." + decimals if decimals else "")


def powers(p: dict) -> str:
    """`IDR/day`, `cm³/kg`, `money/duration`: codes in order, as the
    calculator writes them."""
    def one(code, n):
        if n not in SUPERSCRIPT:
            raise CannotWrite(f"the power {n} of {code} has no way of being written")
        return code + SUPERSCRIPT[n]
    parts = sorted((code, int(n)) for code, n in p.items())
    top = [one(code, n) for code, n in parts if n > 0]
    if not top:
        raise CannotWrite(f"a unit with nothing above the line: {p}")
    return "·".join(top) + "".join("/" + one(code, -n) for code, n in parts if n < 0)


def zone(offset: str) -> str:
    sign, hours, minutes = offset[0], int(offset[1:3]), int(offset[4:6])
    if hours == 0 and minutes == 0:
        return "UTC"
    return f"UTC{'+' if sign == '+' else '−'}{hours}" + (f":{minutes:02d}" if minutes else "")


def time(text: str, default_offset: str | None = None) -> str:
    """`6 Oct 2026`, or `6 Oct 2026 09:00 UTC+7`. Inside an example, the zone
    of an instant is left out when it is the zone of the example."""
    if "T" not in text:
        d = dt.date.fromisoformat(text)
        return f"{d.day} {MONTHS[d.month - 1]} {d.year}"
    d, clock, offset = dt.date.fromisoformat(text[:10]), text[11:19], text[19:]
    if clock.endswith(":00"):
        clock = clock[:5]
    result = f"{d.day} {MONTHS[d.month - 1]} {d.year} {clock}"
    return result if offset == default_offset else f"{result} {zone(offset)}"


def quoted(v: dict) -> str:
    return '"' + v["text"].replace('"', '""') + '"' + (f"@{v['lang']}" if "lang" in v else "")


def value(v: dict, default_offset: str | None = None) -> str:
    if "percent" in v:
        return number(v["percent"]) + "%"
    if "number" in v:
        return number(v["number"]) + (" " + powers(v["unit"]) if "unit" in v else "")
    if "text" in v:
        return quoted(v)
    if "yes_no" in v:
        return "yes" if v["yes_no"] else "no"
    if "date" in v:
        return time(v["date"])
    if "instant" in v:
        return time(v["instant"], default_offset)
    for kind in ("choice", "entity", "concept"):
        if kind in v:
            return v[kind]
    raise CannotWrite(f"a value of an unknown kind: {v}")


# --- Formulas (appendix A §2.6, §2.7) --------------------------------------

SYMBOL = {"add": "+", "subtract": "−", "multiply": "×", "divide": "÷", "equal": "=",
          "not_equal": "≠", "less": "<", "at_most": "≤", "greater": ">", "at_least": "≥",
          "in": "in", "and": "and", "or": "or"}
# The reading order of §2.6, from the tightest. A node is put in parentheses
# when it binds more loosely than its place allows.
LEVEL = {"negate": 2, "multiply": 3, "divide": 3, "add": 4, "subtract": 4,
         "equal": 5, "not_equal": 5, "less": 5, "at_most": 5, "greater": 5, "at_least": 5, "in": 5,
         "not": 6, "and": 7, "or": 8, "with": 9, "if": 10, "let": 11}
# For each two-sided operation: the loosest level allowed on its left and right.
SIDES = {3: (3, 2), 4: (4, 3), 5: (4, 4), 7: (7, 6), 8: (8, 7)}
NAMED_ORDER = ("by", "of", "in", "to", "order_by", "descending", "initial", "step",
               "until", "limit", "from", "count", "with")   # the last six: the system's extensions


def formula(n: dict, loosest: int = 11) -> str:
    """One formula. A `let` takes its own line, so the text may hold line
    breaks."""
    level = LEVEL.get(n["op"], 1)
    text = _formula(n)
    if level <= loosest:
        return text
    return f"(\n{text}\n)" if n["op"] == "let" else f"({text})"


def _formula(n: dict) -> str:
    op, f = n["op"], formula
    if op == "value":
        return value(n["value"])
    if op == "name":
        return n["name"]
    if op in ("this", "T", "this_action", "contributions"):
        return op
    if op == "get":
        args = "(" + ", ".join(f(a, 10) for a in n["args"]) + ")" if "args" in n else ""
        return f"{f(n['from'], 1)}.{n['name']}{args}"
    if op == "call":
        named = n.get("named", {})
        args = [_argument(a) for a in n["args"]]
        args += [f"{k}: {_argument(named[k])}" for k in NAMED_ORDER if k in named]
        return f"{n['name']}({', '.join(args)})"
    if op == "helper":
        return f"{n['name']}({', '.join(f(a, 10) for a in n['args'])})"
    if op == "negate":
        return "−" + f(n["x"], 2)
    if op == "not":
        return "not " + f(n["x"], 6)
    if op in SYMBOL:
        left, right = SIDES[LEVEL[op]]
        return f"{f(n['a'], left)} {SYMBOL[op]} {f(n['b'], right)}"
    if op == "if":
        return f"if {f(n['condition'], 10)} then {f(n['then'], 10)} else {f(n['else'], 10)}"
    if op == "with":
        return f"{f(n['record'], 9)} with {n['name']} = {f(n['value'], 8)}"
    if op == "let":
        return f"let {n['name']} = {f(n['value'], 10)}\n{f(n['body'], 11)}"
    if op == "record":
        return "{" + ", ".join(f"{p['name']}: {f(p['value'], 10)}" for p in n["parts"]) + "}"
    if op == "list":
        return "[" + ", ".join(f(m, 10) for m in n["members"]) + "]"
    raise CannotWrite(f"the notation has no way of writing the op {op!r}")


def _argument(a: dict) -> str:
    if "bind" in a:
        names = a["bind"][0] if len(a["bind"]) == 1 else "(" + ", ".join(a["bind"]) + ")"
        return f"{names}: {formula(a['body'], 10)}"
    if "unit" in a:
        return powers(a["unit"])
    return formula(a, 10)


def one_line(n: dict) -> str:
    text = formula(n, 10)
    if "\n" in text:
        raise CannotWrite("a let cannot be written on the one line of an example")
    return text


# --- Cards (appendix A §2.8) -----------------------------------------------

def _line(word: str, text: str = "", indent: int = 2) -> str:
    return (" " * indent + f"{word:<12} {text}").rstrip()


def card_lines(c: dict) -> list[str]:
    lines = []
    for word in ("label", "definition"):
        for language, text in sorted(c.get(word, {}).items()):
            lines.append(_line(f"{word}.{language}", text))
    for word in ("includes", "excludes", "note"):
        for language, texts in sorted(c.get(word, {}).items()):
            lines += [_line(f"{word}.{language}", text) for text in texts]
    if "parent" in c:
        lines.append(_line("parent", c["parent"]))
    if "personal" in c:
        lines.append(_line("personal", "yes" if c["personal"] else "no"))
    for language, text in sorted(c.get("message", {}).items()):
        lines.append(_line(f"message.{language}", text))
    for b in c.get("bridges", []):
        lines.append(_line(b["relation"], b["target"]))
    return lines


def value_type(t: dict) -> str:
    text = t["type"]
    if "to" in t:
        text += " " + t["to"]
    # A quantity with nothing left, such as money/money, is a pure ratio. The
    # reference calculator keeps it as an empty quantity and forgets how it
    # was written, so it is written back as money/money.
    quantity = [powers(t["quantity"]) if t["quantity"] else "money/money"] if "quantity" in t else []
    inside = quantity + ([t["direction"]] if "direction" in t else [])
    if inside:
        text += " (" + ", ".join(inside) + ")"
    return text + (", many" if t.get("many") else "")


def rule(name: str, c: dict) -> list[str]:
    form = c["form"]
    if "formula" not in c:
        raise CannotWrite(f"{name}: a rule with no formula yet")
    if form == "contribution":
        head = f"contribution {name} to {c['to']['concept']}.{c['to']['property']}"
    else:
        head = f"{form} {c['concept'] + '.' if 'concept' in c else ''}{name}"
        if "parameters" in c:
            head += "(" + ", ".join(c["parameters"]) + ")"
        if "result" in c:
            head += " : " + value_type(c["result"])
        if "open" in c:
            head += ", open" if c["open"] else ", closed"
    parts = card_lines(c)
    expression = formula(c["formula"]).split("\n")
    if not parts:  # the short form
        return [head + ":"] + ["  " + line for line in expression]
    return [head] + parts + ["  rule:"] + ["    " + line for line in expression]


# --- Examples (appendix A §2.9) --------------------------------------------

FACT_WORD = {"replacement": "replaces", "ending": "ends", "correction": "corrects",
             "retraction": "retracts", "redaction": "redacts"}


def fact(f: dict, offset: str | None) -> str:
    words = [(f"{f['label']}: " if "label" in f else "") + f["entity"], f["property"]]
    if "value" in f:
        words.append(value(f["value"], offset))
    if "valid" in f:
        words.append("valid " + time(f["valid"], offset))
    if "recorded" in f:
        words.append("recorded " + time(f["recorded"], offset))
    if "kind" in f:
        words.append(f"{FACT_WORD[f['kind']]} {f['target']}")
    return "    " + "  ".join(words)


def result(r: dict, offset: str | None) -> str:
    if "accepted" in r:
        return "accepted"
    if "rejected_by" in r:
        text = "rejected by " + r["rejected_by"]
        if "entity" in r:
            text += ", entity " + r["entity"]
        if "at" in r:
            text += ", at " + time(r["at"], offset)
        return text
    if "empty" in r:
        return "empty"
    if "not_computable" in r:
        return "not computable: " + r["not_computable"]
    return one_line(r["value"])


def example(name: str, c: dict) -> list[str]:
    offset = c.get("zone", "+00:00")
    lines = [f"example {name}"]
    for word in ("kind", "title", "explanation", "domain"):
        if word in c:
            lines.append(_line(word, c[word]))
    if "zone" in c:
        lines.append(_line("zone", zone(c["zone"])))
    for word in ("status", "reason", "replaced_by"):
        if word in c:
            lines.append(_line(word, c[word]))
    if "facts" in c:
        f = c["facts"]
        head = "as in " + f["as_in"] if "as_in" in f else \
            "recorded " + time(f["recorded"], offset) if "recorded" in f else ""
        lines.append(_line("facts", head))
        lines += [fact(row, offset) for row in f.get("rows", [])]
    if "action" in c:
        a = c["action"]
        head = ["recorded " + time(a["recorded"], offset)] if "recorded" in a else []
        head += [f"{word} {a[word]}" for word in ("actor", "approver") if word in a]
        lines.append(_line("action", ", ".join(head)))
        lines += [fact(row, offset) for row in a.get("facts", [])]
        if "result" in a:
            lines.append(_line("result", result(a["result"], offset)))
    for q in c.get("questions", []):
        args = "(" + ", ".join(one_line(a) for a in q["args"]) + ")" if "args" in q else ""
        lines.append(_line("ask", f"{q['entity']}.{q['property']}{args}  "
                                  f"T: {time(q['T'], offset)}  R: {time(q['R'], offset)}"))
        if "result" in q:
            lines.append(_line("result", result(q["result"], offset)))
    return lines


# --- Modules ---------------------------------------------------------------

ORDER = ("concept", "property", "choice_list", "choice", "applies_to", "helper", "computed",
         "constraint", "contribution", "example")


def module(doc: dict) -> str:
    """The whole module in the reference notation, in the full form where a
    card has parts and in the short form where it has none."""
    blocks = [[f"module {doc['module']}@{doc['version']}"]
              + [f"  uses {address}@{version}" for address, version in sorted(doc.get("uses", {}).items())]]
    content = doc.get("content", {})
    for name, c in content.items():  # nothing is dropped silently
        if c["form"] not in ORDER:
            raise CannotWrite(f"{name}: the form {c['form']} is the system's; the standard's notation has no way of writing it")
        if c["form"] == "property" and ("setting" in c or "default" in c):
            raise CannotWrite(f"{name}: the mark 'setting' is the system's")
        if c["form"] == "example" and ("call" in c or "action_kind" in c.get("action", {})):
            raise CannotWrite(f"{name}: an example that names a kind of action is the system's")
        if c["form"] == "example" and ("task" in c.get("action", {}) or "on_behalf_of" in c.get("action", {})):
            raise CannotWrite(f"{name}: the task of an action, and whom it is on behalf of, are the system's")
        if c["form"] == "example" and (c.get("kind") == "react" or "steps" in c):
            raise CannotWrite(f"{name}: an example of the kind 'react' is the system's")
        if c["form"] == "choice_list" and "ordered" in c:
            raise CannotWrite(f"{name}: the mark 'ordered' is the system's")
        if c["form"] == "example" and (c.get("kind") in ("message_in", "message_out", "answer")
                                       or any(k in c for k in ("message", "send", "result"))):
            raise CannotWrite(f"{name}: an example of a message is the system's")
        if c["form"] == "example" and (c.get("kind") == "sees" or "reader" in c or "read_at" in c):
            raise CannotWrite(f"{name}: an example of the kind 'sees' is the system's")
        if c["form"] == "example" and (c.get("kind") == "agent" or "tasks" in c or "attempts" in c):
            raise CannotWrite(f"{name}: an example of the kind 'agent' is the system's")
    for form in ORDER:
        if form == "applies_to":
            for concept, properties in sorted(doc.get("applies_to", {}).items()):
                blocks.append([f"applies to {concept}:"] + [
                    _line(name, "required" if p.get("required") else "") for name, p in sorted(properties.items())])
            continue
        for name, c in sorted(content.items()):
            if c["form"] != form:
                continue
            if form == "concept":
                blocks.append([f"concept {name}"] + card_lines(c))
            elif form == "property":
                blocks.append([f"property {name} : {value_type(c['type'])}"] + card_lines(c))
            elif form == "choice_list":
                choices = ["  choices:"] + ["    " + x for x in c["choices"]] if c.get("choices") else []
                blocks.append([f"choice_list {name}, {c['kind']}"] + card_lines(c) + choices)
            elif form == "choice":
                blocks.append([f"choice {name} to {c['list']}"] + card_lines(c))
            elif form == "example":
                blocks.append(example(name, c))
            else:
                blocks.append(rule(name, c))
    return "\n\n".join("\n".join(block) for block in blocks) + "\n"
