"""Actions the write gate must refuse, each reachable only through one path of
the incremental gate (step 5, stage 5.3).

The generated data never breaks a rule on purpose except an overpaid payment,
and its kept values let a rule read its own entity: a fault in another path of
the gate leaves its answers as they are. Each trap here breaks the cap of a
policy or the amount of a bill in a way only one path finds — a later valid
time, a correction of a member, a member added. Run once with the kept values
and once without (CORE_NO_KEPT), since without them other paths do the work.
A line marked "expect": "refused" must be refused; every other line accepted.

    python -I -X utf8 tool/traps.py data/traps.jsonl
"""

import json
import sys

IDR = {"IDR": "1"}
lines: list[dict] = []
minute = 0


def money(n: int) -> dict:
    return {"number": str(n), "unit": IDR}


def call(kind: str, valid: str, entities: dict, actor: str = "staff", refused: bool = False, **more) -> None:
    global minute
    minute += 1
    c = {"action_kind": kind, "recorded": f"2024-02-01T{10 + minute // 60:02d}:{minute % 60:02d}:00+07:00", "actor": actor,
         "valid": valid, "entities": entities, **more}
    d = {"seq": str(len(lines) + 1), "call": c}
    if refused:
        d["expect"] = "refused"
    lines.append(d)


def policy(p: str, i: str, valid: str, cap: int) -> None:
    call("issue_policy", valid, {
        "insured": [{"id": i, "new": True, "given": {"birth_date": {"date": "1980-01-01"}}}],
        "policy": [{"id": p, "given": {"sum_insured": money(cap), "premium": money(100000), "term_months": {"number": "240"},
                                        "valuation_rate": {"percent": "0.4"}, "claim_cap": money(cap)}}]})


def claim(c: str, p: str, day: str, amount: int, refused: bool = False) -> None:
    call("record_claim", day, {"claim": [{"id": c, "given": {"amount": money(amount), "service": {"date": day}}}], "policy": [{"id": p}]},
         actor="claims", refused=refused)


def correct_claim(c: str, day: str, amount: int, refused: bool = False) -> None:
    call("correct_claim", day, {"claim": [{"id": c, "given": {"amount": money(amount)}}]}, actor="claims", refused=refused,
         reason="Corrected on review")


def bill(b: str, p: str, day: str, amount: int) -> None:
    call("bill_premium", day, {"bill": [{"id": b, "given": {"amount": money(amount), "due": {"date": day}}}], "policy": [{"id": p}]})


def payment(y: str, b: str, day: str, amount: int, refused: bool = False) -> None:
    call("record_payment", day, {"payment": [{"id": y, "given": {"amount": money(amount)}}], "bill": [{"id": b}]}, actor="payments",
         refused=refused)


def correct_payment(y: str, day: str, amount: int, refused: bool = False) -> None:
    call("correct_payment", day, {"payment": [{"id": y, "given": {"amount": money(amount)}}]}, actor="payments", refused=refused,
         reason="Corrected against the bank statement")


# A. a member added that breaks the cap at once: who refers to whom
policy("pt1", "it1", "2020-01-01", 10_000_000)
claim("ct1", "pt1", "2021-01-01", 6_000_000)
claim("ct2", "pt1", "2021-02-01", 5_000_000, refused=True)
claim("ct3", "pt1", "2021-02-01", 4_000_000)

# B. a member added before others, breaking the cap only at a later valid time
policy("pt2", "it2", "2020-01-01", 10_000_000)
claim("ct4", "pt2", "2022-06-01", 6_000_000)
claim("ct5", "pt2", "2022-01-01", 5_000_000, refused=True)
claim("ct6", "pt2", "2022-01-01", 4_000_000)

# C. a member corrected, breaking the cap only at a later valid time
policy("pt3", "it3", "2020-01-01", 10_000_000)
claim("ct7", "pt3", "2021-01-01", 4_000_000)
claim("ct8", "pt3", "2021-06-01", 4_000_000)
correct_claim("ct7", "2021-01-01", 7_000_000, refused=True)
correct_claim("ct7", "2021-01-01", 6_000_000)

# D. a member corrected, breaking the amount of a bill at once
policy("pt4", "it4", "2020-01-01", 10_000_000)
bill("bt1", "pt4", "2021-01-01", 1_000_000)
payment("yt1", "bt1", "2021-01-02", 600_000)
payment("yt2", "bt1", "2021-01-03", 400_000)
correct_payment("yt1", "2021-01-02", 700_000, refused=True)
correct_payment("yt1", "2021-01-02", 500_000)

# E. a member added before another, breaking the amount of a bill only later
policy("pt5", "it5", "2020-01-01", 10_000_000)
bill("bt2", "pt5", "2021-01-01", 1_000_000)
payment("yt3", "bt2", "2021-03-01", 700_000)
payment("yt4", "bt2", "2021-02-01", 400_000, refused=True)
payment("yt5", "bt2", "2021-02-01", 300_000)

with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as f:
    for d in lines:
        f.write(json.dumps(d, ensure_ascii=False, separators=(",", ":")) + "\n")
print(f"{len(lines)} actions, {sum(1 for d in lines if 'expect' in d)} to be refused")
