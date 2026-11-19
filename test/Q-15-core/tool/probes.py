"""The core's own probes: examples written for the judge of the check
Q-15-core, where the standard's cases and the system's samples hold no
example that a planted fault of the core would change (criterion 4).

    python -I -X utf8 tool/probes.py

Writes probes/<case>/*.json. Each example states its result; the reference
calculator must give that result too (tool/answers.py), so a probe is
proved by the reference before it judges the core.
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def v(n: str) -> dict:
    return {"op": "value", "value": {"number": n}}


def name(x: str) -> dict:
    return {"op": "name", "name": x}


def get(prop: str, base: dict) -> dict:
    return {"op": "get", "name": prop, "from": base}


THIS = {"op": "this"}
ALL = {"op": "call", "name": "all", "args": [name("Account")]}
NUMBER = {"type": "number", "direction": "no_direction"}


def computed(concept: str, formula: dict) -> dict:
    return {"form": "computed", "concept": concept, "result": NUMBER, "open": False, "formula": formula}


def iterate(limit: str) -> dict:
    return {"op": "call", "name": "iterate", "args": [], "named": {
        "initial": v("0"),
        "step": {"bind": ["n"], "body": {"op": "add", "a": name("n"), "b": v("1")}},
        "until": {"bind": ["n"], "body": {"op": "at_least", "a": name("n"), "b": v("3")}},
        "limit": v(limit)}}


def fact(label, entity, prop, value, valid, recorded=None) -> dict:
    f = {"label": label, "entity": entity, "property": prop, "value": value, "valid": valid}
    if recorded:
        f["recorded"] = recorded
    return f


def account(label: str, entity: str, valid: str = "2026-10-01", recorded: str | None = None) -> dict:
    return fact(label, entity, "type", {"concept": "Account"}, valid, recorded)


def example(title: str, explanation: str, rows: list, entity: str, prop: str, result: dict) -> dict:
    return {"form": "example", "kind": "compute", "title": title, "explanation": explanation,
            "zone": "+07:00", "facts": {"recorded": "2026-10-05T10:00:00+07:00", "rows": rows},
            "questions": [{"entity": entity, "property": prop, "T": "2026-10-06", "R": "2026-10-06",
                           "result": result}]}


EVALUATOR = {
    "module": "probe/evaluator", "version": "v1",
    "forms": {"module": "1", "concept": "1", "property": "1", "computed": "1", "example": "1",
              "formula": "1", "iterate": "1"},
    "content": {
        "Account": {"form": "concept"},
        "Report": {"form": "concept"},
        "amount": {"form": "property", "type": NUMBER},
        "third": computed("Account", {"op": "divide", "a": get("amount", THIS), "b": v("3")}),
        "steps_short": computed("Account", iterate("2")),
        "steps_exact": computed("Account", iterate("3")),
        "order_code": computed("Report", {"op": "call", "name": "fold", "args": [ALL], "named": {
            "order_by": {"bind": ["x"], "body": v("0")},
            "initial": v("0"),
            "step": {"bind": ["s", "x"], "body": {
                "op": "add", "a": {"op": "multiply", "a": name("s"), "b": v("10")},
                "b": get("amount", name("x"))}}}}),
        "sixths": computed("Report", {"op": "call", "name": "sum", "args": [
            {"op": "call", "name": "each", "args": [ALL, {"bind": ["x"], "body": get("amount", name("x"))}]},
            {"bind": ["v"], "body": {"op": "divide", "a": v("6"), "b": name("v")}}]}),
        "rounding_needed": example(
            "A third that does not end",
            "One divided by three does not terminate; a computed property is not rounded by itself (CALC-21).",
            [account("f1", "a1"), fact("f2", "a1", "amount", {"number": "1"}, "2026-10-01")],
            "a1", "third", {"not_computable": "needs rounding"}),
        "limit_one_short": example(
            "One step short of the condition",
            "From 0, adding 1, the condition n ≥ 3 holds after 3 steps; a limit of 2 is reached first.",
            [account("f1", "a1")], "a1", "steps_short", {"not_computable": "limit of steps reached"}),
        "limit_exact": example(
            "The condition holds at the limit",
            "With a limit of 3 the third step is taken, and the condition holds.",
            [account("f1", "a1")], "a1", "steps_exact", {"value": v("3")}),
        "tie_by_recorded_time": example(
            "Two types valid at the same time",
            "a2 was recorded first, so it comes first in the tie-breaker (06 §2.6): 2, then 1.",
            [account("f1", "a1", recorded="2026-10-05T10:00:00+07:00"),
             account("f2", "a2", recorded="2026-10-03T10:00:00+07:00"),
             fact("f3", "a1", "amount", {"number": "1"}, "2026-10-01"),
             fact("f4", "a2", "amount", {"number": "2"}, "2026-10-01"),
             fact("f5", "r", "type", {"concept": "Report"}, "2026-10-01")],
            "r", "order_code", {"value": v("21")}),
        "topmost_reason": example(
            "Two members fail",
            "Over values with no order, every member is computed; a zero and an empty amount fail, "
            "and the reason reported is the topmost (06 §2.9): empty value.",
            [account("f1", "a1"), account("f2", "a2", valid="2026-10-02"),
             fact("f3", "a1", "amount", {"number": "0"}, "2026-10-01"),
             fact("f4", "r", "type", {"concept": "Report"}, "2026-10-01")],
            "r", "sixths", {"not_computable": "empty value"}),
    },
}


def main() -> int:
    out = ROOT / "probes" / "91-evaluator"
    out.mkdir(parents=True, exist_ok=True)
    (out / "probe.evaluator@v1.json").write_bytes(
        (json.dumps(EVALUATOR, ensure_ascii=False, indent=1) + "\n").encode("utf-8"))
    print("1 document, 5 examples")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
