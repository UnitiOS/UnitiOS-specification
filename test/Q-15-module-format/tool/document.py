"""The module document: reading it, its canonical form, its fingerprint, and
the check that it is well formed.

A draft of the check Q-15-module-format, not product code. The format is
described in ../format.md.

Well formed is not complete: a half-done draft is a well-formed document.
Completeness (required card parts, examples present) is the compiler's.
"""

from __future__ import annotations

import hashlib
import json
import re
import unicodedata


class DocumentError(Exception):
    """The text is not a module document at all."""


# --- Reading ---------------------------------------------------------------

def _no_duplicates(pairs):
    result = {}
    for k, v in pairs:
        if k in result:
            raise DocumentError(f"key written twice: {k!r}")
        result[k] = v
    return result


def _no_number(text):
    raise DocumentError(f"a JSON number is not allowed: {text} (numbers are written as text)")


def load(text: str) -> dict:
    """Reads a document. A key written twice and a JSON number are refused
    here, since after reading they can no longer be seen."""
    try:
        return json.loads(text, object_pairs_hook=_no_duplicates,
                          parse_int=_no_number, parse_float=_no_number, parse_constant=_no_number)
    except json.JSONDecodeError as e:
        raise DocumentError(f"not JSON: {e}") from None


# --- Canonical form and fingerprint ---------------------------------------

def canonical(doc: dict) -> bytes:
    """The one way of writing a document, as RFC 8785 (JCS): no whitespace,
    keys sorted, text as it is, UTF-8. The format allows no JSON number and
    only ASCII keys, so the two hard parts of RFC 8785 - the writing of
    numbers, and the order of keys beyond ASCII - never arise."""
    return json.dumps(doc, sort_keys=True, separators=(",", ":"),
                      ensure_ascii=False, allow_nan=False).encode("utf-8")


def fingerprint(doc: dict) -> str:
    return "sha256:" + hashlib.sha256(canonical(doc)).hexdigest()


def pretty(doc: dict) -> str:
    """The way a document is kept in a file: the same content, sorted and
    indented, so that people and git can compare two versions."""
    return json.dumps(doc, sort_keys=True, indent=2, ensure_ascii=False) + "\n"


# --- Well formed -----------------------------------------------------------

FORMS = ("concept", "property", "choice_list", "choice", "computed", "helper",
         "constraint", "contribution", "example", "action_kind", "reaction",
         "outgoing_mapping", "incoming_mapping", "read_rule", "agent_workflow")
# The forms of the system, beside the standard's. `setting` adds two parts to
# the property card; `action_kind` brings the example of the kind `call`;
# `reaction` brings the example of the kind `react`; the two mappings bring
# the examples of the kinds `message_in`, `message_out`, and `answer`;
# `read_rule` brings the example of the kind `sees`, two values of a formula,
# and the closed parts of a message out; `agent_workflow` brings the example
# of the kind `agent`, and two values of a formula.
SYSTEM_FORMS = ("action_kind", "setting", "reaction", "outgoing_mapping", "incoming_mapping", "read_rule",
                "agent_workflow")
READ_VALUES = ("reader", "question_time")      # values of a formula, in a read rule only
WORKFLOW_VALUES = ("subject", "subject_key")   # values of a formula, in "may see" of a workflow only
WINDOWS = ("day", "week", "month")             # the fixed windows of a limit per period
# Why the fences of a workflow refuse an attempt. The first four: outside the
# fence. The others: a limit.
REFUSALS = ("not_in_may_do", "proposal_only", "own_setting", "setting_not_named",
            "task_life", "actions_per_task", "actions_per_period", "only_for",
            "value_per_action", "total_per_task")
CHANNELS = ("http", "email")
# D-209: the shape of a call, and the closed list of ways to prove who calls.
HTTP_METHODS = ("GET", "POST", "PUT", "PATCH", "DELETE")
HTTP_BODIES = ("json", "form")
PROOF_WAYS = ("header_key", "name_and_password", "body_signature", "secret_address",
              "google_service_account")
EMAIL_FIELDS = ("subject", "text")        # D-210: the fields of an e-mail
NOT_SENT = ("not_computable", "no_address")  # D-210; "closed" has its own part (D-184)
TIME_FORMATS = ("iso_date", "iso_instant", "unix_seconds", "unix_milliseconds")
# Why a mapping rejects a message, before any action exists.
REJECTIONS = ("not_readable", "no_mapping", "several_mappings", "field_missing", "not_a_value",
              "not_a_number", "not_a_time", "unknown_code", "entity_not_found", "several_entities")
MESSAGE_KINDS = ("message_in", "message_out", "answer")
LATE = ("fire_marked", "skip")                 # `current only` is the default, and is never written
CONSEQUENCES = ("action_kind", "mapping", "workflow")
ENTITY_STATES = ("new", "existing", "existing_or_new")
MODES = ("add", "end", "correct", "retract")  # `set` is the default, and is never written
CALL_VALUES = ("actor", "responsible")        # a fixed value copied from the call
ROW_MARKS = ("added", "ended", "corrected", "retracted")
WHICH_PROPERTY = ("setting", "any")
VALUE_TYPES = ("text", "number", "yes_no", "date", "instant", "choice", "reference")
INTERMEDIATE_TYPES = ("collection", "record", "range")
DIRECTIONS = ("increase", "decrease", "no_direction", "position")
BRIDGES = ("same_as", "broader", "narrower", "similar")
FACT_KINDS = ("replacement", "ending", "correction", "retraction", "redaction")
BINARY = ("add", "subtract", "multiply", "divide", "equal", "not_equal", "less",
          "at_most", "greater", "at_least", "in", "and", "or")
CORE_OPERATIONS = (
    "all", "single", "count", "exists", "unit_of", "before_action", "each",
    "each_merged", "group", "sum", "min", "max", "all_match", "any_match",
    "power", "floor_multiple", "range", "overlap", "at", "append", "difference",
    "span", "split", "history", "convert", "not_computable", "fold")
NAMED_ARGUMENTS = ("by", "of", "step", "in", "to", "order_by", "initial")
# The extensions of the rule language: each is a form of its own, stated by
# the document that uses it. An operation is written as a core operation is.
EXTENSION_OPERATIONS = {
    "iterate": ("iterate",),
    "text_operations": ("length", "cut", "join", "contains", "text"),
    "functions": ("root", "exp", "ln", "sin", "cos", "atan", "pi"),
    "order_and_filter": ("filter",),   # and `descending` on fold
}
EXTENSION_OF = {name: form for form, names in EXTENSION_OPERATIONS.items() for name in names}
EXTENSION_ARGUMENTS = ("until", "limit", "from", "count", "with", "descending")
ACTION_PARTS = ("kind", "task", "on_behalf_of")   # read on `this_action`: the form `action_parts`
EXTENSION_FORMS = tuple(EXTENSION_OPERATIONS) + ("action_parts", "ordered_choices")

_NUMBER = re.compile(r"^-?(0|[1-9][0-9]*)(\.[0-9]*[1-9])?$")
_INTEGER = re.compile(r"^-?[1-9][0-9]*$")
_DATE = re.compile(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$")
_INSTANT = re.compile(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}[+-][0-9]{2}:[0-9]{2}$")
_OFFSET = re.compile(r"^[+-][0-9]{2}:[0-9]{2}$")
_MODULE = re.compile(r"^[a-z0-9-]+/[a-z0-9-]+$")
_KEY = re.compile(r"^[\x21-\x7e]+$")
_LABEL = re.compile(r"^[a-z][a-z0-9_]*$")
_UPPER_NAME = re.compile(r"^[A-Z][A-Za-z0-9]*$")
_CODE = re.compile(r"^[A-Za-z0-9]+$")
# The letters of a name, by the kind of its card (the standard: form/02 §2.4,
# ADDRESS-2). The names of the system's cards are not the standard's to rule.
_NAME_LETTERS = {"concept": _UPPER_NAME, "choice_list": _UPPER_NAME, "property": _LABEL, "choice": _LABEL,
                 "computed": _LABEL, "helper": _LABEL, "constraint": _LABEL, "contribution": _LABEL,
                 "example": _LABEL}


class _Check:
    def __init__(self):
        self.problems: list[str] = []
        self.in_read_rule = False
        self.in_may_see = False

    def bad(self, path, message):
        self.problems.append(f"{path}: {message}")

    def text(self, path, x, pattern=None):
        if not isinstance(x, str):
            return self.bad(path, "expected text")
        if unicodedata.normalize("NFC", x) != x:
            self.bad(path, "text is not in the normal form NFC")
        if any(0xD800 <= ord(c) <= 0xDFFF for c in x):
            self.bad(path, "text holds half a character (a lone surrogate)")
        if pattern is not None and not pattern.match(x):
            self.bad(path, f"not written as expected: {x!r}")

    def number(self, path, x):
        self.text(path, x, _NUMBER)
        if x == "-0":
            self.bad(path, "minus zero")

    def boolean(self, path, x):
        if not isinstance(x, bool):
            self.bad(path, "expected true or false")

    def flag(self, path, x):
        """A part written only when it holds: one way of writing 'no'."""
        if x is not True:
            self.bad(path, "written only as true; left out otherwise")

    def one_of(self, path, x, allowed):
        if x not in allowed:
            self.bad(path, f"{x!r} is not one of {', '.join(allowed)}")

    def time(self, path, x):
        """A date or an instant."""
        if not (isinstance(x, str) and (_DATE.match(x) or _INSTANT.match(x))):
            self.bad(path, f"not a date or an instant: {x!r}")

    def obj(self, path, x, parts: dict, required=()):
        """An object with a closed set of keys; each key has its checker."""
        if not isinstance(x, dict):
            self.bad(path, "expected an object")
            return False
        for k in x:
            if not isinstance(k, str) or not _KEY.match(k):
                self.bad(path, f"key is not plain ASCII: {k!r}")
            if k not in parts:
                self.bad(path, f"unknown part: {k!r}")
            else:
                parts[k](f"{path}.{k}", x[k])
        for k in required:
            if k not in x:
                self.bad(path, f"part missing: {k!r}")
        return True

    def map(self, path, x, value, key=None):
        """An object whose keys are names; every value has the same checker."""
        if not isinstance(x, dict):
            return self.bad(path, "expected an object")
        for k, v in x.items():
            if not isinstance(k, str) or not _KEY.match(k):
                self.bad(path, f"key is not plain ASCII: {k!r}")
            elif key is not None and not key.match(k):
                self.bad(path, f"key not written as expected: {k!r}")
            value(f"{path}.{k}", v)

    def many(self, path, x, member):
        if not isinstance(x, list):
            return self.bad(path, "expected a list")
        for i, v in enumerate(x):
            member(f"{path}[{i}]", v)

    # Values

    def powers(self, path, x):
        """A unit or a quantity: each code or name with its power."""
        self.map(path, x, lambda p, v: self.text(p, v, _INTEGER))

    def value(self, path, x, in_example=False, names=()):
        """`names`: the kinds of name a value may be here, beside a fixed value."""
        if not isinstance(x, dict) or not x:
            return self.bad(path, "expected a value")
        if in_example:
            names = ("choice", "entity", "concept")
        kinds = {
            "number": (self.number, {"unit": self.powers}),
            "percent": (self.number, {}),
            "text": (self.text, {"lang": self.text}),
            "yes_no": (self.boolean, {}),
            "date": (lambda p, v: self.text(p, v, _DATE), {}),
            "instant": (lambda p, v: self.text(p, v, _INSTANT), {}),
        }
        kinds.update({k: (self.text, {}) for k in names})
        kind = [k for k in x if k in kinds]
        if len(kind) != 1:
            return self.bad(path, f"a value has exactly one kind, found {sorted(x)}")
        checker, extra = kinds[kind[0]]
        self.obj(path, x, {kind[0]: checker, **extra})

    def value_type(self, path, x, intermediate=False):
        allowed = VALUE_TYPES + (INTERMEDIATE_TYPES if intermediate else ())
        self.obj(path, x, {
            "type": lambda p, v: self.one_of(p, v, allowed),
            "to": self.text, "quantity": self.powers,
            "direction": lambda p, v: self.one_of(p, v, DIRECTIONS),
            "many": self.flag,
        }, required=("type",))

    # Formulas

    def node(self, path, x):
        if not isinstance(x, dict) or not isinstance(x.get("op"), str):
            return self.bad(path, "expected a formula node with its op")
        op = x["op"]
        n, t = self.node, self.text
        skip = lambda p, v: None
        if op == "value":
            parts = {"value": self.value}
            v = x.get("value")
            if isinstance(v, dict) and str(v.get("number", v.get("percent", ""))).startswith("-"):
                self.bad(path, "a number written in a formula is not negative; use the op negate")
        elif op == "name":
            parts = {"name": t}
        elif op in ("this", "T", "this_action", "contributions"):
            parts = {}
        elif op in READ_VALUES:
            parts = {}
            if op == "reader" and self.in_may_see:
                self.bad(path, "'reader' is not written in what a workflow may see: the rights of a person "
                               "are judged by the read rules")
            elif not (self.in_read_rule or self.in_may_see):
                self.bad(path, f"{op!r} is a value of the condition of a read rule, and of nothing else")
        elif op in WORKFLOW_VALUES:
            parts = {}
            if not self.in_may_see:
                self.bad(path, f"{op!r} is a value of what a workflow may see, and of nothing else")
        elif op == "get":
            parts = {"from": n, "name": t, "args": lambda p, v: self.many(p, v, n)}
        elif op == "call":
            parts = {"name": lambda p, v: self.one_of(p, v, CORE_OPERATIONS + tuple(EXTENSION_OF)),
                     "args": lambda p, v: self.many(p, v, self.argument),
                     "named": lambda p, v: self.obj(
                         p, v, {k: self.argument for k in NAMED_ARGUMENTS + EXTENSION_ARGUMENTS})}
            self.written_limits(path, x)
        elif op == "helper":
            parts = {"name": t, "args": lambda p, v: self.many(p, v, n)}
        elif op in ("negate", "not"):
            parts = {"x": n}
        elif op in BINARY:
            parts = {"a": n, "b": n}
        elif op == "if":
            parts = {"condition": n, "then": n, "else": n}
        elif op == "with":
            parts = {"record": n, "name": t, "value": n}
        elif op == "let":
            parts = {"name": t, "value": n, "body": n}
        elif op == "record":
            parts = {"parts": lambda p, v: self.many(
                p, v, lambda q, w: self.obj(q, w, {"name": t, "value": n}, ("name", "value")))}
        elif op == "list":
            parts = {"members": lambda p, v: self.many(p, v, n)}
        else:
            return self.bad(path, f"unknown op: {op!r}")
        required = [k for k in parts if not (op == "get" and k == "args") and k != "named"]
        self.obj(path, x, {"op": skip, **parts}, required)

    def written_limits(self, path, x):
        """What an extension asks to be written in the formula itself, as a
        fixed value: the limit of steps, the precision, and `descending`."""
        named = x.get("named") if isinstance(x.get("named"), dict) else {}

        def fixed(key, kind):
            node = named[key]
            v = node.get("value") if isinstance(node, dict) and node.get("op") == "value" else None
            return v.get(kind) if isinstance(v, dict) else None

        if x.get("name") == "iterate" and "limit" in named:
            limit = fixed("limit", "number")
            if not (isinstance(limit, str) and _INTEGER.match(limit) and not limit.startswith("-")
                    and "unit" not in named["limit"]["value"]):
                self.bad(path, "the limit of steps is a whole number written in the formula")
        if isinstance(x.get("name"), str) and EXTENSION_OF.get(x["name"]) == "functions" and "to" in named:
            if not isinstance(fixed("to", "number"), str) or fixed("to", "number") == "0":
                self.bad(path, "the precision is a number more than zero, written in the formula")
        if "descending" in named and fixed("descending", "yes_no") is not True:
            self.bad(path, "descending is written only as yes; left out otherwise")

    def argument(self, path, x):
        """An argument of a core operation: a formula, a binding, or a unit."""
        if isinstance(x, dict) and "bind" in x:
            self.obj(path, x, {"bind": lambda p, v: self.many(p, v, self.text), "body": self.node},
                     ("bind", "body"))
        elif isinstance(x, dict) and "unit" in x:
            self.obj(path, x, {"unit": self.powers})
        else:
            self.node(path, x)

    # Cards

    def card_parts(self):
        by_language = lambda p, v: self.map(p, v, self.text)
        many_by_language = lambda p, v: self.map(p, v, lambda q, w: self.many(q, w, self.text))
        return {
            "form": lambda p, v: None,
            "label": by_language, "definition": by_language,
            "includes": many_by_language, "excludes": many_by_language, "note": many_by_language,
            "bridges": lambda p, v: self.many(p, v, lambda q, w: self.obj(q, w, {
                "relation": lambda r, s: self.one_of(r, s, BRIDGES), "target": self.text},
                ("relation", "target"))),
        }

    def card(self, path, x):
        if not isinstance(x, dict) or x.get("form") not in FORMS:
            return self.bad(path, f"a card names its form, one of {', '.join(FORMS)}")
        form = x["form"]
        t, parts = self.text, self.card_parts()
        if form == "example":
            return self.example(path, x)
        if form == "action_kind":
            return self.action_kind(path, x)
        if form == "reaction":
            return self.reaction(path, x)
        if form == "outgoing_mapping":
            return self.outgoing_mapping(path, x)
        if form == "incoming_mapping":
            return self.incoming_mapping(path, x)
        if form == "read_rule":
            return self.read_rule(path, x)
        if form == "agent_workflow":
            return self.agent_workflow(path, x)
        if form == "concept":
            parts.update({"parent": t})
        elif form == "property":
            parts.update({"type": self.value_type, "personal": self.boolean,
                          "setting": self.flag,
                          "default": lambda p, v: self.value(p, v, names=("choice",))})
        elif form == "choice_list":
            parts.update({"kind": lambda p, v: self.one_of(p, v, ("open", "closed", "code")),
                          "choices": lambda p, v: self.many(p, v, t),
                          "ordered": self.flag})
            if "ordered" in x and x.get("kind", "closed") != "closed":
                self.bad(path, "only a closed list is ordered")
        elif form == "choice":
            parts.update({"list": t})
        else:
            parts.update({"formula": self.node, "personal": self.boolean})
            if form in ("computed", "helper"):
                parts.update({
                    "concept": t, "parameters": lambda p, v: self.many(p, v, t),
                    "result": lambda p, v: self.value_type(p, v, intermediate=form == "helper")})
            if form == "computed":
                parts.update({"open": self.boolean})
            if form == "constraint":
                parts.update({"concept": t, "message": lambda p, v: self.map(p, v, t)})
            if form == "contribution":
                parts.update({"to": lambda p, v: self.obj(
                    p, v, {"concept": t, "property": t}, ("concept", "property"))})
        self.obj(path, x, parts)

    def action_kind(self, path, x):
        """The kind of action: the entities of the action by name, the parts
        the caller gives, and the facts it always states."""
        t = self.text
        mode = lambda p, v: self.one_of(p, v, MODES)
        parts = self.card_parts()
        parts.update({
            "reason_required": self.flag,
            "as_written": self.flag,
            "entities": lambda p, v: self.map(p, v, lambda q, w: self.obj(q, w, {
                "concept": t, "which_concept": lambda r, s: self.one_of(r, s, ("any",)),
                "narrower": self.flag,
                "is": lambda r, s: self.one_of(r, s, ENTITY_STATES),
                "repeats": self.flag, "within": t}), _LABEL),
            "given": lambda p, v: self.map(p, v, lambda q, w: self.obj(q, w, {
                "entity": t, "property": t,
                "which_property": lambda r, s: self.one_of(r, s, WHICH_PROPERTY),
                "required": self.flag, "many": self.flag, "mode": mode}), _LABEL),
            "fixed": lambda p, v: self.map(p, v, lambda q, w: self.map(q, w, lambda r, s: self.obj(r, s, {
                "value": self.fixed_value, "mode": mode}))),
        })
        if not self.obj(path, x, parts):
            return
        if "as_written" in x:
            for part in ("entities", "given", "fixed"):
                if part in x:
                    self.bad(path, f"a kind whose facts are given as written declares no {part!r}")
        entities = x.get("entities") if isinstance(x.get("entities"), dict) else {}
        for name, e in entities.items():
            if not isinstance(e, dict):
                continue
            if "within" in e and "repeats" not in e:
                self.bad(f"{path}.entities.{name}", "only an entity that repeats names what it repeats within")
            if "concept" in e and "which_concept" in e:
                self.bad(f"{path}.entities.{name}", "names a concept, or takes any: not both")
            if e.get("is") in ("new", "existing_or_new") and "which_concept" in e:
                self.bad(f"{path}.entities.{name}", "an entity that may be created names its concept")
            if "narrower" in e and (e.get("is") == "existing" or "which_concept" in e):
                self.bad(f"{path}.entities.{name}",
                         "'narrower' is for an entity that may be created; an existing one may always be of a narrower concept")
        given = x.get("given") if isinstance(x.get("given"), dict) else {}
        for name, g in given.items():
            if isinstance(g, dict) and "property" in g and "which_property" in g:
                self.bad(f"{path}.given.{name}", "names a property, or lets the caller name it: not both")

    def written_amount(self, path, x):
        """An amount of time written on the card as a fixed value, never
        computed: a number more than zero, with its unit."""
        self.value(path, x)
        if isinstance(x, dict) and not (
                isinstance(x.get("number"), str) and _NUMBER.match(x["number"])
                and not x["number"].startswith("-") and x["number"] != "0"
                and isinstance(x.get("unit"), dict) and x["unit"]):
            self.bad(path, "an amount of time is a number more than zero with its unit, written on the card")

    def reaction(self, path, x):
        """A reaction: the concept watched, a condition, one consequence, and
        the three parts that have a default."""
        t = self.text
        formulas = lambda p, v: self.map(p, v, self.node, _LABEL)
        parts = self.card_parts()
        parts.update({
            "concept": t,
            "condition": self.node,
            "consequence": lambda p, v: self.obj(p, v, {
                "action_kind": t, "mapping": t, "workflow": t,
                "entities": formulas, "given": formulas}),
            "once_per": lambda p, v: self.obj(p, v, {"period": self.written_amount}, ("period",)),
            "late": lambda p, v: self.one_of(p, v, LATE),
            "gather": lambda p, v: self.obj(p, v, {"window": self.written_amount, "key": self.node},
                                            ("window", "key")),
        })
        if not self.obj(path, x, parts):
            return
        consequence = x.get("consequence") if isinstance(x.get("consequence"), dict) else {}
        named = [k for k in CONSEQUENCES if k in consequence]
        if "consequence" in x and len(named) != 1:
            self.bad(f"{path}.consequence", "one consequence: " + ", ".join(CONSEQUENCES))
        if "action_kind" not in consequence:
            for part in ("entities", "given"):
                if part in consequence:
                    self.bad(f"{path}.consequence", f"only a kind of action takes {part!r}")
        if "gather" in x and "consequence" in x and named != ["workflow"]:
            self.bad(path, "only a reaction that wakes a workflow gathers")

    # Mappings

    def number_of_message(self, path, x):
        """Where the number of a message is: a field, by its path, or a
        header of the call, `{"header": name}` (D-215)."""
        if isinstance(x, dict):
            self.obj(path, x, {"header": self.text}, ("header",))
            if x.get("header") == "":
                self.bad(path, "a header with no name")
        else:
            self.path_of_field(path, x)

    def path_of_field(self, path, x):
        """Where a field is in a message: the names from the top, a list.
        Structure, not a small language of dots."""
        self.many(path, x, self.text)
        if isinstance(x, list) and not x:
            self.bad(path, "the path of a field names at least one part")

    def sendable(self, path, x):
        """A fixed value of a field sent: no unit, and no name."""
        self.value(path, x)
        if isinstance(x, dict) and "unit" in x:
            self.bad(path, "a field of a message takes a number without a unit")
        if isinstance(x, dict) and "percent" in x:
            self.bad(path, "a field of a message takes a number, not a percent")

    def field_out(self, path, x):
        """A field of an outgoing message: one property, one fixed value, or
        a group of fields - once, or once for each entity a property gives."""
        self.obj(path, x, {
            "property": self.text, "value": self.sendable, "each": self.text,
            "fields": lambda p, v: self.map(p, v, self.field_out),
            "list": lambda p, v: self.many(p, v, self.field_out),   # D-212: a list of fixed length
            "task_token": self.flag})                                # D-212: the token of a woken task
        if not isinstance(x, dict):
            return
        if len([k for k in ("property", "value", "fields", "list", "task_token") if k in x]) != 1:
            self.bad(path, "a field is a property, a fixed value, a group of fields, a list, "
                           "or the task's token: exactly one")
        if "list" in x and isinstance(x["list"], list) and not x["list"]:
            self.bad(path, "a list of no fields")
        if "each" in x and "fields" not in x:
            self.bad(path, "'each' is for a group of fields")

    def outgoing_mapping(self, path, x):
        """An outgoing mapping: what the message is about, the channel, where
        it goes, its fields, and the mapping that reads the answer."""
        t = self.text
        parts = self.card_parts()
        parts.update({
            "concept": t,
            "channel": lambda p, v: self.one_of(p, v, CHANNELS),
            "destination": lambda p, v: self.obj(p, v, {
                "recipient": t, "system": t, "address": t, "secret": t, "proof": self.proof}),
            "fields": lambda p, v: self.map(p, v, self.field_out),
            "answer": t,
            "safe_to_send_again": self.flag,                         # D-208
            "http": self.http,                                       # D-209
            "ceiling": self.ceiling,                                 # D-213
        })
        if not self.obj(path, x, parts):
            return
        d = x.get("destination")
        if isinstance(d, dict) and "recipient" in d and "system" in d:
            self.bad(f"{path}.destination", "a recipient, or an outside system: not both")
        if x.get("channel") == "http" and "http" not in x:
            self.bad(path, "a call states its shape: 'http'")
        if x.get("channel") == "email":
            if "http" in x:
                self.bad(path, "an e-mail has no 'http'")
            if isinstance(x.get("fields"), dict) and sorted(x["fields"]) != sorted(EMAIL_FIELDS):
                self.bad(f"{path}.fields", "an e-mail has exactly the fields subject and text")
            if isinstance(d, dict) and "proof" in d:
                self.bad(f"{path}.destination", "an e-mail proves nothing per mapping: its account is a setting")

    def http(self, path, x):
        """The shape of a call (D-209): its method, its body, fixed headers,
        the header of the key of the sending, and a path after the address."""
        def header(p, v):
            self.obj(p, v, {"name": self.text, "value": self.text}, ("name", "value"))
        self.obj(path, x, {
            "method": lambda p, v: self.one_of(p, v, HTTP_METHODS),
            "body": lambda p, v: self.one_of(p, v, HTTP_BODIES),
            "headers": lambda p, v: self.many(p, v, header),
            "key_header": self.text, "path": self.call_path}, ("method",))
        if isinstance(x, dict) and x.get("method") == "GET" and "body" in x:
            self.bad(path, "a GET carries no body")
        if isinstance(x, dict) and x.get("method") not in (None, "GET") and "body" not in x:
            self.bad(path, "a call that is not a GET states its body")

    def call_path(self, path, x):
        """The path of a call (D-209, D-216): a fixed text, or a list of parts,
        each a fixed text or one property of the concept, its value put in as
        one segment."""
        if isinstance(x, str):
            return self.text(path, x)
        if not isinstance(x, list) or not x:
            return self.bad(path, "a path is a text, or a list of parts")
        for i, part in enumerate(x):
            if isinstance(part, str):
                self.text(f"{path}[{i}]", part)
            else:
                self.obj(f"{path}[{i}]", part, {"property": self.text}, ("property",))
        if all(isinstance(part, str) for part in x):
            self.bad(path, "a path of fixed parts only is written as one text")

    def proof(self, path, x):
        """How the call proves who calls (D-209), from a closed list; the
        secret is named by 'secret', never held."""
        self.obj(path, x, {"way": lambda p, v: self.one_of(p, v, PROOF_WAYS), "header": self.text}, ("way",))
        if isinstance(x, dict) and "header" in x and x.get("way") != "header_key":
            self.bad(path, "a header is named only for a key in a header")

    def ceiling(self, path, x):
        """The default ceiling per day (D-213): a whole number above 0."""
        self.number(path, x)
        if isinstance(x, str) and not (x.isdigit() and int(x) > 0):
            self.bad(path, "a whole number above 0")

    def change(self, path, x, parts):
        """The one change a field goes through, from the fixed list. The
        change 'direct' is the usual case, and is never written."""
        def codes(p, v):
            self.many(p, v, lambda q, w: self.obj(q, w, {"code": self.text, "choice": self.text},
                                                  ("code", "choice")))
            seen = [w.get("code") for w in v if isinstance(w, dict)] if isinstance(v, list) else []
            if len(seen) != len(set(map(str, seen))):
                self.bad(p, "a code written twice")

        def scale(p, v):
            self.number(p, v)
            if v in ("0", "1"):
                self.bad(p, "a scale is not 0; a scale of 1 is the usual case, and is left out")

        own = {
            "field": self.path_of_field,
            "codes": codes, "otherwise": self.text,
            "scale": scale, "unit": self.powers,
            "time": lambda p, v: self.one_of(p, v, TIME_FORMATS),
            "find": self.text,
        }
        if not self.obj(path, x, {**own, **parts}):
            return
        changes = [name for name, keys in (
            ("code table", ("codes", "otherwise")), ("scale and unit", ("scale", "unit")),
            ("time format", ("time",)), ("find the entity", ("find",)),
        ) if any(k in x for k in keys)]
        if len(changes) > 1:
            self.bad(path, "a field goes through one change, not " + " and ".join(changes))
        if "otherwise" in x and "codes" not in x:
            self.bad(path, "'otherwise' is the last row of a code table")

    def part_in(self, path, x):
        """What fills a part of the kind of action: a field of the message
        through one change, or a fixed value."""
        self.change(path, x, {
            "value": lambda p, v: self.value(p, v, names=("choice",)),
            "when_new": self.flag})
        if not isinstance(x, dict):
            return
        if "field" in x and "value" in x:
            self.bad(path, "a field of the message, or a fixed value: not both")
        if "value" in x and len([k for k in x if k not in ("value", "when_new")]):
            self.bad(path, "a fixed value goes through no change")

    def entity_in(self, path, x):
        """What gives an entity of the kind of action: found by an outside
        identifier, found or created, the entity the message sent was about,
        or - for one that repeats - a list of the message."""
        self.obj(path, x, {
            "field": self.path_of_field, "find": self.text, "find_or_create": self.text,
            "about": self.flag, "each": self.path_of_field})
        if not isinstance(x, dict):
            return
        ways = [k for k in ("find", "find_or_create", "about") if k in x]
        if len(ways) > 1:
            self.bad(path, "an entity is given in one way, not " + " and ".join(ways))
        if ("find" in x or "find_or_create" in x) and "field" not in x:
            self.bad(path, "an entity that is found names the field that holds its outside identifier")
        if "field" in x and not ("find" in x or "find_or_create" in x):
            self.bad(path, "a field gives an entity only by 'find' or 'find_or_create'")
        if "about" in x and len(x) > 1:
            self.bad(path, "the entity the message sent was about needs nothing else")

    def incoming_mapping(self, path, x):
        """An incoming mapping: who sends, which messages it is for, the one
        kind of action they become, and what fills its entities and parts."""
        t = self.text
        parts = self.card_parts()
        parts.update({
            "sender": t,
            "match": lambda p, v: self.many(p, v, lambda q, w: self.obj(
                q, w, {"field": self.path_of_field, "equals": t}, ("field", "equals"))),
            "number": self.number_of_message,                        # D-215: a field, or a header
            "valid": lambda p, v: self.obj(p, v, {
                "field": self.path_of_field, "time": lambda q, w: self.one_of(q, w, TIME_FORMATS)},
                ("field", "time")),
            "action_kind": t,
            "entities": lambda p, v: self.map(p, v, self.entity_in, _LABEL),
            "given": lambda p, v: self.map(p, v, self.part_in, _LABEL),
        })
        self.obj(path, x, parts)

    # Read rules

    def read_rule(self, path, x):
        """A read rule: what it applies to - a concept, or properties of a
        concept by name - whether it closes, and its condition."""
        def condition(p, v):
            self.in_read_rule = True
            try:
                self.node(p, v)
            finally:
                self.in_read_rule = False

        def properties(p, v):
            self.many(p, v, self.text)
            if isinstance(v, list) and not v:
                self.bad(p, "written only where the rule names properties; left out for the whole concept")
            if isinstance(v, list) and len(set(map(str, v))) != len(v):
                self.bad(p, "a property named twice")

        parts = self.card_parts()
        parts.update({
            "applies_to": lambda p, v: self.obj(p, v, {"concept": self.text, "properties": properties}),
            "closes": self.flag,
            "condition": condition,
        })
        self.obj(path, x, parts)

    # Agent workflows

    def names(self, path, x, what):
        """A list of names, written only where it has a member, each once."""
        self.many(path, x, self.text)
        if isinstance(x, list) and not x:
            self.bad(path, f"written only where it names {what}; left out otherwise")
        if isinstance(x, list) and len(set(map(str, x))) != len(x):
            self.bad(path, "a name written twice")

    def agent_workflow(self, path, x):
        """An agent workflow: a fence and a brief. What the agent may see, in
        the form of read rules that only open; what it may do; its limits,
        each a kind from the fixed list that names the setting carrying its
        value; whether people use it; who answers; and the brief."""
        t = self.text

        def condition(p, v):
            self.in_may_see = True
            try:
                self.node(p, v)
            finally:
                self.in_may_see = False

        entry = lambda p, v: self.obj(p, v, {
            "applies_to": lambda q, w: self.obj(q, w, {
                "concept": t, "properties": lambda r, s: self.names(r, s, "properties")}),
            "condition": condition})
        kind = lambda p, v: self.obj(p, v, {
            "direct": self.flag, "settings": lambda q, w: self.names(q, w, "the settings it may change")})
        limits = lambda p, v: self.obj(p, v, {
            "value_of": lambda q, w: self.map(q, w, lambda r, s: self.obj(
                r, s, {"entity": t, "property": t}, ("entity", "property")), _LABEL),
            "value_per_action": t, "total_per_task": t, "actions_per_task": t, "task_life": t,
            "actions_per_period": lambda q, w: self.obj(q, w, {
                "window": lambda r, s: self.one_of(r, s, WINDOWS), "limit": t}, ("window", "limit")),
            "only_for": lambda q, w: self.map(q, w, lambda r, s: self.map(r, s, t, _LABEL), _LABEL)})
        parts = self.card_parts()
        parts.update({
            "may_see": lambda p, v: self.map(p, v, entry, _LABEL),
            "may_do": lambda p, v: self.map(p, v, kind, _LABEL),
            "draft_operations": lambda p, v: self.names(p, v, "draft operations"),
            "limits": limits,
            "used_by_people": self.flag,
            "responsible": t, "summary": t,
            "brief": lambda p, v: self.map(p, v, t),
        })
        if not self.obj(path, x, parts):
            return
        lim = x.get("limits") if isinstance(x.get("limits"), dict) else {}
        of_a_value = [k for k in ("value_per_action", "total_per_task") if k in lim]
        if of_a_value and "value_of" not in lim:
            self.bad(f"{path}.limits", "a limit on a value names, for each kind of action, the value it is about")
        if "value_of" in lim and not of_a_value:
            self.bad(f"{path}.limits", "a value is named only where a limit is about it")
        may_do = x.get("may_do") if isinstance(x.get("may_do"), dict) else {}
        for part in ("value_of", "only_for"):
            for name in lim.get(part, {}) if isinstance(lim.get(part), dict) else {}:
                if name not in may_do:
                    self.bad(f"{path}.limits.{part}", f"{name!r} is not a kind of action of 'may do'")
        # Fence 3, as far as one card shows it: a workflow never names one of
        # its own settings among those it may change.
        own = own_settings(x)
        for name, k in may_do.items():
            for setting in k.get("settings", []) if isinstance(k, dict) and isinstance(k.get("settings"), list) else []:
                if isinstance(setting, str) and setting in own:
                    self.bad(f"{path}.may_do.{name}", f"a workflow never changes its own settings: {setting!r}")

    def task(self, path, x):
        """A task of an example of the kind `agent`: its workflow, when it
        started, its subject - one entity or those gathered, with their key -
        and the person the agent acts for, in a chat."""
        self.obj(path, x, {
            "workflow": self.text, "started": self.time,
            "subject": lambda p, v: self.names(p, v, "the entities of the task"),
            "key": lambda p, v: self.value(p, v, in_example=True),
            "on_behalf_of": self.text})
        if isinstance(x, dict) and "key" in x and "subject" not in x:
            self.bad(path, "only a subject that was gathered has a key")

    def attempt(self, path, x):
        """An attempt of an agent, in an example: a question, or a call."""
        def refused(p, v):
            self.many(p, v, lambda q, w: self.one_of(q, w, REFUSALS))
            if isinstance(v, list) and not v:
                self.bad(p, "a refusal names what refused it")
            if isinstance(v, list) and len(set(map(str, v))) != len(v):
                self.bad(p, "a refusal named twice")

        def result(p, v):
            self.obj(p, v, {"direct": self.flag, "proposal": self.flag, "refused": refused})
            if isinstance(v, dict) and len(v) != 1:
                self.bad(p, "a result is one of: direct, proposal, refused")

        self.obj(path, x, {
            "task": self.text, "read_at": self.time, "question": self.sees_question,
            "call": lambda p, v: self.call(p, v, result), "propose": self.flag})
        if not isinstance(x, dict):
            return
        if ("question" in x) == ("call" in x):
            self.bad(path, "an attempt is a question, or a call: one of the two")
        if "read_at" in x and "question" not in x:
            self.bad(path, "only a question has a time of reading")
        if "propose" in x and "call" not in x:
            self.bad(path, "only a call is proposed")
        call = x.get("call") if isinstance(x.get("call"), dict) else {}
        if isinstance(call.get("result"), dict):
            if "propose" in x and "direct" in call["result"]:
                self.bad(path, "a call that is proposed is never recorded directly")
            if "propose" not in x and "proposal" in call["result"]:
                self.bad(path, "a call becomes a proposal only where the agent proposes it")

    def sees_question(self, path, x):
        """A question of an example of the kind `sees`: an entity - with a
        property, or without one for "is it there for the reader" - the two
        times, and visible or closed."""
        def result(p, v):
            self.obj(p, v, {"visible": self.flag, "closed": self.flag})
            if isinstance(v, dict) and len(v) != 1:
                self.bad(p, "a result is one of: visible, closed")
        self.obj(path, x, {"entity": self.text, "property": self.text,
                           "T": self.time, "R": self.time, "result": result})

    def message(self, path, x):
        def header(p, v):
            self.obj(p, v, {"name": self.text, "value": self.text}, ("name", "value"))
        self.obj(path, x, {"sender": self.text, "received": self.time, "text": self.text,
                           "headers": lambda p, v: self.many(p, v, header)})   # D-215

    def send(self, path, x):
        self.obj(path, x, {"mapping": self.text, "about": self.text, "at": self.time})

    def content_out(self, path, x):
        """The content of a message as an example states it: a value, a
        group, or the members of a group that repeats."""
        if isinstance(x, list):
            return self.many(path, x, lambda p, v: self.map(p, v, self.content_out))
        if isinstance(x, dict) and "fields" in x:
            return self.obj(path, x, {"fields": lambda p, v: self.map(p, v, self.content_out)})
        if isinstance(x, dict) and "list" in x:
            return self.obj(path, x, {"list": lambda p, v: self.many(p, v, self.content_out)})
        if isinstance(x, dict) and "task_token" in x:
            return self.obj(path, x, {"task_token": self.flag})
        self.sendable(path, x)

    def message_result(self, path, x, kind):
        """What a message becomes: the call of a kind of action, with the
        rule that rejects it if one does; or a rejection by the mapping."""
        t = self.text
        example_value = lambda p, v: self.value(p, v, in_example=True)
        if kind == "message_out":
            def closed(p, v):
                self.many(p, v, self.path_of_field)
                if isinstance(v, list) and not v:
                    self.bad(p, "written only where a part is closed to the one who receives")
                if isinstance(v, list) and len({canonical(w) for w in v if isinstance(w, list)}) != len(v):
                    self.bad(p, "a part named twice")

            self.obj(path, x, {
                "recipient": t, "system": t, "address": self.sendable,
                "fields": lambda p, v: self.map(p, v, self.content_out),
                "closed": closed,
                "not_sent": lambda p, v: self.obj(p, v, {
                    "reason": lambda q, w: self.one_of(q, w, NOT_SENT),
                    "fields": lambda q, w: self.many(q, w, self.path_of_field)}, ("reason",))})
            if isinstance(x, dict) and "recipient" in x and "system" in x:
                self.bad(path, "a recipient, or an outside system: not both")
            if isinstance(x, dict) and "closed" in x:
                for part in ("fields", "address"):
                    if part in x:
                        self.bad(path, f"a message that holds a closed part is not sent: it states no {part!r}")
            if isinstance(x, dict) and "not_sent" in x:
                for part in ("fields", "address", "closed"):
                    if part in x:
                        self.bad(path, f"a message not sent states no {part!r}")
                n = x["not_sent"]
                if isinstance(n, dict) and (n.get("reason") == "not_computable") != ("fields" in n):
                    self.bad(path, "the fields are named for a field not computable, and only then")
            return

        def given_value(p, v):
            if isinstance(v, list):
                self.many(p, v, example_value)
            else:
                example_value(p, v)

        one = lambda p, v: self.obj(p, v, {
            "id": lambda q, w: self.text(q, w, _LABEL), "new": self.flag, "within": t,
            "given": lambda q, w: self.map(q, w, given_value, _LABEL)}, ("id",))
        self.obj(path, x, {
            "call": lambda p, v: self.obj(p, v, {
                "mapping": t, "number": t, "action_kind": t, "actor": t, "valid": self.time,
                "entities": lambda q, w: self.map(q, w, lambda r, s: self.many(r, s, one), _LABEL)}),
            "rejected": lambda p, v: self.one_of(p, v, REJECTIONS),
            "rejected_by": t, "entity": t, "at": self.time})
        if not isinstance(x, dict):
            return
        if ("call" in x) == ("rejected" in x):
            self.bad(path, "a message becomes a call, or is rejected by the mapping: one of the two")
        if "rejected" in x and len(x) > 1:
            self.bad(path, "a rejection by the mapping names its reason, and nothing else")

    def fixed_value(self, path, x):
        """A fixed value, a choice, another entity of the action, or a part
        of the call copied as it is."""
        if isinstance(x, dict) and "call" in x:
            return self.obj(path, x, {"call": lambda p, v: self.one_of(p, v, CALL_VALUES)})
        self.value(path, x, names=("choice", "entity"))

    def fact(self, path, x):
        self.obj(path, x, {
            "label": lambda p, v: self.text(p, v, _LABEL), "entity": self.text, "property": self.text,
            "value": lambda p, v: self.value(p, v, in_example=True),
            "valid": self.time, "recorded": self.time,
            "kind": lambda p, v: self.one_of(p, v, FACT_KINDS), "target": self.text,
        }, ("label", "entity", "property"))

    def result(self, path, x, of_call=False):
        kinds = ("recorded", "rejected_by") if of_call else (
            "value", "empty", "not_computable", "accepted", "rejected_by")
        if not isinstance(x, dict) or len([k for k in kinds if k in x]) != 1:
            return self.bad(path, "a result is one of: " + ", ".join(kinds))
        def row(p, v):
            self.obj(p, v, {
                "entity": self.text, "property": self.text,
                "value": lambda q, w: self.value(q, w, in_example=True),
                **{mark: self.flag for mark in ROW_MARKS}}, ("entity", "property"))
            if isinstance(v, dict) and len([m for m in ROW_MARKS if m in v]) > 1:
                self.bad(p, "a fact is one of: " + ", ".join(ROW_MARKS))
        own = {"recorded": lambda p, v: self.many(p, v, row)} if of_call else {
            "value": self.node, "empty": self.flag, "not_computable": self.text, "accepted": self.flag}
        self.obj(path, x, {**own, "rejected_by": self.text, "entity": self.text, "at": self.time})

    def call(self, path, x, result=None):
        """A call of a kind of action, in an example: who, when, and for each
        entity of the action what the caller gives. `result`: the checker of
        its result, where it is not the facts recorded or a rejection."""
        t = self.text
        example_value = lambda p, v: self.value(p, v, in_example=True)

        def given_value(p, v):
            if isinstance(v, dict) and "property" in v:  # the caller names the property
                self.obj(p, v, {"property": t, "value": example_value}, ("property",))
            elif isinstance(v, list):                     # a part that takes many values
                self.many(p, v, example_value)
                seen = [canonical(w) for w in v if isinstance(w, dict)]
                if len(seen) != len(set(seen)):
                    self.bad(p, "a value given twice")
            else:
                example_value(p, v)

        one = lambda p, v: self.obj(p, v, {
            "id": lambda q, w: self.text(q, w, _LABEL), "new": self.flag, "within": t, "concept": t,
            "given": lambda q, w: self.map(q, w, given_value, _LABEL)}, ("id",))
        self.obj(path, x, {
            "action_kind": t, "recorded": self.time, "actor": t, "approver": t,
            "valid": self.time, "reason": t, "task": t, "on_behalf_of": t,
            "entities": lambda p, v: self.map(p, v, lambda q, w: self.many(q, w, one), _LABEL),
            "result": result or (lambda p, v: self.result(p, v, of_call=True))})

    def step(self, path, x):
        """A step of an example of the kind `react`: an action, or the clock
        run to a time; and exactly the firings it sets off."""
        t = self.text
        example_value = lambda p, v: self.value(p, v, in_example=True)
        in_action = isinstance(x, dict) and "action" in x

        def member(p, v):
            self.obj(p, v, {"entity": t, "at": self.time, "late": self.flag}, ("entity",))

        def firing(p, v):
            self.obj(p, v, {
                "reaction": t, "entity": t, "at": self.time, "late": self.flag,
                "entities": lambda q, w: self.map(q, w, t, _LABEL),
                "given": lambda q, w: self.map(q, w, example_value, _LABEL),
                "key": example_value, "members": lambda q, w: self.many(q, w, member),
            }, ("reaction",))
            if not isinstance(v, dict):
                return
            if ("entity" in v) == ("members" in v):
                self.bad(p, "a firing names its entity, or the members gathered: one of the two")
            if "members" in v:
                for part in ("at", "late", "entities", "given"):
                    if part in v:
                        self.bad(p, f"a firing that gathers has no {part!r} of its own")
            elif "key" in v:
                self.bad(p, "only a firing that gathers has a key")
            elif "late" in v and not in_action:
                self.bad(p, "the clock brings no late knowledge: 'late' belongs to a step that is an action")
            elif in_action and "at" in v and "late" not in v:
                self.bad(p, "a firing set off by an action is at the recorded time of the action: "
                            "'at' is written only with 'late'")

        self.obj(path, x, {
            "clock": self.time,
            "action": lambda p, v: self.obj(p, v, {
                "recorded": self.time, "actor": t, "approver": t, "action_kind": t, "reason": t,
                "task": t, "on_behalf_of": t, "facts": lambda q, w: self.many(q, w, self.fact)}),
            "fires": lambda p, v: self.many(p, v, firing)})
        if isinstance(x, dict) and ("clock" in x) == ("action" in x):
            self.bad(path, "a step is an action, or the clock run to a time: one of the two")

    def example(self, path, x):
        t = self.text
        facts = lambda p, v: self.many(p, v, self.fact)
        self.obj(path, x, {
            "form": lambda p, v: None,
            "kind": lambda p, v: self.one_of(
                p, v, ("compute", "accept", "reject", "call", "react", "sees", "agent") + MESSAGE_KINDS),
            "title": t, "explanation": t, "domain": t,
            "zone": lambda p, v: self.text(p, v, _OFFSET),
            "status": lambda p, v: self.one_of(p, v, ("active", "replaced")),
            "reason": t, "replaced_by": t,
            "facts": lambda p, v: self.obj(p, v, {"as_in": t, "recorded": self.time, "rows": facts}),
            "action": lambda p, v: self.obj(p, v, {
                "recorded": self.time, "actor": t, "approver": t, "action_kind": t, "reason": t,
                "task": t, "on_behalf_of": t,
                "facts": facts, "result": self.result}),
            "call": self.call,
            "steps": lambda p, v: self.many(p, v, self.step),
            "message": self.message, "send": self.send,
            "result": lambda p, v: self.message_result(p, v, x.get("kind")),
            "reader": t, "read_at": self.time,
            "tasks": lambda p, v: self.map(p, v, self.task, _LABEL),
            "attempts": lambda p, v: self.many(p, v, self.attempt),
            "questions": (lambda p, v: self.many(p, v, self.sees_question)) if x.get("kind") == "sees"
            else lambda p, v: self.many(p, v, lambda q, w: self.obj(q, w, {
                "entity": t, "property": t, "args": lambda r, s: self.many(r, s, self.node),
                "T": self.time, "R": self.time, "result": self.result})),
        })
        if isinstance(x, dict) and isinstance(x.get("action"), dict):
            pass  # D-159: a reason may be written on any action of an example
        if isinstance(x, dict) and "steps" in x and x.get("kind", "react") != "react":
            self.bad(path, "only an example of the kind 'react' has steps")
        if isinstance(x, dict) and x.get("kind") == "react":
            for part in ("action", "call", "questions"):
                if part in x:
                    self.bad(path, f"an example of the kind 'react' has steps, and no {part!r}")
        if isinstance(x, dict):
            of_a_message = x.get("kind") in MESSAGE_KINDS
            for part in ("message", "send", "result"):
                if part in x and not of_a_message:
                    self.bad(path, f"only an example of a message has {part!r}")
            if of_a_message:
                for part in ("action", "call", "steps", "questions"):
                    if part in x:
                        self.bad(path, f"an example of a message has no {part!r}")
                if x["kind"] == "message_in" and "send" in x:
                    self.bad(path, "an example of a message in has no 'send'")
                if x["kind"] == "message_out" and "message" in x:
                    self.bad(path, "an example of a message out has no 'message'")
                sender = x["message"].get("sender") if isinstance(x.get("message"), dict) else None
                if x["kind"] == "answer" and sender is not None:
                    self.bad(path, "the sender of an answer is the outside system it was sent to")
        if isinstance(x, dict):
            for part in ("reader", "read_at"):
                if part in x and x.get("kind") != "sees":
                    self.bad(path, f"only an example of the kind 'sees' has {part!r}")
            if x.get("kind") == "sees":
                for part in ("action", "call", "steps", "message", "send", "result"):
                    if part in x:
                        self.bad(path, f"an example of the kind 'sees' has questions, and no {part!r}")
        if isinstance(x, dict):
            for part in ("tasks", "attempts"):
                if part in x and x.get("kind") != "agent":
                    self.bad(path, f"only an example of the kind 'agent' has {part!r}")
            if x.get("kind") == "agent":
                for part in ("action", "call", "steps", "message", "send", "result", "questions"):
                    if part in x:
                        self.bad(path, f"an example of the kind 'agent' has tasks and attempts, and no {part!r}")
        # A label names one fact of its example.
        if isinstance(x, dict):
            parts = [x["facts"].get("rows") if isinstance(x.get("facts"), dict) else None,
                     x["action"].get("facts") if isinstance(x.get("action"), dict) else None]
            if isinstance(x.get("steps"), list):
                parts += [s["action"].get("facts") for s in x["steps"]
                          if isinstance(s, dict) and isinstance(s.get("action"), dict)]
            seen = set()
            for f in (f for part in parts if isinstance(part, list) for f in part):
                label = f.get("label") if isinstance(f, dict) else None
                if isinstance(label, str):
                    if label in seen:
                        self.bad(path, f"label written twice: {label!r}")
                    seen.add(label)

    def document(self, x):
        t = self.text
        self.obj("module", x, {
            "module": lambda p, v: self.text(p, v, _MODULE),
            "version": t,
            "forms": lambda p, v: self.map(p, v, lambda q, w: self.text(q, w, _INTEGER)),
            "uses": lambda p, v: self.map(p, v, t, _MODULE),
            "content": lambda p, v: self.map(p, v, self.card),
            "applies_to": lambda p, v: self.map(p, v, lambda q, w: self.map(
                q, w, lambda r, s: self.obj(r, s, {"required": self.flag}))),
        }, ("module", "version", "forms"))
        self.letters(x)
        if isinstance(x, dict) and isinstance(x.get("forms"), dict):
            self.forms(x)

    def letters(self, x):
        """The letters of every name, by the kind of its card: a concept and a
        choice list start with a capital; a property, a choice, a calculation
        rule, and an example are written in small letters, digits, and
        underscores; a choice of a code list is its code (form/02 §2.4)."""
        content = x.get("content") if isinstance(x, dict) and isinstance(x.get("content"), dict) else {}
        for name, c in content.items():
            if not isinstance(c, dict):
                continue
            pattern = _NAME_LETTERS.get(c["form"]) if isinstance(c.get("form"), str) else None
            if pattern is not None and not pattern.fullmatch(name):
                self.bad(f"module.content.{name}", f"the name {name!r} breaks the letters of its kind (ADDRESS-2)")
            if c.get("form") == "choice_list" and isinstance(c.get("choices"), list):
                pattern = _CODE if c.get("kind") == "code" else _LABEL
                for i, choice in enumerate(c["choices"]):
                    if isinstance(choice, str) and not pattern.fullmatch(choice):
                        self.bad(f"module.content.{name}.choices[{i}]",
                                 f"the choice {choice!r} breaks the letters of its kind (ADDRESS-2)")

    def forms(self, x):
        """Guard 1: the document names every form it uses, in a version this
        reader knows. A form or a version it does not know is refused, never
        guessed."""
        stated = x["forms"]
        for form, version in stated.items():
            if version not in KNOWN_FORMS.get(form, ()):
                self.bad("module.forms", f"form {form!r} in version {version!r} is not known to this reader")
        used = {"module"}
        content = x.get("content") if isinstance(x.get("content"), dict) else {}
        for c in content.values():
            if not isinstance(c, dict) or c.get("form") not in FORMS:
                continue
            used.add(c["form"])
            if c["form"] == "property" and ("setting" in c or "default" in c):
                used.add("setting")
            if c["form"] == "example" and (
                    "call" in c or (isinstance(c.get("action"), dict) and "action_kind" in c["action"])):
                used.add("action_kind")
            if "formula" in c or c["form"] in ("example", "reaction", "read_rule", "agent_workflow"):
                used.add("formula")
            if c["form"] == "example" and (c.get("kind") == "agent" or "tasks" in c or "attempts" in c):
                used.add("agent_workflow")
                attempts = c.get("attempts") if isinstance(c.get("attempts"), list) else []
                if any(isinstance(a, dict) and "call" in a for a in attempts):
                    used.add("action_kind")
            steps = c.get("steps") if c["form"] == "example" and isinstance(c.get("steps"), list) else []
            if c["form"] == "example" and (c.get("kind") == "react" or "steps" in c):
                used.add("reaction")
            if any(isinstance(s, dict) and isinstance(s.get("action"), dict) and "action_kind" in s["action"]
                   for s in steps):
                used.add("action_kind")
            if c["form"] == "choice_list" and "ordered" in c:
                used.add("ordered_choices")
            if c["form"] == "example" and c.get("kind") in ("message_in", "answer"):
                used.add("incoming_mapping")
                result = c.get("result") if isinstance(c.get("result"), dict) else {}
                if isinstance(result.get("call"), dict) and "action_kind" in result["call"]:
                    used.add("action_kind")
            if c["form"] == "example" and c.get("kind") in ("message_out", "answer"):
                used.add("outgoing_mapping")
            if c["form"] == "example" and (
                    c.get("kind") == "sees" or "reader" in c or "read_at" in c
                    or (isinstance(c.get("result"), dict) and "closed" in c["result"])):
                used.add("read_rule")
            if c["form"] == "example" and isinstance(c.get("action"), dict) and (
                    "task" in c["action"] or "on_behalf_of" in c["action"]):
                used.add("action_parts")
        used |= _extensions_used(content)
        if x.get("applies_to"):
            used.add("applies_to")
        for form in sorted(used - set(stated) - {"formula"}):
            self.bad("module.forms", f"form {form!r} is used and not stated")
        if "formula" in used and "formula" not in stated and _holds_formula(content):
            self.bad("module.forms", "form 'formula' is used and not stated")


KNOWN_FORMS = {form: ("1",) for form in ("module", "applies_to", "formula", "setting") + FORMS + EXTENSION_FORMS}


def own_settings(workflow: dict) -> set:
    """The settings of a workflow itself: those its limits point to, and the
    one that names who answers for it. An agent never changes them (D-83,
    fence 3)."""
    lim = workflow.get("limits") if isinstance(workflow.get("limits"), dict) else {}
    own = {v for v in lim.values() if isinstance(v, str)}
    if isinstance(lim.get("actions_per_period"), dict) and isinstance(lim["actions_per_period"].get("limit"), str):
        own.add(lim["actions_per_period"]["limit"])
    if isinstance(lim.get("only_for"), dict):
        for names in lim["only_for"].values():
            if isinstance(names, dict):
                own |= {v for v in names.values() if isinstance(v, str)}
    if isinstance(workflow.get("responsible"), str):
        own.add(workflow["responsible"])
    return own


def _extensions_used(x) -> set:
    """The extensions of the rule language that the formulas below use."""
    used = set()
    if isinstance(x, dict):
        if x.get("op") == "call":
            if isinstance(x.get("name"), str) and x["name"] in EXTENSION_OF:
                used.add(EXTENSION_OF[x["name"]])
            if isinstance(x.get("named"), dict) and "descending" in x["named"]:
                used.add("order_and_filter")
        if (x.get("op") == "get" and x.get("name") in ACTION_PARTS
                and isinstance(x.get("from"), dict) and x["from"].get("op") == "this_action"):
            used.add("action_parts")
        for v in x.values():
            used |= _extensions_used(v)
    elif isinstance(x, list):
        for v in x:
            used |= _extensions_used(v)
    return used


def _holds_formula(x) -> bool:
    if isinstance(x, dict):
        return "op" in x or any(_holds_formula(v) for v in x.values())
    return isinstance(x, list) and any(_holds_formula(v) for v in x)


def _nothing_but_json_text(path, x, problems):
    """No number and no null anywhere, whatever the form."""
    if x is None:
        problems.append(f"{path}: null is not used")
    elif isinstance(x, (int, float)) and not isinstance(x, bool):
        problems.append(f"{path}: a JSON number is not allowed")
    elif isinstance(x, dict):
        for k, v in x.items():
            _nothing_but_json_text(f"{path}.{k}", v, problems)
    elif isinstance(x, list):
        for i, v in enumerate(x):
            _nothing_but_json_text(f"{path}[{i}]", v, problems)


# --- The standard's rules on what is written (D-137) ------------------------
#
# The rules the standard's reader applies to one module as it reads it, said
# of the document: how a name, a call, a value type, a version, and a bridge
# are written. Whether a part is there at all is completeness, the compiler's
# (principle 7). Each rule is the standard's: appendix A §2.4-§2.8, form/02
# §2.4, form/04 (CONCEPT-5), NOTATION-10, NOTATION-15, RELATION-8.

_NAME_PIECE = r"[A-Za-z_][A-Za-z0-9_]*(?:-[A-Za-z0-9]+)*[²³]?"
_NAME_TOKEN = re.compile(rf"{_NAME_PIECE}(?:[/·]{_NAME_PIECE})*")
_LOCAL = re.compile(r"[a-z][a-z0-9_]*")
_TYPE_TO = re.compile(r"[A-Za-z0-9_/-]+")
_VERSION = re.compile(r"\S+")
_MODULE_ADDRESS = re.compile(r"[a-z0-9-]+/[a-z0-9-]+")
_CONTENT_ADDRESS = re.compile(r"[a-z0-9-]+/[a-z0-9-]+/[A-Za-z][A-Za-z0-9_]*")
_IRI = re.compile(r"[a-z][a-z0-9+.-]*://\S+")
QUANTITIES = ("money", "duration", "mass", "length")

# The call form of each operation (appendix A §2.7, NOTATION-15): the forms
# of the plain arguments, and the named arguments with their kind and whether
# they are required. u a formula, p a binding of one name, p2 of two, k a
# concept's name, s a unit. The extensions' forms are those of format.md.
_PRECISION = {"to": ("u", True)}
CALL_FORMS = {
    "all": (("k", "k p"), {}), "single": (("u",), {}), "count": (("u",), {}), "exists": (("u",), {}),
    "unit_of": (("u",), {}), "before_action": (("u",), {}), "each": (("u p",), {}),
    "each_merged": (("u p",), {}), "group": (("u",), {"by": ("p", True)}), "sum": (("u", "u p"), {}),
    "min": (("u", "u p", "u u"), {}), "max": (("u", "u p", "u u"), {}), "all_match": (("u p",), {}),
    "any_match": (("u p",), {}), "power": (("u u",), {}), "floor_multiple": (("u",), {"of": ("u", True)}),
    "range": (("u u",), {}), "overlap": (("u u",), {}), "at": (("u u",), {}), "append": (("u u",), {}),
    "difference": (("u u s",), {}), "span": (("u s",), {}), "split": (("u",), {"step": ("u", True)}),
    "history": (("u",), {"in": ("u", True)}), "convert": (("u",), {"to": ("s", True)}),
    "not_computable": (("u",), {}),
    "fold": (("u",), {"order_by": ("p", False), "descending": ("u", False), "initial": ("u", True),
                      "step": ("p2", True)}),
    "iterate": (("",), {"initial": ("u", True), "step": ("p", True), "until": ("p", True),
                        "limit": ("u", True)}),
    "length": (("u",), {}), "cut": (("u",), {"from": ("u", True), "count": ("u", True)}),
    "join": (("u",), {"with": ("u", True)}), "contains": (("u u",), {}), "text": (("u",), {}),
    "root": (("u u",), _PRECISION), "exp": (("u",), _PRECISION), "ln": (("u",), _PRECISION),
    "sin": (("u",), _PRECISION), "cos": (("u",), _PRECISION), "atan": (("u",), _PRECISION),
    "pi": (("",), _PRECISION), "filter": (("u p",), {}),
}
KEYWORDS = frozenset({"this", "T", "this_action", "contributions", "yes", "no", "if", "then", "else",
                      "and", "or", "not", "in", "let", "with"}) | frozenset(CALL_FORMS)
_AGAINST = "written against the standard's notation"


def _full(pattern, x) -> bool:
    return isinstance(x, str) and pattern.fullmatch(x) is not None


def _name(x) -> bool:
    return _full(_NAME_TOKEN, x) and x not in KEYWORDS


def _local(x) -> bool:
    return _full(_LOCAL, x) and x not in KEYWORDS


def _argument_kind(a) -> str:
    if isinstance(a, dict) and "bind" in a:
        n = len(a["bind"]) if isinstance(a["bind"], list) else 0
        return {1: "p", 2: "p2"}.get(n, "?")
    if isinstance(a, dict) and "unit" in a:
        return "s"
    if isinstance(a, dict) and a.get("op") == "name":
        return "k"
    return "u"


def _fits(kind: str, a) -> bool:
    found = _argument_kind(a)
    return found in ("u", "k") if kind == "u" else found == kind


def _call_written(x) -> bool:
    """What is written of a call fits its form: no argument it does not take,
    none of the wrong kind. An argument not written yet is a half-done draft,
    and its absence is the compiler's to find (principle 7)."""
    positional, named_forms = CALL_FORMS[x["name"]]
    args = x.get("args") if isinstance(x.get("args"), list) else []
    named = x.get("named") if isinstance(x.get("named"), dict) else {}
    if not any(len(f.split()) >= len(args) and all(_fits(k, a) for k, a in zip(f.split(), args))
               for f in positional):
        return False
    if not all(k in named_forms and _fits(named_forms[k][0], v) for k, v in named.items()):
        return False
    return x["name"] != "history" or not args or (isinstance(args[0], dict) and args[0].get("op") == "get")


def _standard_formula(path, x, problems):
    """Every formula node of the document, wherever it stands."""
    if isinstance(x, list):
        for i, v in enumerate(x):
            _standard_formula(f"{path}[{i}]", v, problems)
        return
    if not isinstance(x, dict):
        return
    op = x.get("op")
    wrong = False
    if op in ("name", "helper"):
        wrong = not _name(x.get("name"))
    elif op in ("get", "with"):
        wrong = not _full(_NAME_TOKEN, x.get("name"))
    elif op == "let":
        wrong = not _local(x.get("name"))
    elif op == "record" and isinstance(x.get("parts"), list):
        names = [p.get("name") for p in x["parts"] if isinstance(p, dict)]
        wrong = any(not _full(_NAME_TOKEN, n) for n in names) or len(set(map(str, names))) != len(names)
    elif op == "call" and isinstance(x.get("name"), str) and x["name"] in CALL_FORMS:
        wrong = not _call_written(x)
    if wrong:
        problems.append(f"{path}: {_AGAINST}")
    for k, v in x.items():
        if k == "bind" and isinstance(v, list):
            for i, n in enumerate(v):
                if not _local(n):
                    problems.append(f"{path}.bind[{i}]: {_AGAINST}")
        elif isinstance(v, (dict, list)):
            _standard_formula(f"{path}.{k}", v, problems)


def _standard_value_type(path, t, intermediate, problems):
    if not isinstance(t, dict) or not isinstance(t.get("type"), str):
        return
    kind = t["type"]
    wrong = ((kind in ("reference", "choice")) != ("to" in t)
             or ("to" in t and not _full(_TYPE_TO, t["to"]))
             or (kind != "number" and ("quantity" in t or "direction" in t))
             or (kind == "number" and not intermediate and "direction" not in t)
             or (isinstance(t.get("quantity"), dict) and any(q not in QUANTITIES for q in t["quantity"])))
    if wrong:
        problems.append(f"{path}: {_AGAINST}")


def _standard_rules(doc, problems):
    if not isinstance(doc, dict):
        return
    bad = lambda path: problems.append(f"{path}: {_AGAINST}")
    if "version" in doc and not _full(_VERSION, doc["version"]):
        bad("module.version")
    if "module" in doc and not _full(_MODULE_ADDRESS, doc["module"]):
        bad("module.module")
    if isinstance(doc.get("uses"), dict):
        for m, v in doc["uses"].items():
            if not (_full(_VERSION, v) and _full(_MODULE_ADDRESS, m)):
                bad(f"module.uses.{m}")
    if isinstance(doc.get("applies_to"), dict):
        for concept, props in doc["applies_to"].items():
            if not _full(_NAME_TOKEN, concept) or (
                    isinstance(props, dict) and any(not _full(_NAME_TOKEN, p) for p in props)):
                bad(f"module.applies_to.{concept}")
    content = doc.get("content") if isinstance(doc.get("content"), dict) else {}
    for name, c in content.items():
        if not isinstance(c, dict):
            continue
        path, form = f"module.content.{name}", c.get("form")
        for i, b in enumerate(c.get("bridges") if isinstance(c.get("bridges"), list) else []):
            if isinstance(b, dict) and isinstance(b.get("target"), str) and not (
                    _full(_CONTENT_ADDRESS, b["target"]) or _full(_IRI, b["target"])):
                bad(f"{path}.bridges[{i}]")
        if form in ("concept", "computed", "helper", "constraint", "choice"):
            for part in ("parent", "concept", "list"):
                if isinstance(c.get(part), str) and not _full(_NAME_TOKEN, c[part]):
                    bad(f"{path}.{part}")
        if form == "contribution" and isinstance(c.get("to"), dict):
            if not (_full(_NAME_TOKEN, c["to"].get("concept")) and _full(_LOCAL, c["to"].get("property"))):
                bad(f"{path}.to")
        if form == "property":
            _standard_value_type(f"{path}.type", c.get("type"), False, problems)
        if form in ("computed", "helper"):
            _standard_value_type(f"{path}.result", c.get("result"), form == "helper", problems)
            for i, p in enumerate(c.get("parameters") if isinstance(c.get("parameters"), list) else []):
                if not _local(p):
                    bad(f"{path}.parameters[{i}]")
    seen = {n for n in content if isinstance(n, str)}
    for name, c in content.items():
        if isinstance(c, dict) and c.get("form") == "choice_list" and isinstance(c.get("choices"), list):
            for i, choice in enumerate(c["choices"]):
                if isinstance(choice, str):
                    if choice in seen:  # ADDRESS-3: a name once in a module
                        bad(f"module.content.{name}.choices[{i}]")
                    seen.add(choice)
    _standard_formula("module", doc, problems)
    _units("module", doc, problems)


def _units(path, x, problems):
    """A unit, where one is written, has a code above the line: an empty unit
    is no unit, and is left out (one writing); a unit of nothing but powers
    below the line the standard cannot write (appendix A §2.4)."""
    if isinstance(x, list):
        for i, v in enumerate(x):
            _units(f"{path}[{i}]", v, problems)
        return
    if not isinstance(x, dict):
        return
    unit = x.get("unit")
    is_unit = ("number" in x or set(x) == {"unit"}) and isinstance(unit, dict) and all(isinstance(p, str) for p in unit.values())
    if is_unit and not any(_full(_INTEGER_TEXT, p) and not p.startswith("-") for p in unit.values()):
        problems.append(f"{path}.unit: {_AGAINST}")
    for k, v in x.items():
        if isinstance(v, (dict, list)):
            _units(f"{path}.{k}", v, problems)


_INTEGER_TEXT = re.compile(r"-?[1-9][0-9]*")


def check(doc) -> list[str]:
    """What is wrong with the form of a document; empty if it is well formed."""
    c = _Check()
    _nothing_but_json_text("module", doc, c.problems)
    c.document(doc)
    _standard_rules(doc, c.problems)
    return c.problems
