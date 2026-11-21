"""The generator of the bench (D-128): one file of actions, the same for
every run, from a fixed seed.

    python -I -X utf8 shared/insurer/generate.py --actions 6500000 --out FILE [--seed 1] [--corrections 21]

Every action is a call of a kind of action of the model
(`insurer.policy@v1.json`), one JSON line each, in the order of recording:

    {"seq": "1", "call": {"action_kind": ..., "recorded": ..., "actor": ...,
     "valid": ..., "entities": {...}, "reason": ...}, "hard": [...]}

Two parts, as an insurer comes to the system:

1. **Migration** — the full history of the policies in force, policy by
   policy, recorded over a weekend before the live part starts: each policy
   issued at its start, then a bill and a payment every month, and its claims,
   with valid times up to thirty years back. Filling it through the path of
   writing is also the test of migration (D-128).
2. **Live** — day after day at the mix of the reference loads (§6): bills,
   payments, and claims about a third each; new business; changes of cover;
   **backdated corrections, 2% of the actions** — 70% within 30 days, 25%
   within a year, 5% beyond (D-128) — of claims, payments, and the cover;
   some of them corrections of corrections; a few retractions. It runs until
   the file holds the actions asked for.

Hard cases are marked (`hard`), for the judge's sample (rung 2): `backdated`
with its band, `correction_of_correction`, `retraction`, `hot` — a claim on a
group policy, whose cap reads every claim of thousands of members — and
`long_history` — an action on a policy more than twenty years old.

Assumptions of the generator, not decisions — each from the reference loads
where they speak, otherwise Claude's: two policies in three for life, one
for health; a group policy for every thousand individual ones, carrying a
quarter of the claims; claims, six a year on a health policy, one in five
years on a life policy; 97% of bills paid, 2% in part; the reference loads'
"other" actions left out; redaction left out (S7, not built).
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path

# Faults planted on purpose (GEN_FAULT=n), each must make check.py fail:
#   1  a payment recorded at a time before its bill
#   2  a correction of a claim at the day it is made, not at its target's valid time
#   3  backdated corrections 0.5% of the actions, not 2%
#   4  every backdated correction within 30 days
FAULT = int(os.environ.get("GEN_FAULT", "0"))

MASK = (1 << 64) - 1


class Rng:
    """splitmix64: the same numbers on every machine and every Python."""

    def __init__(self, seed: int):
        self.s = seed & MASK

    def next(self) -> int:
        self.s = (self.s + 0x9E3779B97F4A7C15) & MASK
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)

    def below(self, n: int) -> int:
        return self.next() % n

    def between(self, a: int, b: int) -> int:
        """a ≤ x ≤ b."""
        return a + self.below(b - a + 1)

    def per_mille(self, k: int) -> bool:
        return self.below(1000) < k

    def per_100k(self, k: int) -> bool:
        return self.below(100_000) < k

    def pick(self, xs):
        return xs[self.below(len(xs))]


def day(d: int) -> dict:
    return {"date": dt.date.fromordinal(d).isoformat()}


def idr(n: int) -> dict:
    return {"number": str(n), "unit": {"IDR": "1"}}


def instant(d: int, second: int) -> str:
    t = dt.datetime.fromordinal(d) + dt.timedelta(seconds=second)
    return t.strftime("%Y-%m-%dT%H:%M:%S") + "+07:00"


def add_months(d: int, m: int) -> int:
    x = dt.date.fromordinal(d)
    y, mo = divmod(x.month - 1 + m, 12)
    return dt.date(x.year + y, mo + 1, min(x.day, 28)).toordinal()


class Policy:
    __slots__ = ("id", "insured", "start", "term", "sum_insured", "premium", "life", "group",
                 "claims_per_100k_days", "next_bill", "cover_dates", "born")

    def __init__(self, **k):
        for a, v in k.items():
            setattr(self, a, v)


class Generator:
    def __init__(self, actions: int, policies: int, seed: int, out: Path, corrections: int = 21):
        self.r = Rng(seed)
        self.corrections = corrections                    # per mille of the plain work of a day (stage 5.4)
        self.total = actions
        self.n_policies = policies
        self.out = out.open("w", encoding="utf-8", newline="\n")
        self.sha = hashlib.sha256()
        self.seq = 0
        self.counts: dict[str, int] = {}
        self.hard: dict[str, int] = {}
        self.ids = {"p": 0, "i": 0, "b": 0, "y": 0, "c": 0}
        self.policies: list[Policy] = []
        self.groups: list[Policy] = []
        # what a correction may target, by valid day
        self.claims_by_day: dict[int, list] = {}      # day -> [claim id, amount, policy, service day]
        self.payments_by_day: dict[int, list] = {}    # day -> [payment id, amount, bill amount]
        self.corrected: list = []                     # claims corrected at least once
        self.unpaid: dict[int, list] = {}             # pay day -> [(bill id, amount)]
        self.live_start = dt.date(2024, 1, 1).toordinal()

    def new_id(self, k: str) -> str:
        self.ids[k] += 1
        return f"{k}{self.ids[k]}"

    def emit(self, kind: str, recorded: str, actor: str, valid: dict, entities: dict,
             hard: list | None = None, reason: str | None = None) -> None:
        self.seq += 1
        call = {"action_kind": kind, "recorded": recorded, "actor": actor, "valid": valid["date"],
                "entities": entities}
        if reason:
            call["reason"] = reason
        line = {"seq": str(self.seq), "call": call}
        if hard:
            line["hard"] = hard
            for h in hard:
                self.hard[h] = self.hard.get(h, 0) + 1
        text = json.dumps(line, ensure_ascii=False, separators=(",", ":")) + "\n"
        self.out.write(text)
        self.sha.update(text.encode("utf-8"))
        self.counts[kind] = self.counts.get(kind, 0) + 1

    # ---------- the policies ----------

    def make_policy(self, start: int, life: bool, group: bool, horizon: int) -> Policy:
        r = self.r
        months_needed = (horizon - start) // 30 + 12
        if group:
            members = r.between(200, 600)
            si, premium, cap = 100_000_000, members * 400_000, members * 1_000_000_000
            term = ((months_needed // 12) + 1) * 12
            claims = 0
        elif life:
            si = r.between(50, 2000) * 1_000_000
            premium = si // 1250 // 1000 * 1000
            cap = max(si, 1_000_000_000)
            term = min(480, max(120, ((months_needed // 12) + 1 + r.below(10)) * 12))
            claims = 2192        # per 100,000 days: eight a year, by its riders
        else:
            si = 100_000_000
            premium = r.between(300, 1500) * 1000
            cap = r.between(1, 5) * 1_000_000_000
            term = ((months_needed // 12) + 1) * 12
            claims = 3288        # twelve a year
        p = Policy(id=self.new_id("p"), insured=self.new_id("i"), start=start, term=term, sum_insured=si,
                   premium=premium, life=life, group=group, claims_per_100k_days=claims,
                   next_bill=add_months(start, 1), cover_dates={start}, born=True)
        self._cap = cap
        return p

    def issue(self, p: Policy, recorded: str, actor: str) -> None:
        r = self.r
        birth = p.start - r.between(20 * 365, 60 * 365)
        given = {"sum_insured": idr(p.sum_insured), "premium": idr(p.premium), "term_months": {"number": str(p.term)},
                 "valuation_rate": {"percent": "0.4"}, "claim_cap": idr(self._cap)}
        self.emit("issue_policy", recorded, actor, day(p.start),
                  {"insured": [{"id": p.insured, "new": True, "given": {"birth_date": day(birth)}}],
                   "policy": [{"id": p.id, "given": given}]},
                  self.long(p, p.start))

    def long(self, p: Policy, today: int) -> list:
        return ["long_history"] if today - p.start > 20 * 365 else []

    def bill(self, p: Policy, due: int, recorded: str, actor: str) -> tuple[str, int]:
        b = self.new_id("b")
        self.emit("bill_premium", recorded, actor, day(due),
                  {"bill": [{"id": b, "given": {"amount": idr(p.premium), "due": day(due)}}],
                   "policy": [{"id": p.id}]}, self.long(p, due))
        return b, p.premium

    def pay_amount(self, amount: int) -> int:
        r = self.r
        if r.per_mille(20):                       # 2% paid in part
            return max(1000, amount * r.between(30, 90) // 100 // 1000 * 1000)
        if r.per_100k(50):                        # rarely more than the bill: refused by not_overpaid
            return amount + 1000 * r.between(1, 100)
        return amount

    def pay(self, b: str, amount: int, paid_on: int, recorded: str, actor: str, p: Policy | None = None) -> None:
        y = self.new_id("y")
        a = self.pay_amount(amount)
        if FAULT == 1:
            paid_on -= 40
        self.emit("record_payment", recorded, actor, day(paid_on),
                  {"payment": [{"id": y, "given": {"amount": idr(a)}}], "bill": [{"id": b}]},
                  self.long(p, paid_on) if p else [])
        if a <= amount:
            self.payments_by_day.setdefault(paid_on, []).append([y, a, amount])

    def claims_on(self, p: Policy) -> int:
        """The claims of a policy on one day: a group policy has many."""
        k = p.claims_per_100k_days
        return k // 100_000 + (1 if self.r.below(100_000) < k % 100_000 else 0)

    def claim_amount(self, p: Policy) -> int:
        r = self.r
        return r.pick((150, 250, 400, 600, 900, 1500, 2500, 5000)) * 1000 * r.between(1, 3)

    def claim(self, p: Policy, service: int, recorded: str, actor: str) -> None:
        c = self.new_id("c")
        a = self.claim_amount(p)
        hard = (["hot"] if p.group else []) + self.long(p, service)
        self.emit("record_claim", recorded, actor, day(service),
                  {"claim": [{"id": c, "given": {"amount": idr(a), "service": day(service)}}],
                   "policy": [{"id": p.id}]}, hard)
        self.claims_by_day.setdefault(service, []).append([c, a, p, service])

    # ---------- 1. migration ----------

    def migrate(self) -> None:
        r = self.r
        start, horizon = self.live_start, self.live_start + 3 * 365
        n_groups = max(1, self.n_policies // 1000)
        plan = []
        for k in range(self.n_policies):
            life = k % 3 != 2
            first = start - (r.between(30, 30 * 365) if life else r.between(30, 5 * 365))
            plan.append((first, life, False))
        for _ in range(n_groups):
            plan.append((start - r.between(365, 10 * 365), False, True))
        events = []
        for first, life, group in plan:
            p = self.make_policy(first, life, group, horizon)
            cap = self._cap
            events.append((p, cap))
        group_rate = 0
        individual_claims_a_day = sum(p.claims_per_100k_days for p, _ in events if not p.group) / 100_000
        if n_groups:
            # a quarter of all claims are on group policies
            group_rate = int(individual_claims_a_day / 3 / n_groups * 100_000)
        for p, _ in events:
            if p.group:
                p.claims_per_100k_days = group_rate
        self.all_policies = [p for p, _ in events]
        self.caps = {p.id: cap for p, cap in events}
        # recorded over the weekend before the live part, spread evenly by an
        # estimate of how many actions the migration holds
        estimate = sum(((start - p.start) // 30) * (2 + p.claims_per_100k_days * 30 / 100_000) + 1 for p, _ in events)
        window = 2 * 86400
        second = 0
        weekend = start - 2

        def rec():
            s = min(window - 1, int(second * window / max(1, estimate)))
            return instant(weekend + s // 86400, s % 86400)

        for p, cap in events:
            self._cap = cap
            self.issue(p, rec(), "migration")
            second += 1
            due = p.next_bill
            while due < start:
                b, amount = self.bill(p, due, rec(), "migration")
                second += 1
                if r.per_mille(970):
                    paid = due + r.between(0, 20)
                    if paid < start:
                        self.pay(b, amount, paid, rec(), "migration", p)
                        second += 1
                    else:
                        self.unpaid.setdefault(paid, []).append((b, amount, p))
                # the claims of the month
                for x in range(due - 30, due):
                    for _ in range(self.claims_on(p) if x >= p.start else 0):
                        self.claim(p, x, rec(), "migration")
                        second += 1
                due = add_months(due, 1)
            p.next_bill = due
            if self.seq >= self.total:
                break
        self.migrated = self.seq
        self.policies = [p for p in self.all_policies if not p.group]
        self.groups = [p for p in self.all_policies if p.group]

    # ---------- 2. live ----------

    def band(self) -> tuple[str, int, int]:
        r = self.r
        x = 0 if FAULT == 4 else r.below(100)
        if x < 70:
            return "backdated_within_30_days", 1, 30
        if x < 95:
            return "backdated_within_a_year", 31, 365
        return "backdated_beyond_a_year", 366, 30 * 365

    def correct(self, today: int, rec: str) -> bool:
        r = self.r
        name, lo, hi = self.band()
        what = r.below(100)
        if what < 50:
            if self.corrected and r.per_mille(100):
                c = r.pick(self.corrected)
                hard = ["backdated", name, "correction_of_correction"]
            else:
                d = today - r.between(lo, hi)
                bucket = self.claims_by_day.get(d)
                if not bucket:
                    return False
                c = r.pick(bucket)
                hard = ["backdated", name]
            cid, amount, p = c[0], c[1], c[2]
            new = max(10_000, amount * r.between(40, 95) // 100 // 1000 * 1000)
            valid = today if FAULT == 2 else c[3]   # a correction takes the valid time of its target
            self.emit("correct_claim", rec, "claims", day(valid),
                      {"claim": [{"id": cid, "given": {"amount": idr(new)}}]},
                      hard + (["hot"] if p.group else []) + self.long(p, today), "Corrected on review")
            if "correction_of_correction" not in hard:
                self.corrected.append(c)
            c[1] = new
            return True
        if what < 80:
            d = today - r.between(lo, hi)
            bucket = self.payments_by_day.get(d)
            if not bucket:
                return False
            y = r.pick(bucket)
            new = max(1000, y[2] * r.between(50, 99) // 100 // 1000 * 1000)
            self.emit("correct_payment", rec, "payments", day(d),
                      {"payment": [{"id": y[0], "given": {"amount": idr(new)}}]},
                      ["backdated", name], "Corrected against the bank statement")
            y[1] = new
            return True
        p = r.pick(self.policies)
        d = today - r.between(lo, hi)
        if d <= p.start or d in p.cover_dates:
            return False
        p.cover_dates.add(d)
        p.premium = p.premium * r.between(90, 120) // 100 // 1000 * 1000
        p.sum_insured = p.sum_insured * r.between(90, 120) // 100 // 1_000_000 * 1_000_000
        self.emit("change_cover", rec, "staff", day(d),
                  {"policy": [{"id": p.id, "given": {"sum_insured": idr(p.sum_insured), "premium": idr(p.premium)}}]},
                  ["backdated", name] + self.long(p, today))
        return True

    def live(self) -> None:
        r = self.r
        today = self.live_start
        by_bill_day: dict[int, list] = {}
        for p in self.all_policies:
            by_bill_day.setdefault(p.next_bill, []).append(p)
        retractable = [p for p in self.policies]
        while self.seq < self.total:
            work = []                                     # (kind, args) of the day, in order
            for p in by_bill_day.pop(today, []):
                work.append(("bill", p))
                p.next_bill = add_months(today, 1)
                by_bill_day.setdefault(p.next_bill, []).append(p)
            for b, amount, p in self.unpaid.pop(today, []):
                work.append(("pay", (b, amount, p)))
            for p in self.all_policies:
                for _ in range(self.claims_on(p)):
                    work.append(("claim", p))
            plain = len(work)
            share = lambda per_mille: plain * per_mille // 1000 + (1 if r.below(1000) < plain * per_mille % 1000 else 0)
            for _ in range(share(16)):                   # new business, 1.6%
                work.append(("issue", None))
            for _ in range(share(8)):                    # changes of cover, 0.8%
                work.append(("cover", None))
            for _ in range(share(5 if FAULT == 3 else self.corrections)):   # backdated corrections, 2% of all by default
                work.append(("correct", None))
            if r.per_mille(300):                         # a retraction now and then
                work.append(("retract", None))
            # the day's actions spread over working hours, in a shuffled order
            for i in range(len(work) - 1, 0, -1):
                j = r.below(i + 1)
                work[i], work[j] = work[j], work[i]
            seconds = 8 * 3600
            step = max(1, 10 * 3600 // max(1, len(work)))
            for kind, x in work:
                if self.seq >= self.total:
                    break
                rec = instant(today, seconds)
                seconds += step
                if kind == "bill":
                    b, amount = self.bill(x, today, rec, "billing")
                    if r.per_mille(970):
                        self.unpaid.setdefault(today + r.between(0, 20), []).append((b, amount, x))
                elif kind == "pay":
                    b, amount, p = x
                    self.pay(b, amount, today, rec, "payments", p)
                elif kind == "claim":
                    self.claim(x, max(x.start, today - r.between(0, 10)), rec, "claims")   # never before the policy
                elif kind == "issue":
                    p = self.make_policy(today, r.below(3) != 2, False, today + 3 * 365)
                    self.caps[p.id] = self._cap
                    self.issue(p, rec, "sales")
                    self.policies.append(p)
                    self.all_policies.append(p)
                    retractable.append(p)
                    by_bill_day.setdefault(p.next_bill, []).append(p)
                elif kind == "cover":
                    p = r.pick(self.policies)
                    if today in p.cover_dates:
                        continue
                    p.cover_dates.add(today)
                    p.premium = p.premium * r.between(100, 115) // 100 // 1000 * 1000
                    self.emit("change_cover", rec, "staff", day(today),
                              {"policy": [{"id": p.id, "given": {"premium": idr(p.premium)}}]}, self.long(p, today))
                elif kind == "correct":
                    for _ in range(5):                   # a target found within five tries
                        if self.correct(today, rec):
                            break
                elif kind == "retract":
                    p = r.pick(retractable)
                    if not p.born:
                        continue
                    p.born = False
                    self.emit("retract_birth_date", rec, "staff", day(p.start),
                              {"insured": [{"id": p.insured}]}, ["retraction"], "Entered by mistake")
            today += 1
        self.live_days = today - self.live_start

    def run(self) -> dict:
        self.migrate()
        self.live()
        self.out.close()
        return {"actions": self.seq, "migrated": self.migrated, "live_days": self.live_days,
                "policies": len(self.all_policies), "group_policies": len(self.groups),
                "kinds": dict(sorted(self.counts.items())), "hard": dict(sorted(self.hard.items())),
                "sha256": self.sha.hexdigest()}


def main() -> int:
    a = argparse.ArgumentParser()
    a.add_argument("--actions", type=int, default=6_500_000)
    a.add_argument("--policies", type=int, default=0, help="individual policies; default actions / 433")
    a.add_argument("--seed", type=int, default=1)
    a.add_argument("--out", required=True)
    a.add_argument("--corrections", type=int, default=21,
                   help="backdated corrections per mille of a day's plain work: 21 gives 2%% of all actions (stage 5.4: 5 and 114 give 0.5%% and 10%%)")
    x = a.parse_args()
    out = Path(x.out)
    g = Generator(x.actions, x.policies or x.actions // 433, x.seed, out, x.corrections)
    summary = g.run() | {"seed": x.seed, "file": out.name} | ({"corrections": x.corrections} if x.corrections != 21 else {})
    out.with_suffix(".summary.json").write_text(json.dumps(summary, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
