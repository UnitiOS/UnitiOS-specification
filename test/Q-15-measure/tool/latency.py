"""The time of writing, from a filling's times.tsv (step 5, stage 5.4).

One line per action: line, kind, the whole time, and its parts — the gate's
check, the kept values (a timeline built, an action's difference, applied),
the group written, of it the cards — in microseconds. The shares are those of
the timer of stage 5.1 (shared/bench): "99 of 100 under what" is the 99th
sample of 100 in order. Each class of action — all, per kind, the hard cases
the generator marks — is one line of the sheet of results.

    python -I -X utf8 tool/latency.py <times.tsv> <actions.jsonl> <from-line> <to-line> <run> [--sheet results/sheet.jsonl] [--memory "2.5 GB"]
"""

import json
import sys
import time

# the memory limit of the container measured (stage 5.5: a tenth of the data)
MEMORY = sys.argv[sys.argv.index("--memory") + 1] if "--memory" in sys.argv else "16.0 GB"

PARTS = ["check", "kept_build", "kept_difference", "kept_apply", "write", "cards"]


def share(s: list[int], num: int, den: int) -> int:
    if not s:
        return 0
    k = max(1, -(-len(s) * num // den))
    return s[min(k, len(s)) - 1]


def summary(us: list[int]) -> dict:
    s = sorted(us)
    ms = lambda x: x / 1000
    return {"n": len(s), "p50_ms": ms(share(s, 50, 100)), "p99_ms": ms(share(s, 99, 100)), "p999_ms": ms(share(s, 999, 1000)),
            "p9999_ms": ms(share(s, 9999, 10000)), "max_ms": ms(s[-1]) if s else 0, "mean_ms": ms(sum(s) / len(s)) if s else 0}


def main() -> None:
    times, actions, lo, hi, run = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
    sheet = sys.argv[sys.argv.index("--sheet") + 1] if "--sheet" in sys.argv else None
    hard: dict[int, list[str]] = {}
    with open(actions, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if n < lo:
                continue
            if n > hi:
                break
            if '"hard"' in line:
                hard[n] = json.loads(line).get("hard", [])
    rows: dict[int, list] = {}
    with open(times, encoding="utf-8") as f:
        for line in f:
            x = line.rstrip("\n").split("\t")
            n = int(x[0])
            if lo <= n <= hi:
                rows[n] = [x[1]] + [int(v) for v in x[2:]]   # a line written twice keeps the last
    classes: dict[str, list[int]] = {"all": []}
    parts = [0] * len(PARTS)
    total = 0
    for n, r in sorted(rows.items()):
        kind, us = r[0], r[1]
        classes["all"].append(us)
        classes.setdefault("kind " + kind, []).append(us)
        for h in sorted(set(t for t in hard.get(n, []) if not t.startswith("backdated_"))):
            classes.setdefault("hard " + h, []).append(us)
        total += us
        for i, v in enumerate(r[2:2 + len(PARTS)]):
            parts[i] += v
    out = []
    for name, us in classes.items():
        s = summary(us)
        out.append({"at_unix": int(time.time()), "limits": {"cores": 4.0, "memory": MEMORY}, "measure": f"writing one action: {name}",
                    "run": run, "sqlite": "3.54.1", "summary": s})
        print(f"{name:32} n {s['n']:>8}  p50 {s['p50_ms']:8.2f} ms  p99 {s['p99_ms']:8.2f} ms  p99.9 {s['p999_ms']:8.2f} ms  max {s['max_ms']:9.2f} ms")
    shares = {p: round(100 * v / total, 1) for p, v in zip(PARTS, parts)} if total else {}
    rate = len(rows) / (total / 1e6) if total else 0
    print(f"the parts of the time, % of all: {shares}; {rate:.0f} actions a second, one after another")
    out.append({"at_unix": int(time.time()), "limits": {"cores": 4.0, "memory": MEMORY}, "measure": "writing: the parts of the time, %",
                "run": run, "sqlite": "3.54.1", "parts": shares, "actions_a_second": round(rate)})
    if sheet:
        with open(sheet, "a", encoding="utf-8", newline="\n") as f:
            for d in out:
                f.write(json.dumps(d, sort_keys=True, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
