"""Test data and expected results for the gate, from a fixed seed.

The judge: Python's exact fractions (fractions.Fraction). This file reads the
same rules.json as the Rust program and evaluates it with its own small
interpreter, so the two share the rules as data and nothing else.

Usage: python gen.py <output folder>
"""
import json
import os
import random
import sys
from fractions import Fraction as F

SEED = 20261113
HERE = os.path.dirname(os.path.abspath(__file__))


# ---------- the interpreter of rules.json (the judge) ----------

def ev(node, ctx, acc=None):
    if "const" in node:
        return F(node["const"])
    if "field" in node:
        src = ctx["parent"] if node.get("of") == "parent" else ctx["self"]
        return src[node["field"]]
    if node.get("acc"):
        return acc
    op = node["op"]
    if op == "iterate":
        n = ev(node["times"], ctx)
        assert n.denominator == 1 and n >= 0
        a = ev(node["init"], ctx)
        for _ in range(int(n)):
            a = ev(node["step"], ctx, a)
        return a
    a = [ev(x, ctx, acc) for x in node["args"]]
    if op == "add":
        return sum(a, F(0))
    if op == "mul":
        r = F(1)
        for x in a:
            r *= x
        return r
    if op == "sub":
        return a[0] - a[1]
    if op == "div":
        return a[0] / a[1]
    if op == "gt":
        return a[0] > a[1]
    if op == "ge":
        return a[0] >= a[1]
    if op == "lt":
        return a[0] < a[1]
    if op == "le":
        return a[0] <= a[1]
    if op == "eq":
        return a[0] == a[1]
    if op == "ne":
        return a[0] != a[1]
    if op == "and":
        return all(a)
    if op == "or":
        return any(a)
    if op == "not":
        return not a[0]
    if op == "if":
        return a[1] if a[0] else a[2]
    raise ValueError(op)


def show(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    return str(v)  # 'n' or 'n/d', reduced, the sign on the numerator


# ---------- numbers of many sizes, as text ----------

EDGES = [2**63 - 1, -(2**63), 2**63, -(2**63) - 1, 2**63 - 2, -(2**63) + 1,
         2**62, 2**64 - 1, 2**64, 2**31, 2**32, 2**31 - 1, -(2**31)]


def dec(r, places, lo, hi):
    n = r.randrange(lo, hi)
    s = "-" if n < 0 else ""
    n = abs(n)
    digits = str(n).rjust(places + 1, "0")
    return s + digits[:-places] + "." + digits[-places:]


def rnd_num(r):
    k = r.randrange(13)
    if k == 0:
        return str(r.randrange(-1000, 1001))
    if k == 1:
        return dec(r, 2, -10**9, 10**9)
    if k == 2:
        return dec(r, 8, -10**16, 10**16)
    if k == 3:
        return str(r.choice([2**31, -(2**31), 2**32]) + r.randrange(-3, 4))
    if k == 4:
        return str(r.choice(EDGES) + r.randrange(-2, 3))
    if k == 5:
        return "%d/%d" % (r.randrange(-20, 21), r.randrange(1, 40))
    if k == 6:
        return "%d/%d" % (r.randrange(-2**40, 2**40), r.randrange(1, 2**40))
    if k == 7:
        return "%d/%d" % (r.randrange(-50, 51), r.choice([2**63 - 1, 2**63, 2**62]) - r.randrange(0, 30))
    if k == 8:
        return str(r.randrange(-10**30, 10**30))
    if k == 9:
        return "%d/%d" % (r.randrange(-10**25, 10**25), r.randrange(1, 10**25))
    if k == 10:
        return "0"
    if k == 11:
        return "1/%d" % (10 ** r.randrange(1, 21))
    return "%d/%d" % (r.choice(EDGES), r.choice([e for e in EDGES if e > 0]))


def main(out):
    os.makedirs(out, exist_ok=True)
    rules = json.load(open(os.path.join(HERE, "rules.json")))
    by_name = {x["name"]: x for x in rules["rules"]}
    r = random.Random(SEED)

    # 1. single operations on the number type
    n_ops = 300_000
    with open(os.path.join(out, "ops.txt"), "w", newline="\n") as fi, \
            open(os.path.join(out, "ops.expected"), "w", newline="\n") as fo:
        for _ in range(n_ops):
            op = r.choice(["add", "sub", "mul", "div", "lt", "eq", "cmp"])
            a, b = rnd_num(r), rnd_num(r)
            fa, fb = F(a), F(b)
            if op == "div" and fb == 0:
                op = "mul"
            if op == "add":
                res = show(fa + fb)
            elif op == "sub":
                res = show(fa - fb)
            elif op == "mul":
                res = show(fa * fb)
            elif op == "div":
                res = show(fa / fb)
            elif op == "lt":
                res = show(fa < fb)
            elif op == "eq":
                res = show(fa == fb)
            else:
                res = str((fa > fb) - (fa < fb))
            fi.write("%s\t%s\t%s\n" % (op, a, b))
            fo.write(res + "\n")

    # 2. the three kinds of rule, on orders and their lines
    discounts = ["0", "0.05", "0.1", "0.125", "0.15", "0.2", "0.0725", "1/3", "0.5", "0.75"]
    n_orders, n_lines = 5_000, 0
    with open(os.path.join(out, "orders.txt"), "w", newline="\n") as fi, \
            open(os.path.join(out, "orders.expected"), "w", newline="\n") as fo:
        for o in range(n_orders):
            disc = r.choice(discounts)
            limit = r.choice([str(r.randrange(10**5, 10**9)), dec(r, 2, 10**7, 10**11)])
            k = r.randrange(5, 51)
            lines = []
            for _ in range(k):
                c = r.randrange(100)
                if c < 90:      # ordinary
                    q, p = str(r.randrange(1, 1001)), dec(r, 2, 100, 10**7)
                elif c < 97:    # large and fine: leaves the fast path
                    q, p = str(r.randrange(10**9, 10**12)), dec(r, 8, 10**8, 10**14)
                else:           # fractions and negatives
                    q, p = "%d/%d" % (r.randrange(-50, 51), r.randrange(1, 13)), dec(r, 4, -10**8, 10**8)
                lines.append((q, p))
            fi.write("O\t%s\t%s\n" % (disc, limit))
            for q, p in lines:
                fi.write("L\t%s\t%s\n" % (q, p))
            order = {"discount": F(disc), "limit": F(limit), "n_lines": F(k)}
            total = F(0)
            for q, p in lines:
                line = {"qty": F(q), "price": F(p)}
                amount = ev(by_name["amount"]["expr"], {"self": line, "parent": order})
                total += amount  # the sum rule: over the children, of 'amount'
                fo.write("A\t%s\n" % show(amount))
            order["total"] = total
            flag = ev(by_name["over_limit"]["expr"], {"self": order})
            fo.write("T\t%s\nF\t%s\n" % (show(total), show(flag)))
            n_lines += k

    # 3. the heavy formula: compound interest, step by step
    n_pol = 300
    with open(os.path.join(out, "policies.txt"), "w", newline="\n") as fi, \
            open(os.path.join(out, "policies.expected"), "w", newline="\n") as fo:
        for i in range(n_pol):
            rate = r.choice(["0.05", "0.06", "0.0375", "0.1", "1/30", "0.0425", "0"])
            prem = dec(r, 2, 10**4, 10**8)
            months = 360 if i % 3 == 0 else r.randrange(0, 481)
            init = r.choice(["0", dec(r, 2, 0, 10**10)])
            pol = {"rate": F(rate), "premium": F(prem), "months": F(months), "initial": F(init)}
            res = ev(by_name["reserve"]["expr"], {"self": pol})
            fi.write("%s\t%s\t%d\t%s\n" % (rate, prem, months, init))
            fo.write(show(res) + "\n")

    print("ops=%d orders=%d lines=%d policies=%d seed=%d" % (n_ops, n_orders, n_lines, n_pol, SEED))


if __name__ == "__main__":
    main(sys.argv[1])
