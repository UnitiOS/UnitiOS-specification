"""A small slice of the insurer's actions with the hard cases (step 5, stage 5.3).

Every action of a few policies, chosen from those with a correction, a change of
cover or a retraction, with everything bound to them (their insured, claims,
bills, payments): enough for the faults planted in stage 5.3 to show in a few
minutes. The first actions of the full file hold no correction.

    python -I -X utf8 tool/slice.py <actions.jsonl> <slice.jsonl> [--per-kind N] [--seed S]
"""

import json
import random
import sys

KINDS = ["correct_claim", "correct_payment", "change_cover", "retract_birth_date"]


def ids(call: dict) -> set[str]:
    return {e["id"] for group in call["entities"].values() for e in group}


def main() -> None:
    src, out = sys.argv[1], sys.argv[2]
    per_kind = int(sys.argv[sys.argv.index("--per-kind") + 1]) if "--per-kind" in sys.argv else 40
    seed = int(sys.argv[sys.argv.index("--seed") + 1]) if "--seed" in sys.argv else 5
    rng = random.Random(seed)
    lines: dict[str, list[int]] = {k: [] for k in KINDS}
    with open(src, encoding="utf-8") as f:
        for n, line in enumerate(f):
            k = line[line.index('"action_kind":"') + 15 :].split('"', 1)[0]
            if k in lines:
                lines[k].append(n)
    chosen: set[int] = set()
    for k in KINDS:
        chosen |= set(rng.sample(lines[k], min(per_kind, len(lines[k]))))
    reach: set[str] = set()
    with open(src, encoding="utf-8") as f:
        for n, line in enumerate(f):
            if n in chosen:
                reach |= ids(json.loads(line)["call"])
    # everything bound to them, until nothing more is reached
    while True:
        before = len(reach)
        with open(src, encoding="utf-8") as f:
            for line in f:
                x = ids(json.loads(line)["call"])
                if x & reach:
                    reach |= x
        print(f"{len(reach)} entities reached", file=sys.stderr)
        if len(reach) == before:
            break
    kept = 0
    with open(src, encoding="utf-8") as f, open(out, "w", encoding="utf-8", newline="\n") as o:
        for line in f:
            if ids(json.loads(line)["call"]) & reach:
                o.write(line)
                kept += 1
    print(f"{kept} actions of {len(chosen)} chosen hard ones", file=sys.stderr)


if __name__ == "__main__":
    main()
