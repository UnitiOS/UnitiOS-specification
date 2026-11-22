"""Reads of a filled store, timed (step 5, stage 5.4).

`make` chooses the questions from the file of actions, from a fixed seed, in
the shares of the reference loads: **light** — one item, now — 85 in 100;
**medium** — one item at a past time, as known at a past closing — 15 in 100.
Items: policies (claimed, reserve, premium), bills (paid, amount), the insured
(date of birth). A history of one item is not asked: `core ask` answers one
question at a time and place. Writes questions to OUT.

`sum` reads the answers of `core ask` (one per line, with the time it took,
`us`) and states the shares per class, as the timer of stage 5.1 does; with
--sheet, one line per class is added to the sheet of results.

    python -I -X utf8 tool/reads.py make <actions.jsonl> <out.jsonl> [--n 10000] [--seed 7]
    python -I -X utf8 tool/reads.py sum <questions.jsonl> <answers.jsonl> <run> [--sheet results/sheet.jsonl] [--memory "2.5 GB"]
"""

import importlib.util
import json
import random
import sys
import time
from pathlib import Path

# the memory limit of the container measured (stage 5.5: a tenth of the data)
MEMORY = sys.argv[sys.argv.index("--memory") + 1] if "--memory" in sys.argv else "16.0 GB"

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("rung2", HERE / "rung2.py")
R2 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(R2)


def make(path: Path, out: Path, n: int, seed: int) -> None:
    rng = random.Random(seed)
    pol, claim_policy, bill_policy, pay_bill, _, _, _, _, _, group_claims, bill_valid = R2.first_pass(path)
    policies = sorted(pol)
    bills = sorted(bill_policy)
    now = R2.END.isoformat()
    qs = []
    for k in range(n):
        light = rng.random() < 0.85
        what = rng.random()
        if what < 0.5:
            p = rng.choice(policies)
            prop = rng.choice(["claimed", "reserve", "premium"])
            entity, start = p, R2.day(pol[p]["valid"])
        elif what < 0.85:
            b = rng.choice(bills)
            prop = rng.choice(["paid", "amount"])
            entity, start = b, R2.day(bill_valid[b])
        else:
            p = rng.choice(policies)
            prop, entity, start = "birth_date", pol[p]["insured"], R2.day(pol[p]["valid"])
        if light:
            T, R = now, R2.LATEST
        else:
            T = R2.a_day(rng, start, R2.END)
            R = f"{R2.a_day(rng, max(R2.day(T), R2.dt.date(2024, 1, 2)), R2.END)}T12:00:00+07:00"
        qs.append({"id": f"r{k + 1:05d}", "entity": entity, "property": prop, "T": T, "R": R,
                   "class": "light" if light else "medium", "group": entity in group_claims})
    with out.open("w", encoding="utf-8", newline="\n") as f:
        for q in qs:
            f.write(json.dumps(q) + "\n")
    print(f"{len(qs)} questions: {sum(q['class'] == 'light' for q in qs)} light, {sum(q['class'] == 'medium' for q in qs)} medium")


def total(questions: Path, answers: Path, run: str, sheet: str | None) -> None:
    qs = {}
    for line in questions.open(encoding="utf-8"):
        q = json.loads(line)
        qs[q["id"]] = q
    classes: dict[str, list[int]] = {}
    bad = 0
    for line in answers.open(encoding="utf-8"):
        a = json.loads(line)
        q = qs[a["id"]]
        us = int(a["us"]) if not isinstance(a["us"], dict) else int(a["us"]["number"])
        if "value" not in a:
            bad += 1
        for name in [q["class"], f"{q['class']} {q['property']}"] + (["on a group policy"] if q.get("group") else []):
            classes.setdefault(name, []).append(us)
    lines = []
    from latency import summary   # noqa: E402  (the same shares)
    for name in sorted(classes):
        s = summary(classes[name])
        print(f"{name:24} n {s['n']:>6}  p50 {s['p50_ms']:8.3f} ms  p99 {s['p99_ms']:8.3f} ms  max {s['max_ms']:9.3f} ms")
        lines.append({"at_unix": int(time.time()), "limits": {"cores": 4.0, "memory": MEMORY}, "measure": f"a read: {name}",
                      "run": run, "sqlite": "3.54.1", "summary": s})
    print(f"answers without a value: {bad}")
    if sheet:
        with open(sheet, "a", encoding="utf-8", newline="\n") as f:
            for d in lines:
                f.write(json.dumps(d, sort_keys=True, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    a = sys.argv
    opt = lambda k, d: a[a.index(k) + 1] if k in a else d
    if a[1] == "make":
        make(Path(a[2]), Path(a[3]), int(opt("--n", "10000")), int(opt("--seed", "7")))
    else:
        total(Path(a[2]), Path(a[3]), a[4], opt("--sheet", None))
