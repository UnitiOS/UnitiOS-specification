"""Stage 5.3, rung 2 of the judge: the reference calculator on about 1,000
questions of the synthetic data, half of them hard cases.

    python -I -X utf8 tool/rung2.py make    [FILE]   # questions and the reference's facts
    python -I -X utf8 tool/rung2.py compare DIR      # the core's answers and rejections against the reference

`make` reads the file of actions (by default data/insurer-6.5m.jsonl) and
chooses the questions from a fixed seed: claimed and reserve of policies,
paid of bills, a date of birth — at a valid time T, as known at R. For each,
the calls that touch what the question reads are turned into facts by the
stand-in of step 2 (`system_forms.expand`, "From a call to facts"), not by
the core: so the reference judges the whole path — the call turned into
facts, the gate, storage, the evaluator. The calls the gate must refuse are
left out, as predicted from the file alone: a payment above its bill
(`not_overpaid`). Facts valid after T or recorded after R cannot change an
answer at T as known at R, and are left out before the calls are turned
into facts (a correction takes its target's valid time).

Writes rung2/cases/ (the model with one compute example per question, and
the content library), rung2/questions.jsonl (for `core ask`) and
rung2/rejected.json (the actions the gate must refuse). The reference is
then run by `../Q-15-core/tool/answers.py` with Q15_ROOT=rung2 (README).

`compare` sets the core's answers (DIR/answers.jsonl) against the
reference's, byte for byte, and the core's refusals (DIR/rejected.jsonl of
the filling) against those predicted. Exit 0 only if all are the same.
"""

from __future__ import annotations

import datetime as dt
import json
import random
import shutil
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEST = ROOT.parent
OUT = ROOT / "rung2"
sys.path.insert(0, str(TEST / "Q-15-module-format" / "tool"))

import system_forms as SF   # noqa: E402

LATEST = "2030-01-01T00:00:00+07:00"
END = dt.date(2025, 5, 1)


def day(text: str) -> dt.date:
    return dt.date.fromisoformat(text[:10])


def before(recorded: str, minutes: int = 1) -> str:
    x = dt.datetime.fromisoformat(recorded) - dt.timedelta(minutes=minutes)
    return x.isoformat()


def ids(call: dict, role: str) -> list[str]:
    return [e["id"] for e in call["entities"].get(role, [])]


def amount(e: dict) -> int:
    return int(e["given"]["amount"]["number"])


def first_pass(path: Path):
    """What the questions are chosen from."""
    pol: dict[str, dict] = {}
    claim_policy: dict[str, str] = {}
    bill_policy: dict[str, str] = {}
    bill_amount: dict[str, int] = {}
    bill_valid: dict[str, str] = {}
    pay_bill: dict[str, str] = {}
    rejected: list[int] = []
    corrections, pay_corrections, covers, retractions = [], [], [], []
    group_claims: dict[str, list] = defaultdict(list)
    with path.open(encoding="utf-8") as f:
        for line in f:
            d = json.loads(line)
            c, seq, hard = d["call"], int(d["seq"]), d.get("hard", [])
            k = c["action_kind"]
            if k == "issue_policy":
                p = ids(c, "policy")[0]
                pol[p] = {"valid": c["valid"], "insured": ids(c, "insured")[0], "group": False, "long": False, "claims": 0, "bills": 0}
            elif k == "record_claim":
                cl, p = ids(c, "claim")[0], ids(c, "policy")[0]
                claim_policy[cl] = p
                pol[p]["claims"] += 1
                if "hot" in hard:
                    pol[p]["group"] = True
                    group_claims[p].append(c["valid"])
            elif k == "bill_premium":
                b, p = ids(c, "bill")[0], ids(c, "policy")[0]
                bill_policy[b], bill_amount[b] = p, amount(c["entities"]["bill"][0])
                bill_valid[b] = c["valid"]
                pol[p]["bills"] += 1
            elif k == "record_payment":
                y, b = ids(c, "payment")[0], ids(c, "bill")[0]
                if amount(c["entities"]["payment"][0]) > bill_amount[b]:
                    rejected.append(seq)          # not_overpaid refuses it
                else:
                    pay_bill[y] = b
            elif k == "correct_claim":
                corrections.append((seq, ids(c, "claim")[0], c["valid"], c["recorded"], hard))
            elif k == "correct_payment":
                pay_corrections.append((seq, ids(c, "payment")[0], c["valid"], c["recorded"], hard))
            elif k == "change_cover":
                covers.append((seq, ids(c, "policy")[0], c["valid"], c["recorded"], hard))
            elif k == "retract_birth_date":
                retractions.append((seq, ids(c, "insured")[0], c["valid"], c["recorded"], hard))
            if "long_history" in hard:
                for p in ids(c, "policy"):
                    pol[p]["long"] = True
    return pol, claim_policy, bill_policy, pay_bill, rejected, corrections, pay_corrections, covers, retractions, group_claims, bill_valid


def a_day(rng: random.Random, start: dt.date, end: dt.date) -> str:
    span = max(0, (end - start).days)
    return (start + dt.timedelta(days=rng.randint(0, span))).isoformat()


def choose(info, rng: random.Random) -> list[dict]:
    pol, claim_policy, bill_policy, pay_bill, _, corrections, pay_corrections, covers, retractions, group_claims, bill_valid = info
    qs: list[dict] = []

    def q(entity, prop, T, R, hard, root, kind):
        qs.append({"id": f"q{len(qs) + 1:04d}", "entity": entity, "property": prop, "T": T, "R": R,
                   "hard": hard, "root": root, "kind": kind})

    plain = [p for p, x in pol.items() if not x["group"]]
    with_claims = [p for p in plain if pol[p]["claims"] > 0]
    bills = list(bill_policy)
    # ordinary: 500
    for p in rng.sample(with_claims, 200):
        q(p, "claimed", a_day(rng, day(pol[p]["valid"]), END), LATEST, [], p, "claimed")
    for b in rng.sample(bills, 150):
        q(b, "paid", a_day(rng, day(bill_valid[b]), END), LATEST, [], b, "paid")
    for p in rng.sample(plain, 150):
        q(p, "reserve", a_day(rng, day(pol[p]["valid"]), END), LATEST, [], p, "reserve")
    # hard: 500
    back = [x for x in corrections if "backdated" in x[4] and "correction_of_correction" not in x[4] and "hot" not in x[4]]
    for seq, cl, valid, rec, hard in rng.sample(back, 75):
        p = claim_policy[cl]
        T = a_day(rng, day(valid), min(END, day(valid) + dt.timedelta(days=30)))
        q(p, "claimed", T, before(rec), hard, p, "claimed")
        q(p, "claimed", T, LATEST, hard, p, "claimed")
    cc = [x for x in corrections if "correction_of_correction" in x[4] and "hot" not in x[4]]
    for seq, cl, valid, rec, hard in rng.sample(cc, 25):
        p = claim_policy[cl]
        q(p, "claimed", valid, before(rec), hard, p, "claimed")
        q(p, "claimed", valid, LATEST, hard, p, "claimed")
    pb = [x for x in pay_corrections if "backdated" in x[4]]
    for seq, y, valid, rec, hard in rng.sample(pb, 25):
        b = pay_bill[y]
        q(b, "paid", valid, before(rec), hard, b, "paid")
        q(b, "paid", valid, LATEST, hard, b, "paid")
    long = [p for p in plain if pol[p]["long"]]
    for p in rng.sample(long, 70):
        q(p, "reserve", a_day(rng, day(pol[p]["valid"]), END), LATEST, ["long_history"], p, "reserve")
    for p in rng.sample(long, 30):
        q(p, "reserve", a_day(rng, day(pol[p]["valid"]), END), f"{a_day(rng, dt.date(2024, 1, 2), END)}T12:00:00+07:00",
          ["long_history", "past_R"], p, "reserve")
    groups = sorted(group_claims)
    for k in range(40):
        p = groups[k % len(groups)]
        dates = sorted(group_claims[p])
        T = dates[min(len(dates) - 1, rng.randint(50, 1500))]
        R = LATEST if k % 2 == 0 else f"{a_day(rng, dt.date(2024, 1, 2), END)}T12:00:00+07:00"
        q(p, "claimed", T, R, ["hot"] + ([] if k % 2 == 0 else ["past_R"]), p, "claimed")
    for seq, i, valid, rec, hard in rng.sample(retractions, 25):
        T = a_day(rng, day(valid), END)
        q(i, "birth_date", T, before(rec), hard, i, "birth_date")
        q(i, "birth_date", T, LATEST, hard, i, "birth_date")
    bc = [x for x in covers if "backdated" in x[4]] or covers
    for seq, p, valid, rec, hard in rng.sample(bc, 30):
        T = a_day(rng, day(valid), min(END, day(valid) + dt.timedelta(days=60)))
        q(p, "reserve", T, before(rec), hard + ["change_cover"], p, "reserve")
        q(p, "reserve", T, LATEST, hard + ["change_cover"], p, "reserve")
    return qs


def relevant(c: dict, kind: str, root: str, info) -> bool:
    """Whether the call touches what the question reads."""
    _, claim_policy, bill_policy, pay_bill = info[:4]
    k = c["action_kind"]
    if kind in ("claimed", "reserve"):
        if k in ("issue_policy", "change_cover"):
            return root in ids(c, "policy")
        if kind == "claimed" and k == "record_claim":
            return root in ids(c, "policy")
        if kind == "claimed" and k == "correct_claim":
            return claim_policy.get(ids(c, "claim")[0]) == root
        if kind == "reserve" and k == "bill_premium":
            return root in ids(c, "policy")
        return False
    if kind == "paid":
        if k == "bill_premium":
            return root in ids(c, "bill")
        if k == "record_payment":
            return root in ids(c, "bill")
        if k == "correct_payment":
            return pay_bill.get(ids(c, "payment")[0]) == root
        return False
    if kind == "birth_date":
        return (k == "issue_policy" or k == "retract_birth_date") and root in ids(c, "insured")
    return False


def make(path: Path) -> int:
    doc = json.loads((TEST / "shared" / "insurer" / "insurer.policy@v1.json").read_text(encoding="utf-8"))
    info = first_pass(path)
    rng = random.Random(5)
    qs = choose(info, rng)
    rejected = set(info[4])
    roots = defaultdict(list)
    for x in qs:
        roots[(x["kind"], x["root"])].append(x)
    calls: dict[tuple, list] = defaultdict(list)
    with path.open(encoding="utf-8") as f:
        for line in f:
            d = json.loads(line)
            seq = int(d["seq"])
            if seq in rejected:
                continue
            c = d["call"]
            for e in [e["id"] for v in c["entities"].values() for e in v]:
                for kind in ("claimed", "reserve", "paid", "birth_date"):
                    for key in [(kind, e)] + ([(kind, info[1].get(e))] if e[0] == "c" else []) \
                            + ([(kind, info[3].get(e))] if e[0] == "y" else []):
                        if key in roots and relevant(c, kind, key[1], info) and (not calls[key] or calls[key][-1][0] != seq):
                            calls[key].append((seq, c))
    examples = {}
    for x in qs:
        state = SF.State(doc, {"facts": {"rows": []}, "zone": "+07:00"})
        T, R = x["T"], dt.datetime.fromisoformat(x["R"])
        for seq, c in calls[(x["kind"], x["root"])]:
            if day(c["valid"]) > day(T) or dt.datetime.fromisoformat(c["recorded"]) > R:
                continue
            kind = doc["content"][c["action_kind"]]
            _, stored, wrong = SF.expand(kind, c, state)
            if wrong:
                print(f"{x['id']}: action {seq} does not fit: {wrong}")
                return 1
            for fct in stored:
                fct["recorded"] = c["recorded"]
                state.rows.append(fct)
                state.by_label[fct["label"]] = fct
        rows = [r for r in state.rows if day(r["valid"]) <= day(T)]
        examples[x["id"]] = {
            "form": "example", "kind": "compute", "title": f"Rung 2, {x['id']}",
            "explanation": f"{x['property']} of {x['entity']} at {T} as known at {x['R']}; hard: {', '.join(x['hard']) or 'none'}.",
            "domain": "insurance", "zone": "+07:00",
            "facts": {"recorded": x["R"], "rows": rows},
            "questions": [{"entity": x["entity"], "property": x["property"], "T": T, "R": x["R"],
                           "result": {"value": {"op": "value", "value": {"number": "0"}}}}]}
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "cases" / "93-insurer").mkdir(parents=True)
    with_questions = dict(doc, content=dict(doc["content"], **examples))
    (OUT / "cases" / "93-insurer" / "insurer.policy@v1.json").write_text(
        json.dumps(with_questions, ensure_ascii=False, indent=1), encoding="utf-8")
    for d in sorted((TEST / "Q-15-module-format" / "out").iterdir()):
        if d.is_dir() and not d.name[0].isdigit():
            shutil.copytree(d, OUT / "cases" / d.name)
    with (OUT / "questions.jsonl").open("w", encoding="utf-8") as f:
        for x in qs:
            f.write(json.dumps({k: x[k] for k in ("id", "entity", "property", "T", "R", "hard")}) + "\n")
    (OUT / "rejected.json").write_text(json.dumps(sorted(rejected)), encoding="utf-8")
    hard = sum(1 for x in qs if x["hard"])
    rows = sum(len(e["facts"]["rows"]) for e in examples.values())
    print(f"{len(qs)} questions, {hard} of hard cases; {rows} facts for the reference; {len(rejected)} actions the gate must refuse")
    return 0


def compare(where: Path) -> int:
    ref = {}
    for line in (OUT / "answers" / "reference.jsonl").read_text(encoding="utf-8").splitlines():
        d = json.loads(line)
        if d.get("example", "").startswith("q") and d["example"][1:].isdigit():
            ref[d["example"]] = d
    qs = {json.loads(x)["id"]: json.loads(x) for x in (OUT / "questions.jsonl").read_text(encoding="utf-8").splitlines()}
    core = {json.loads(x)["id"]: json.loads(x) for x in (where / "answers.jsonl").read_text(encoding="utf-8").splitlines() if x}
    differ, kinds = [], defaultdict(int)
    for k, x in qs.items():
        r = ref.get(k)
        if r is None or r.get("status") != "ran":
            differ.append((k, "the reference did not answer", r))
            continue
        a = dict(r["answers"][0])
        a.pop("as_expected", None)
        c = {key: v for key, v in core.get(k, {}).items() if key not in ("id", "us")}
        if c != a:
            differ.append((k, x, a, c))
        kinds["hard" if x["hard"] else "ordinary"] += 1
    print(f"answers: {len(qs)} questions ({kinds['hard']} hard, {kinds['ordinary']} ordinary); {len(differ)} differ")
    for d in differ[:20]:
        print("  ", json.dumps(d, ensure_ascii=False)[:500])
    predicted = set(json.loads((OUT / "rejected.json").read_text(encoding="utf-8")))
    refused = set()
    for line in (where / "rejected.jsonl").read_text(encoding="utf-8").splitlines():
        if line:
            refused.add(int(json.loads(line)["seq"]))
    print(f"refusals: {len(predicted)} predicted, {len(refused)} by the core; "
          f"{len(predicted - refused)} not refused, {len(refused - predicted)} refused and not predicted")
    for s in sorted(predicted ^ refused)[:10]:
        print("   action", s)
    ok = not differ and predicted == refused
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


def refusals(actions: Path, where: Path) -> int:
    """The core's refusals over any file of actions, against those predicted
    from the file alone; by line number, as the core logs them."""
    bill_amount: dict[str, int] = {}
    predicted = set()
    with actions.open(encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            d = json.loads(line)
            c = d["call"]
            if d.get("expect") == "refused":      # a trap (tool/traps.py)
                predicted.add(n)
            elif c["action_kind"] == "bill_premium":
                bill_amount[ids(c, "bill")[0]] = amount(c["entities"]["bill"][0])
            elif c["action_kind"] == "record_payment":
                if amount(c["entities"]["payment"][0]) > bill_amount[ids(c, "bill")[0]]:
                    predicted.add(n)
    refused = set()
    for line in (where / "rejected.jsonl").read_text(encoding="utf-8").splitlines():
        if line:
            refused.add(int(json.loads(line)["seq"]))
    print(f"refusals: {len(predicted)} predicted, {len(refused)} by the core; "
          f"{len(predicted - refused)} not refused, {len(refused - predicted)} refused and not predicted")
    for s in sorted(predicted ^ refused)[:10]:
        print("   line", s)
    print("PASS" if predicted == refused else "FAIL")
    return 0 if predicted == refused else 1


if __name__ == "__main__":
    if sys.argv[1] == "refusals":
        raise SystemExit(refusals(Path(sys.argv[2]), Path(sys.argv[3])))
    if sys.argv[1] == "make":
        raise SystemExit(make(Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "data" / "insurer-6.5m.jsonl"))
    raise SystemExit(compare(Path(sys.argv[2])))
