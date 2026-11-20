"""The model of the bench (D-128): one model shaped like the insurer, written
as a module in the draft format of step 2 (D-127), with the system's forms
too — the mark for settings and kinds of action.

    python -I -X utf8 shared/insurer/model.py

Writes shared/insurer/insurer.policy@v1.json. What the model holds, from the
bench's decision: a cap read by every claim; policies thirty years old; a
valuation. Its examples state their results, worked out by hand with exact
fractions before any calculator ran them; the reference must give them too
(Q-15-measure, stage 5.2).

Assumptions of the model, not decisions: the valuation is a simple one — the
sum insured discounted over the months left, less the premiums still due,
discounted alike; the months left are the term less the bills issued so far;
the cap holds over the life of a policy, not per year.
"""

from __future__ import annotations

import json
import os
from pathlib import Path

FAULT = int(os.environ.get("MODEL_FAULT", "0"))

HERE = Path(__file__).resolve().parent

THIS = {"op": "this"}
MONEY = {"type": "number", "quantity": {"money": "1"}, "direction": "position"}
NUMBER = {"type": "number", "direction": "position"}


def v(n: str, unit: str | None = None) -> dict:
    x = {"number": n}
    if unit:
        x["unit"] = {unit: "1"}
    return {"op": "value", "value": x}


def idr(n: str) -> dict:
    return {"number": n, "unit": {"IDR": "1"}}


def name(x: str) -> dict:
    return {"op": "name", "name": x}


def get(prop: str, base: dict = THIS) -> dict:
    return {"op": "get", "name": prop, "from": base}


def op(o: str, a: dict, b: dict) -> dict:
    return {"op": o, "a": a, "b": b}


def call(fn: str, *args) -> dict:
    return {"op": "call", "name": fn, "args": list(args)}


def bind(var: str, body: dict) -> dict:
    return {"bind": [var], "body": body}


def of_this(concept: str, var: str, prop: str) -> dict:
    """Every entity of a concept whose reference `prop` is this one."""
    return call("all", name(concept), bind(var, op("equal", get(prop, name(var)), THIS)))


def let(n: str, value: dict, body: dict) -> dict:
    return {"op": "let", "name": n, "value": value, "body": body}


def prop(type_: dict, label: str, **more) -> dict:
    return {"form": "property", "label": {"en": label}, "type": type_} | more


def ref(concept: str, label: str) -> dict:
    return prop({"type": "reference", "to": concept}, label)


# ---------- the facts of the examples ----------

def fact(label, entity, p, value, valid, recorded=None, kind=None, target=None) -> dict:
    f = {"label": label, "entity": entity, "property": p, "value": value, "valid": valid}
    if recorded:
        f["recorded"] = recorded
    if kind:
        f["kind"] = kind
    if target:
        f["target"] = target
    return f


def a_type(label, entity, concept, valid) -> dict:
    return fact(label, entity, "type", {"concept": concept}, valid)


def policy(prefix: str, sum_insured: str, premium: str, term: str, rate: str, cap: str, valid="2026-10-01") -> list:
    return [a_type(f"{prefix}1", "i1", "Insured", valid),
            a_type(f"{prefix}2", "p1", "Policy", valid),
            fact(f"{prefix}3", "p1", "insured", {"entity": "i1"}, valid),
            fact(f"{prefix}4", "p1", "sum_insured", idr(sum_insured), valid),
            fact(f"{prefix}5", "p1", "premium", idr(premium), valid),
            fact(f"{prefix}6", "p1", "term_months", {"number": term}, valid),
            fact(f"{prefix}7", "p1", "valuation_rate", {"percent": rate}, valid),
            fact(f"{prefix}8", "p1", "claim_cap", idr(cap), valid)]


def bill(prefix, b, due, amount="500000") -> list:
    return [a_type(f"{prefix}1", b, "Bill", due),
            fact(f"{prefix}2", b, "policy", {"entity": "p1"}, due),
            fact(f"{prefix}3", b, "amount", idr(amount), due),
            fact(f"{prefix}4", b, "due", {"date": due}, due)]


def claim(prefix, c, service, amount, recorded=None) -> list:
    return [fact(f"{prefix}1", c, "type", {"concept": "Claim"}, service, recorded),
            fact(f"{prefix}2", c, "policy", {"entity": "p1"}, service, recorded),
            fact(f"{prefix}3", c, "amount", idr(amount), service, recorded),
            fact(f"{prefix}4", c, "service", {"date": service}, service, recorded)]


def q(entity, p, T, R, result: dict) -> dict:
    return {"entity": entity, "property": p, "T": T, "R": R, "result": result}


def money(n: str) -> dict:
    return {"value": v(n, "IDR")}


def example(kind: str, title: str, explanation: str, facts: dict, **more) -> dict:
    return {"form": "example", "kind": kind, "title": title, "explanation": explanation,
            "domain": "insurance", "zone": "+07:00", "facts": facts} | more


NOW = "2026-12-31T12:00:00+07:00"
START = "2026-10-01T09:00:00+07:00"

RESERVE = let("i", get("valuation_rate"),
              # fault 2: the months left counted by payments, not bills
              let("n", op("subtract", get("term_months"),
                          call("count", of_this("Payment", "b", "bill") if FAULT == 2 else of_this("Bill", "b", "policy"))),
                  let("vn", call("power", op("divide", v("1"), op("add", v("1"), name("i"))), name("n")),
                      {"op": "helper", "name": "round", "args": [
                          op("subtract", op("multiply", get("sum_insured"), name("vn")),
                             op("divide", op("multiply", get("premium"), op("subtract", v("1"), name("vn"))), name("i"))),
                          v("1", "IDR"), name("nearest")]})))

MODEL = {
    "module": "insurer/policy", "version": "v1",
    "forms": {"module": "1", "concept": "1", "property": "1", "applies_to": "1", "computed": "1",
              "constraint": "1", "example": "1", "formula": "1", "setting": "1", "action_kind": "1"},
    "uses": {"uniti/calc": "v1"},
    "applies_to": {
        "Insured": {"birth_date": {}},
        "Policy": {"insured": {"required": True}, "sum_insured": {"required": True}, "premium": {"required": True},
                   "term_months": {"required": True}, "valuation_rate": {"required": True}, "claim_cap": {"required": True}},
        "Claim": {"policy": {"required": True}, "amount": {"required": True}, "service": {"required": True}},
        "Bill": {"policy": {"required": True}, "amount": {"required": True}, "due": {"required": True}},
        "Payment": {"bill": {"required": True}, "amount": {"required": True}},
    },
    "content": {
        "Insured": {"form": "concept", "label": {"en": "Insured person"}},
        "Policy": {"form": "concept", "label": {"en": "Policy"}},
        "Claim": {"form": "concept", "label": {"en": "Claim"}},
        "Bill": {"form": "concept", "label": {"en": "Premium bill"}},
        "Payment": {"form": "concept", "label": {"en": "Payment"}},
        "birth_date": prop({"type": "date"}, "Date of birth", personal=True),
        "insured": ref("Insured", "Insured person"),
        "sum_insured": prop(MONEY, "Sum insured"),
        "premium": prop(MONEY, "Monthly premium"),
        "term_months": prop(NUMBER, "Term in months"),
        "valuation_rate": prop(NUMBER, "Monthly rate of the valuation", setting=True,
                               definition={"en": "A setting per policy: the rate its reserve is discounted at."}),
        "claim_cap": prop(MONEY, "Cap on claims", setting=True,
                          definition={"en": "A setting per policy: the total its claims may reach."}),
        "policy": ref("Policy", "Policy"),
        "bill": ref("Bill", "Bill"),
        "amount": prop(MONEY, "Amount"),
        "service": prop({"type": "date"}, "Date of the service"),
        "due": prop({"type": "date"}, "Due date"),
        "claimed": {"form": "computed", "concept": "Policy", "result": MONEY, "open": False,
                    "label": {"en": "Claimed so far"},
                    # + 0 IDR: a sum over no claims is a zero without a unit (06 §2.8)
                    # fault 3: the zero of the sum left without its unit (06 §2.8)
                    "formula": call("sum", of_this("Claim", "c", "policy"), bind("c", get("amount", name("c"))))
                    if FAULT == 3 else op("add", call("sum", of_this("Claim", "c", "policy"), bind("c", get("amount", name("c")))),
                                          v("0", "IDR"))},
        "paid": {"form": "computed", "concept": "Bill", "result": MONEY, "open": False,
                 "label": {"en": "Paid so far"},
                 "formula": op("add", call("sum", of_this("Payment", "p", "bill"), bind("p", get("amount", name("p")))),
                               v("0", "IDR"))},
        "reserve": {"form": "computed", "concept": "Policy", "result": MONEY, "open": False,
                    "label": {"en": "Reserve"},
                    "definition": {"en": "The valuation: the sum insured discounted over the months left, less the "
                                         "premiums still due, discounted alike, to the rupiah."},
                    "formula": RESERVE},
        "within_cap": {"form": "constraint", "concept": "Policy",
                       "message": {"en": "The claims of a policy stay within its cap."},
                       # fault 1: within the cap read as below it
                       "formula": op("less" if FAULT == 1 else "at_most", get("claimed"), get("claim_cap"))},
        "not_overpaid": {"form": "constraint", "concept": "Bill",
                         "message": {"en": "A bill is not paid beyond its amount."},
                         "formula": op("at_most", get("paid"), get("amount"))},
        # ---------- kinds of action: what the generator calls ----------
        "issue_policy": {"form": "action_kind", "label": {"en": "Issue a policy"},
                         "entities": {"insured": {"concept": "Insured", "is": "existing_or_new"},
                                      "policy": {"concept": "Policy", "is": "new"}},
                         "given": {"birth_date": {"entity": "insured", "property": "birth_date"},
                                   "sum_insured": {"entity": "policy", "property": "sum_insured", "required": True},
                                   "premium": {"entity": "policy", "property": "premium", "required": True},
                                   "term_months": {"entity": "policy", "property": "term_months", "required": True},
                                   "valuation_rate": {"entity": "policy", "property": "valuation_rate", "required": True},
                                   "claim_cap": {"entity": "policy", "property": "claim_cap", "required": True}},
                         "fixed": {"policy": {"insured": {"value": {"entity": "insured"}}}}},
        "bill_premium": {"form": "action_kind", "label": {"en": "Bill a premium"},
                         "entities": {"bill": {"concept": "Bill", "is": "new"},
                                      "policy": {"concept": "Policy", "is": "existing"}},
                         "given": {"amount": {"entity": "bill", "property": "amount", "required": True},
                                   "due": {"entity": "bill", "property": "due", "required": True}},
                         "fixed": {"bill": {"policy": {"value": {"entity": "policy"}}}}},
        "record_payment": {"form": "action_kind", "label": {"en": "Record a payment"},
                           "entities": {"payment": {"concept": "Payment", "is": "new"},
                                        "bill": {"concept": "Bill", "is": "existing"}},
                           "given": {"amount": {"entity": "payment", "property": "amount", "required": True}},
                           "fixed": {"payment": {"bill": {"value": {"entity": "bill"}}}}},
        "record_claim": {"form": "action_kind", "label": {"en": "Record a claim"},
                         "entities": {"claim": {"concept": "Claim", "is": "new"},
                                      "policy": {"concept": "Policy", "is": "existing"}},
                         "given": {"amount": {"entity": "claim", "property": "amount", "required": True},
                                   "service": {"entity": "claim", "property": "service", "required": True}},
                         "fixed": {"claim": {"policy": {"value": {"entity": "policy"}}}}},
        "change_cover": {"form": "action_kind", "label": {"en": "Change the cover"},
                         "entities": {"policy": {"concept": "Policy", "is": "existing"}},
                         "given": {"sum_insured": {"entity": "policy", "property": "sum_insured"},
                                   "premium": {"entity": "policy", "property": "premium"}}},
        "correct_claim": {"form": "action_kind", "label": {"en": "Correct the amount of a claim"},
                          "reason_required": True,
                          "entities": {"claim": {"concept": "Claim", "is": "existing"}},
                          "given": {"amount": {"entity": "claim", "property": "amount", "required": True, "mode": "correct"}}},
        "retract_birth_date": {"form": "action_kind", "label": {"en": "Retract a date of birth"},
                               "definition": {"en": "A date of birth entered by mistake: it was never true, and "
                                                    "nothing takes its place."},
                               "reason_required": True,
                               "entities": {"insured": {"concept": "Insured", "is": "existing"}},
                               "fixed": {"insured": {"birth_date": {"mode": "retract"}}}},
        "correct_payment": {"form": "action_kind", "label": {"en": "Correct the amount of a payment"},
                            "reason_required": True,
                            "entities": {"payment": {"concept": "Payment", "is": "existing"}},
                            "given": {"amount": {"entity": "payment", "property": "amount", "required": True, "mode": "correct"}}},
        # ---------- examples ----------
        "reserve_of_a_new_policy": example(
            "compute", "The reserve of a new policy",
            "12,000,000 insured for 12 months at 1% a month, 500,000 a month, no bill yet: "
            "12,000,000 × 1.01⁻¹² − 500,000 × (1 − 1.01⁻¹²) ÷ 1% = 5,021,851.97, to the rupiah 5,021,852.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")},
            questions=[q("p1", "reserve", "2026-10-06", NOW, money("5021852"))]),
        "reserve_as_bills_are_issued": example(
            "compute", "The reserve falls with every month billed",
            "The same policy, billed on 1 November and 1 December. Valued on 15 October, 12 months are left; "
            "on 15 November, 11: 5,572,070.49, so 5,572,070; on 15 December, 10: 6,127,791.19, to the rupiah 6,127,791.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")
             + bill("b1_", "b1", "2026-11-01") + bill("b2_", "b2", "2026-12-01")},
            questions=[q("p1", "reserve", "2026-10-15", NOW, money("5021852")),
                       q("p1", "reserve", "2026-11-15", NOW, money("5572070")),
                       q("p1", "reserve", "2026-12-15", NOW, money("6127791"))]),
        "reserve_of_a_thirty_year_policy": example(
            "compute", "The reserve of a policy of thirty years",
            "500,000,000 insured for 360 months at 0.4% a month, 300,000 a month: 61,625,332.99, to the rupiah "
            "61,625,333; with two months billed, 358 are left: 62,720,521.66, so 62,720,522. The power of the "
            "discount has 864 digits above the line.",
            {"recorded": START, "rows": policy("n", "500000000", "300000", "360", "0.4", "100000000")
             + bill("b1_", "b1", "2026-11-01", "300000") + bill("b2_", "b2", "2026-12-01", "300000")},
            questions=[q("p1", "reserve", "2026-10-15", NOW, money("61625333")),
                       q("p1", "reserve", "2026-12-15", NOW, money("62720522"))]),
        "claims_counted": example(
            "compute", "The claims of a policy, counted as they come",
            "A claim of 3,000,000 for a service on 2 October and one of 2,000,000 on 5 October. "
            "On 3 October the policy has claimed 3,000,000; on 6 October, 5,000,000.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")
             + claim("c1_", "c1", "2026-10-02", "3000000") + claim("c2_", "c2", "2026-10-05", "2000000")},
            questions=[q("p1", "claimed", "2026-10-03", NOW, money("3000000")),
                       q("p1", "claimed", "2026-10-06", NOW, money("5000000"))]),
        "nothing_claimed_yet": example(
            "compute", "A policy with no claim",
            "No claim yet: the policy has claimed 0 IDR, not an empty value.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")},
            questions=[q("p1", "claimed", "2026-10-06", NOW, money("0"))]),
        "claim_corrected_later": example(
            "compute", "A claim corrected later, read at two times",
            "The first claim was 1,000,000, not 3,000,000; the correction was recorded on 20 October. "
            "As known on 10 October the policy had claimed 5,000,000 by 6 October; as known now, 3,000,000.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")
             + claim("c1_", "c1", "2026-10-02", "3000000", "2026-10-02T10:00:00+07:00")
             + claim("c2_", "c2", "2026-10-05", "2000000", "2026-10-05T10:00:00+07:00")
             + [fact("k1", "c1", "amount", idr("1000000"), "2026-10-02", "2026-10-20T10:00:00+07:00",
                     "correction", "c1_3")]},
            questions=[q("p1", "claimed", "2026-10-06", "2026-10-10T12:00:00+07:00", money("5000000")),
                       q("p1", "claimed", "2026-10-06", NOW, money("3000000"))]),
        "claim_within_cap": example(
            "accept", "A claim within the cap",
            "The cap is 10,000,000 and 5,000,000 is claimed; a claim of 4,000,000 brings it to 9,000,000.",
            {"as_in": "claims_counted", "rows": []},
            action={"recorded": "2026-10-07T10:00:00+07:00", "result": {"accepted": True},
                    "facts": claim("c3_", "c3", "2026-10-07", "4000000")}),
        "claim_up_to_the_cap": example(
            "accept", "A claim that reaches the cap exactly",
            "A claim of 5,000,000 brings the claims of the policy to 10,000,000: the cap itself, still within it.",
            {"as_in": "claims_counted", "rows": []},
            action={"recorded": "2026-10-07T10:00:00+07:00", "result": {"accepted": True},
                    "facts": claim("c3_", "c3", "2026-10-07", "5000000")}),
        "claim_over_cap": example(
            "reject", "A claim over the cap",
            "A claim of 6,000,000 would bring the claims of the policy to 11,000,000, over its cap of 10,000,000.",
            {"as_in": "claims_counted", "rows": []},
            action={"recorded": "2026-10-07T10:00:00+07:00",
                    "result": {"rejected_by": "within_cap", "entity": "p1"},
                    "facts": claim("c3_", "c3", "2026-10-07", "6000000")}),
        "payment_over_bill": example(
            "reject", "A payment beyond the bill",
            "A bill of 500,000 paid 600,000.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")
             + bill("b1_", "b1", "2026-11-01")},
            action={"recorded": "2026-11-02T10:00:00+07:00",
                    "result": {"rejected_by": "not_overpaid", "entity": "b1"},
                    "facts": [a_type("y1", "pay1", "Payment", "2026-11-02"),
                              fact("y2", "pay1", "bill", {"entity": "b1"}, "2026-11-02"),
                              fact("y3", "pay1", "amount", idr("600000"), "2026-11-02")]}),
        "a_claim_recorded": example(
            "call", "A claim recorded through its kind of action",
            "The claim is new; its policy is named; the fixed fact ties the claim to the policy.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")},
            call={"action_kind": "record_claim", "recorded": "2026-10-07T10:00:00+07:00", "actor": "claims_service",
                  "valid": "2026-10-07",
                  "entities": {"claim": [{"id": "c9", "given": {"amount": idr("1000000"), "service": {"date": "2026-10-07"}}}],
                               "policy": [{"id": "p1"}]},
                  "result": {"recorded": [
                      {"entity": "c9", "property": "type", "value": {"concept": "Claim"}},
                      {"entity": "c9", "property": "amount", "value": idr("1000000")},
                      {"entity": "c9", "property": "service", "value": {"date": "2026-10-07"}},
                      {"entity": "c9", "property": "policy", "value": {"entity": "p1"}}]}}),
        "cover_changed_backdated": example(
            "call", "The cover changed from a date already past",
            "On 20 October the sum insured is raised to 15,000,000 from 3 October: the value in force then "
            "is replaced.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")},
            call={"action_kind": "change_cover", "recorded": "2026-10-20T10:00:00+07:00", "actor": "eva",
                  "valid": "2026-10-03",
                  "entities": {"policy": [{"id": "p1", "given": {"sum_insured": idr("15000000")}}]},
                  "result": {"recorded": [{"entity": "p1", "property": "sum_insured", "value": idr("15000000")}]}}),
        "claim_amount_corrected": example(
            "call", "The amount of a claim corrected",
            "The claim of 3,000,000 was 1,000,000 all along.",
            {"as_in": "claims_counted", "rows": []},
            call={"action_kind": "correct_claim", "recorded": "2026-10-20T10:00:00+07:00", "actor": "eva",
                  "valid": "2026-10-02", "reason": "Typing mistake",
                  "entities": {"claim": [{"id": "c1", "given": {"amount": idr("1000000")}}]},
                  "result": {"recorded": [{"entity": "c1", "property": "amount", "value": idr("1000000"), "corrected": True}]}}),
        "claim_corrected_back": example(
            "call", "A wrong correction corrected back",
            "The correction of the first claim to 1,000,000 was itself wrong: 3,000,000 was right all along. "
            "Restoring a value is a correction of the correction (D-76), not a retraction, which would leave "
            "the claim with no amount.",
            {"as_in": "claim_corrected_later", "rows": []},
            call={"action_kind": "correct_claim", "recorded": "2026-10-25T10:00:00+07:00", "actor": "eva",
                  "valid": "2026-10-02", "reason": "The correction was wrong",
                  "entities": {"claim": [{"id": "c1", "given": {"amount": idr("3000000")}}]},
                  "result": {"recorded": [{"entity": "c1", "property": "amount", "value": idr("3000000"), "corrected": True}]}}),
        "birth_date_retracted": example(
            "call", "A date of birth retracted",
            "The date of birth of the insured was entered by mistake; no other is known.",
            {"recorded": START, "rows": policy("n", "12000000", "500000", "12", "1", "10000000")
             + [fact("d1", "i1", "birth_date", {"date": "1980-05-17"}, "2026-10-01")]},
            call={"action_kind": "retract_birth_date", "recorded": "2026-10-20T10:00:00+07:00", "actor": "eva",
                  "valid": "2026-10-01", "reason": "Entered by mistake",
                  "entities": {"insured": [{"id": "i1"}]},
                  "result": {"recorded": [{"entity": "i1", "property": "birth_date", "retracted": True}]}}),
    },
}


def one_question_each(content: dict) -> dict:
    """The reference reads one question per compute example: an example with
    several becomes one per question, the later ones with the facts of the
    first."""
    out = {}
    for name, c in content.items():
        if c["form"] == "example" and c["kind"] == "compute" and len(c["questions"]) > 1:
            for k, question in enumerate(c["questions"], 1):
                one = dict(c, questions=[question])
                if k > 1:
                    one["title"] = f"{c['title']}, question {k}"
                    one["facts"] = {"as_in": name, "rows": []}
                out[name if k == 1 else f"{name}_{k}"] = one
        else:
            out[name] = c
    return out


def calls_written_out(content: dict) -> dict:
    """The stand-in of step 2 reads the starting facts of a call from its own
    rows only: a call's "facts as in" is written out."""
    def rows(c):
        f = c["facts"]
        return (rows(content[f["as_in"]]) if "as_in" in f else []) + f["rows"]
    out = {}
    for name, c in content.items():
        if c["form"] == "example" and c["kind"] == "call" and "as_in" in c["facts"]:
            c = dict(c, facts={"recorded": START, "rows": rows(c)})
        out[name] = c
    return out


def main() -> int:
    MODEL["content"] = one_question_each(calls_written_out(MODEL["content"]))
    out = HERE / "insurer.policy@v1.json"
    out.write_bytes((json.dumps(MODEL, ensure_ascii=False, indent=1) + "\n").encode("utf-8"))
    n = sum(1 for c in MODEL["content"].values() if c["form"] == "example")
    print(f"1 document, {n} examples")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
