"""The judge of the generator (stage 5.2): reads a file of actions and checks
that it is what the bench asks, before any core runs it.

    python -I -X utf8 shared/insurer/check.py FILE

1. **Every call fits the model.** Its kind of action exists; every entity
   and part it gives is one the kind declares, and every required part is
   given; a new entity is not seen before, an existing one was created
   earlier, of the right concept, and is not used before its valid time; a
   correction takes the valid time of its target; a retraction finds a value
   to retract. The order of the file: numbers in sequence, recorded times
   never going back.
2. **The mix follows the knobs** (D-128, §6), over the live part: bills,
   payments, and claims each 25 – 40%; backdated corrections 1.5 – 2.5%, of
   them 70%, 25%, 5% by band within 5 points; hot claims at least 15% of
   claims; long histories, corrections of corrections, and retractions
   present.

Exit 0 only if both hold. A fault planted in the generator (GEN_FAULT=n)
must make it exit 1.
"""

from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent

CONCEPT_OF = {"p": "Policy", "i": "Insured", "b": "Bill", "y": "Payment", "c": "Claim"}


def main() -> int:
    model = json.loads((HERE / "insurer.policy@v1.json").read_text(encoding="utf-8"))
    kinds = {n: c for n, c in model["content"].items() if c["form"] == "action_kind"}
    seen: dict[str, str] = {}                 # entity -> the valid date it was created at
    valid_of: dict[str, str] = {}             # claim or payment -> the valid date of its amount
    born: dict[str, bool] = {}                # insured -> has a date of birth in force
    problems: list[str] = []
    live, hard, n = Counter(), Counter(), 0
    last_recorded, live_n = "", 0

    def bad(seq, text):
        if len(problems) < 30:
            problems.append(f"action {seq}: {text}")
        else:
            problems.append("")

    for line in Path(sys.argv[1]).open(encoding="utf-8"):
        d = json.loads(line)
        n += 1
        call, seq = d["call"], d["seq"]
        if seq != str(n):
            bad(seq, "out of sequence")
        if call["recorded"] < last_recorded:
            bad(seq, "recorded before the action before it")
        last_recorded = call["recorded"]
        kind = kinds.get(call["action_kind"])
        if kind is None:
            bad(seq, f"unknown kind {call['action_kind']}")
            continue
        valid = call["valid"]
        for role, given in call["entities"].items():
            decl = kind.get("entities", {}).get(role)
            if decl is None:
                bad(seq, f"entity {role} not of the kind")
                continue
            for e in given:
                eid = e["id"]
                if CONCEPT_OF.get(eid[0]) != decl["concept"]:
                    bad(seq, f"{eid} is not a {decl['concept']}")
                new = decl["is"] == "new" or e.get("new")
                if new and eid in seen:
                    bad(seq, f"{eid} created twice")
                if not new and eid not in seen:
                    bad(seq, f"{eid} used before it is created")
                if not new and eid in seen and valid < seen[eid]:
                    bad(seq, f"{eid} used at {valid}, before it exists from {seen[eid]}")
                for part in e.get("given", {}):
                    g = kind.get("given", {}).get(part)
                    if g is None or g["entity"] != role:
                        bad(seq, f"part {part} not of the kind for {role}")
                for part, g in kind.get("given", {}).items():
                    if g["entity"] == role and g.get("required") and part not in e.get("given", {}):
                        bad(seq, f"required part {part} not given")
                if new:
                    seen[eid] = valid
                    if eid[0] in "cy":
                        valid_of[eid] = valid
                    if eid[0] == "i":
                        born[eid] = "birth_date" in e.get("given", {})
        k = call["action_kind"]
        if k in ("correct_claim", "correct_payment"):
            role = "claim" if k == "correct_claim" else "payment"
            eid = call["entities"][role][0]["id"]
            if eid in valid_of and valid != valid_of[eid]:
                bad(seq, f"the correction of {eid} at {valid}, not at the valid time of its target {valid_of[eid]}")
            if "reason" not in call:
                bad(seq, "a correction without a reason")
        if k == "retract_birth_date":
            eid = call["entities"]["insured"][0]["id"]
            if not born.get(eid):
                bad(seq, f"no date of birth of {eid} in force to retract")
            born[eid] = False
        if call["actor"] != "migration":
            live_n += 1
            live[k] += 1
            for h in d.get("hard", []):
                hard[h] += 1
    # 2. the mix of the live part
    share = lambda x: 100 * x / max(1, live_n)
    mix = []
    for k in ("bill_premium", "record_payment", "record_claim"):
        mix.append((f"{k} {share(live[k]):.1f}% of the live actions", 25 <= share(live[k]) <= 40))
    back = hard["backdated"]
    mix.append((f"backdated corrections {share(back):.2f}%", 1.5 <= share(back) <= 2.5))
    for band, target in (("backdated_within_30_days", 70), ("backdated_within_a_year", 25), ("backdated_beyond_a_year", 5)):
        s = 100 * hard[band] / max(1, back)
        mix.append((f"{band} {s:.1f}% of them (asked {target}%)", abs(s - target) <= 5))
    hot = 100 * hard["hot"] / max(1, live["record_claim"] + live["correct_claim"])
    mix.append((f"hot claims {hot:.1f}% of the claims", hot >= 15))
    for h in ("long_history", "correction_of_correction", "retraction"):
        mix.append((f"{h}: {hard[h]}", hard[h] > 0))
    print(f"{n} actions, {live_n} live; {len([p for p in problems if p])} problems of fit")
    for p in [p for p in problems if p][:30]:
        print("  " + p)
    for text, ok in mix:
        print(f"  {'ok ' if ok else 'BAD'} {text}")
    failed = bool(problems) or not all(ok for _, ok in mix)
    print("FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
