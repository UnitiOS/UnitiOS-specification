"""A stand-in for the part of the system that computes the extensions of the
rule language: the evaluator, which does not exist yet.

A draft of the check Q-15-module-format, not product code. The standard's
reference calculator is not changed: `install()` adds to it, in this process
only, the call forms and the operations of ../format.md, "The extensions of
the rule language". Whatever the standard defines is still computed by the
calculator itself.

What has no notation - the mark `ordered` of a choice list, and the system's
parts of the action of an example - reaches the stand-in through the side
table `SIDE`, filled by the proof tool from the document.
"""

from __future__ import annotations

import datetime as dt
import math
import sys
from fractions import Fraction
from pathlib import Path

REFERENCE = Path(__file__).resolve().parents[4] / "uniti-standard" / "reference"
sys.path.insert(0, str(REFERENCE))

from calculator import compute as C        # noqa: E402
from calculator import examples as E       # noqa: E402
from calculator import operations as O     # noqa: E402
from calculator import reader as R         # noqa: E402
from calculator import values as V         # noqa: E402

LIMIT_REACHED = "limit of steps reached"
OUTSIDE_DOMAIN = "outside the domain of the function"
NEW_REASON_KINDS = (LIMIT_REACHED, OUTSIDE_DOMAIN)

# Call forms, in the reader's own table language: positional forms, then the
# named arguments in their one order, each with its kind and "required".
PRECISION = {"to": ("u", True)}
CALL_FORMS = {
    "iterate": (("",), {"initial": ("u", True), "step": ("p", True),
                        "until": ("p", True), "limit": ("u", True)}),
    "length": (("u",), {}),
    "cut": (("u",), {"from": ("u", True), "count": ("u", True)}),
    "join": (("u",), {"with": ("u", True)}),
    "contains": (("u u",), {}),
    "text": (("u",), {}),
    "root": (("u u",), dict(PRECISION)),
    "exp": (("u",), dict(PRECISION)),
    "ln": (("u",), dict(PRECISION)),
    "sin": (("u",), dict(PRECISION)),
    "cos": (("u",), dict(PRECISION)),
    "atan": (("u",), dict(PRECISION)),
    "pi": (("",), dict(PRECISION)),
    "filter": (("u p",), {}),
}
FOLD = (("u",), {"order_by": ("p", False), "descending": ("u", False),
                 "initial": ("u", True), "step": ("p2", True)})

# The side table: what the notation cannot say.
SIDE = {
    "ordered": {},   # address of a choice list -> its choices, in order
    "kinds": set(),  # the names of the kinds of action in the documents read
    "actions": {},   # address of an example -> {"kind", "task", "on_behalf_of"}
}
_current_action: dict = {}

PURE = V.Unit.from_map({})


# --- Small helpers ---------------------------------------------------------

def _number(x, what) -> V.Number:
    x = O.require_value(x, what)
    if not isinstance(x, V.Number):
        raise V.NotationError(f"{what} needs a number")
    return x


def _pure(x, what) -> Fraction:
    n = _number(x, what)
    if not n.unit.dimensionless:
        raise V.NotComputable("unit mismatch", f"{what} takes a number without a unit, not {n}")
    return n.value


def _whole(x, what) -> int:
    v = _pure(x, what)
    if v.denominator != 1:
        raise V.NotComputable(OUTSIDE_DOMAIN, f"{what} takes a whole number, not {v}")
    return int(v)


def _text(x, what) -> V.Text:
    x = O.require_value(x, what)
    if not isinstance(x, V.Text):
        raise V.NotationError(f"{what} needs a text")
    return x


def _precision(self, n, env, unit=PURE) -> Fraction:
    p = _number(self.evaluate(n.arg("to"), env), f"{n.name}, to")
    if p.unit != unit:
        raise V.NotComputable("unit mismatch", f"the precision of {n.name} is {p}, its result is in {unit or 'no unit'}")
    if p.value <= 0:
        raise V.NotationError(f"the precision of {n.name} must be more than zero")
    return p.value


# --- Functions with a written precision ------------------------------------
# The result is the largest multiple of the precision that is not more than
# the true value. Each function gives bounds of the true value, tightened
# until both bounds fall on the same multiple. The true value is irrational
# except at the points handled first, so the loop always ends.

def _floored(bounds, p: Fraction) -> Fraction:
    digits = 30
    while True:
        low, high = bounds(digits)
        a, b = math.floor(low / p), math.floor(high / p)
        if a == b:
            return a * p
        digits *= 2


def _atan_small(x: Fraction, digits: int):
    """Bounds of atan(x) for |x| <= 1/2: an alternating series."""
    if x < 0:
        low, high = _atan_small(-x, digits)
        return -high, -low
    eps, total, k, power = Fraction(1, 10 ** digits), Fraction(0), 0, x
    while True:
        term = power / (2 * k + 1)
        if term < eps:
            return (total, total + term) if k % 2 == 0 else (total - term, total)
        total += term if k % 2 == 0 else -term
        power *= x * x
        k += 1


def _pi(digits: int):
    """Machin: pi = 16 atan(1/5) - 4 atan(1/239)."""
    a_low, a_high = _atan_small(Fraction(1, 5), digits + 3)
    b_low, b_high = _atan_small(Fraction(1, 239), digits + 3)
    return 16 * a_low - 4 * b_high, 16 * a_high - 4 * b_low


def _atan(x: Fraction, digits: int):
    if x < 0:
        low, high = _atan(-x, digits)
        return -high, -low
    if x <= Fraction(1, 2):
        return _atan_small(x, digits)
    pi_low, pi_high = _pi(digits)
    if x <= 2:   # atan(x) = pi/4 + atan((x - 1) / (x + 1))
        low, high = _atan_small((x - 1) / (x + 1), digits)
        return pi_low / 4 + low, pi_high / 4 + high
    low, high = _atan_small(1 / x, digits)   # atan(x) = pi/2 - atan(1/x)
    return pi_low / 2 - high, pi_high / 2 - low


def _sin_cos(x: Fraction, digits: int, sine: bool):
    """The power series; alternating, and falling once k passes |x|."""
    if abs(x) > 1000:
        raise V.NotationError("the stand-in computes sin and cos only up to 1,000 radians")
    eps = Fraction(1, 10 ** digits)
    k = 1 if sine else 0
    term, total = (x if sine else Fraction(1)), Fraction(0)
    while True:
        if abs(term) < eps and k > abs(x):
            return total - abs(term), total + abs(term)
        total += term
        term = -term * x * x / ((k + 1) * (k + 2))
        k += 2


def _exp(x: Fraction, digits: int):
    if x < 0:
        low, high = _exp(-x, digits)
        return 1 / high, 1 / low
    halvings = 0
    while x > Fraction(1, 2):
        x /= 2
        halvings += 1
    eps = Fraction(1, 10 ** (digits + halvings))
    total, term, k = Fraction(0), Fraction(1), 0
    while term >= eps:
        total += term
        k += 1
        term = term * x / k
    low, high = total, total + 2 * term   # the tail is less than twice its first term
    for _ in range(halvings):
        low, high = low * low, high * high
    return low, high


def _atanh_small(z: Fraction, digits: int):
    """Bounds of atanh(z) for |z| <= 1/3."""
    if z < 0:
        low, high = _atanh_small(-z, digits)
        return -high, -low
    eps, total, k, power = Fraction(1, 10 ** digits), Fraction(0), 0, z
    while True:
        term = power / (2 * k + 1)
        if term < eps:
            return total, total + term / (1 - z * z)
        total += term
        power *= z * z
        k += 1


def _ln(x: Fraction, digits: int):
    halvings = 0   # x = m * 2**halvings, with m between 2/3 and 4/3
    while x > Fraction(4, 3):
        x /= 2
        halvings += 1
    while x < Fraction(2, 3):
        x *= 2
        halvings -= 1
    low, high = _atanh_small((x - 1) / (x + 1), digits)
    two_low, two_high = _atanh_small(Fraction(1, 3), digits)   # ln 2 = 2 atanh(1/3)
    if halvings >= 0:
        return 2 * low + 2 * halvings * two_low, 2 * high + 2 * halvings * two_high
    return 2 * low + 2 * halvings * two_high, 2 * high + 2 * halvings * two_low


def _integer_root(y: int, n: int) -> int:
    """The largest whole k with k**n <= y."""
    low, high = 0, 1
    while high ** n <= y:
        high *= 2
    while high - low > 1:
        mid = (low + high) // 2
        low, high = (mid, high) if mid ** n <= y else (low, mid)
    return low


# --- The operations --------------------------------------------------------

def _op_iterate(self, n, env):
    """Level 4. The condition is asked of the starting state first."""
    limit = _whole(self.evaluate(n.arg("limit"), env), "iterate, limit")
    state = self.evaluate(n.arg("initial"), env)
    steps = 0
    while True:
        if O.as_yes_no(self._bind(n.arg("until"), env, state), "iterate, until"):
            return state
        if steps >= limit:
            raise V.NotComputable(LIMIT_REACHED, f"the condition does not hold after {limit} steps")
        state = self._bind(n.arg("step"), env, state)
        steps += 1


def _op_length(self, n, env):
    return V.Number(Fraction(len(_text(self.evaluate(n.positional[0], env), "length").content)))


def _op_cut(self, n, env):
    t = _text(self.evaluate(n.positional[0], env), "cut")
    start = _whole(self.evaluate(n.arg("from"), env), "cut, from")
    count = _whole(self.evaluate(n.arg("count"), env), "cut, count")
    if start < 1 or count < 0 or start - 1 + count > len(t.content):
        raise V.NotComputable(
            OUTSIDE_DOMAIN, f"cut from {start}, {count} characters, of a text of {len(t.content)}")
    return V.Text(t.content[start - 1:start - 1 + count], t.language)


def _op_join(self, n, env):
    k = O._as_collection(self.evaluate(n.positional[0], env), "join")
    between = _text(self.evaluate(n.arg("with"), env), "join, with")
    members = [_text(m, "join") for m in k.members]
    if not k.ordered and any(m != members[0] for m in members):
        raise V.NotComputable("undefined order", "join over a collection with no order")
    languages = {m.language for m in members}
    language = languages.pop() if len(languages) == 1 else None
    return V.Text(between.content.join(m.content for m in members), language)


def _op_contains(self, n, env):
    t = _text(self.evaluate(n.positional[0], env), "contains")
    return _text(self.evaluate(n.positional[1], env), "contains").content in t.content


def number_text(x: Fraction) -> str:
    """The one writing of a number, as the module document writes it."""
    sign, x = ("-" if x < 0 else ""), abs(x)
    whole, rest = divmod(x.numerator, x.denominator)
    digits = ""
    while rest:
        rest *= 10
        digit, rest = divmod(rest, x.denominator)
        digits += str(digit)
    return sign + str(whole) + ("." + digits if digits else "")


def _op_text(self, n, env):
    x = O.require_value(self.evaluate(n.positional[0], env), "text")
    if isinstance(x, V.Number):
        if not x.unit.dimensionless:
            raise V.NotComputable("unit mismatch", f"text takes a number without a unit, not {x}")
        if not V.terminates(x.value):
            raise V.NotComputable("needs rounding", f"text of {x}")
        return V.Text(number_text(x.value))
    if isinstance(x, dt.date) and not isinstance(x, dt.datetime):
        return V.Text(x.isoformat())
    raise V.NotationError(f"text is for a number or a date, not {O._type_name(x)}")


def _op_root(self, n, env):
    x = _number(self.evaluate(n.positional[0], env), "root")
    degree = _whole(self.evaluate(n.positional[1], env), "root")
    if degree < 2:
        raise V.NotationError("root takes a whole number of 2 or more")
    if any(p % degree for _, p in x.unit.parts):
        raise V.NotComputable("unit mismatch", f"the root {degree} of {x.unit}")
    unit = V.Unit.from_map({code: p // degree for code, p in x.unit.parts})
    p = _precision(self, n, env, unit)
    if x.value < 0 and degree % 2 == 0:
        raise V.NotComputable(OUTSIDE_DOMAIN, f"the root {degree} of {x}")
    scaled = abs(x.value) / p ** degree
    k = _integer_root(math.floor(scaled), degree)
    if x.value < 0 and Fraction(k) ** degree != scaled:
        k += 1   # the floor of a negative root
    return V.Number((-k if x.value < 0 else k) * p, unit)


def _function(name, exact_at, exact_value, bounds, domain=lambda x: True):
    def op(self, n, env):
        x = _pure(self.evaluate(n.positional[0], env), name)
        p = _precision(self, n, env)
        if not domain(x):
            raise V.NotComputable(OUTSIDE_DOMAIN, f"{name}({x})")
        if x == exact_at:
            return V.Number(math.floor(Fraction(exact_value) / p) * p)
        return V.Number(_floored(lambda digits: bounds(x, digits), p))
    return op


def _op_pi(self, n, env):
    return V.Number(_floored(_pi, _precision(self, n, env)))


def _op_filter(self, n, env):
    k, kept = self._members(n, env, n.positional[1])
    return V.Collection(tuple(m for m, yes in zip(k.members, kept) if O.as_yes_no(yes, "filter")), k.ordered)


_fold = C.Evaluator._op_fold


def _op_fold(self, n, env):
    """`descending: yes` is the exact reverse of the ascending order, the
    tie-breaker included."""
    if n.arg("descending") is None:
        return _fold(self, n, env)
    if self.evaluate(n.arg("descending"), env) is not True:
        raise V.NotationError("descending is written only as yes")
    k = O._as_collection(self.evaluate(n.positional[0], env), "fold")
    order_by = n.arg("order_by")
    if order_by is not None:
        pairs = [(m, self._bind(order_by, env, m)) for m in k.members]
        members = O.sort_by_key(
            pairs, k.ordered,
            lambda h: self.tie_key(h, env.T) if isinstance(h, V.Entity) else None, self.zone)
    elif not k.ordered:
        raise V.NotationError("fold over an unordered collection MUST name order_by (CALC-18)")
    else:
        members = list(k.members)
    state = self.evaluate(n.arg("initial"), env)
    for m in reversed(members):
        state = self._bind(n.arg("step"), env, state, m)
    return state


# --- Reading the action, and ordered choices -------------------------------

_special = C.Evaluator._special
_name = C.Evaluator._name
_action = E._Run._action
_order = O._order


def _special_with_parts(self, n, env):
    if n.keyword != "this_action":
        return _special(self, n, env)
    self._constraint_only(env, "this_action")
    parts = {"actor": self.action.actor, "approver": self.action.approver}
    parts.update({k: _current_action.get(k, V.EMPTY) for k in ("kind", "task", "on_behalf_of")})
    return V.Record(parts)


def _kind(name: str) -> V.Choice:
    return V.Choice("kind of action: " + name)


def _name_or_kind(self, n, env):
    """A kind of action is named as a choice is: the compiler looks it up."""
    try:
        return _name(self, n, env)
    except V.NotationError:
        if n.name in SIDE["kinds"]:
            return _kind(n.name)
        raise


def _action_with_parts(self, b):
    result = _action(self, b)
    stated = SIDE["actions"].get(self.example.address, {})
    _current_action.clear()
    if "kind" in stated:
        _current_action["kind"] = _kind(stated["kind"])
    for part in ("task", "on_behalf_of"):
        if part in stated:
            _current_action[part] = self._entity_named(stated[part])
    return result


def _order_with_choices(a, b, default_zone):
    if isinstance(a, V.Choice) and isinstance(b, V.Choice):
        for address, choices in SIDE["ordered"].items():
            names = [address.rpartition("/")[0] + "/" + c for c in choices]
            if a.address in names and b.address in names:
                return names.index(a.address) - names.index(b.address)
        raise V.NotationError(f"{a.address} and {b.address} are not choices of one ordered list")
    return _order(a, b, default_zone)


# --- Install ---------------------------------------------------------------

_installed = False


def install() -> None:
    global _installed
    if _installed:
        return
    _installed = True
    R.CALL_FORMS.update(CALL_FORMS)
    R.CALL_FORMS["fold"] = FOLD
    kinds = frozenset(V.REASON_KINDS) | frozenset(NEW_REASON_KINDS)
    V.REASON_KINDS = E.REASON_KINDS = kinds
    V.REASON_ORDER = C.REASON_ORDER = tuple(V.REASON_ORDER) + NEW_REASON_KINDS
    operations = {
        "iterate": _op_iterate, "length": _op_length, "cut": _op_cut, "join": _op_join,
        "contains": _op_contains, "text": _op_text, "root": _op_root, "pi": _op_pi,
        "filter": _op_filter, "fold": _op_fold,
        "exp": _function("exp", 0, 1, _exp),
        "ln": _function("ln", 1, 0, _ln, domain=lambda x: x > 0),
        "sin": _function("sin", 0, 0, lambda x, d: _sin_cos(x, d, True)),
        "cos": _function("cos", 0, 1, lambda x, d: _sin_cos(x, d, False)),
        "atan": _function("atan", 0, 0, _atan),
    }
    for name, op in operations.items():
        setattr(C.Evaluator, "_op_" + name, op)
        C._OP_METHODS[name] = "_op_" + name
    C.Evaluator._special = _special_with_parts
    C.Evaluator._name = _name_or_kind
    E._Run._action = _action_with_parts
    O._order = _order_with_choices
