"""Run a free-question formula against a domain's sample data with the standard's reference calculator.

The formula is wrapped as a computed property of the organisation entity, in a module of its own.
Usage as a library: run(domain, formula, result_type, T, expected) -> (status, detail)
"""
import importlib
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from data import facts_block  # noqa: E402

REF = r'C:\Users\fareza\Desktop\Uniti\uniti-standard\reference'
ANCHOR = {'trading': ('Company', 'co'), 'clinic': ('Clinic', 'cl'), 'insurance': ('Insurer', 'ins')}


def run(dom, formula, result_type, T, expected, tag='q', lib=False):
    d = importlib.import_module(dom + '_data')
    mod = importlib.import_module(dom).spec['module']
    concept, eid = ANCHOR[dom]
    lines = ['module test/question-%s@v1' % tag, '  uses ' + mod] + (['  uses uniti/calc@v1'] if lib else []) + ['',
             'computed %s.answer : %s, closed' % (concept, result_type), '  rule:']
    lines += ['    ' + l for l in formula.strip().split('\n')]
    lines += ['', 'example run_%s' % tag, '  kind         compute', '  title        question',
              '  explanation  A free question.', '  zone         WIB']
    lines += facts_block(d.E, '1 Dec 2026 09:00 WIB')
    lines += ['  ask          %s.answer   T: %s   R: %s' % (eid, T, d.R), '  result       ' + expected, '']
    path = os.path.join(HERE, 'q_%s_%s.uniti' % (dom, tag))
    open(path, 'w', encoding='utf-8').write('\n'.join(lines))
    r = subprocess.run([sys.executable, '-m', 'calculator.examples', os.path.join(HERE, dom + '.uniti'), path,
                        os.path.join(REF, '..', 'content', 'code-lists.md')] + ([os.path.join(REF, '..', 'content', 'calc.md')] if lib else []),
                       cwd=REF, capture_output=True, text=True, encoding='utf-8')
    out = (r.stdout + r.stderr).strip()
    for line in out.splitlines():
        if 'run_%s' % tag in line:
            i = out.splitlines().index(line)
            return line.split()[0], '\n'.join(out.splitlines()[i:i + 3])
    return 'error', out[-1500:]


if __name__ == '__main__':
    KEY = [
        ('trading', 'let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))\nif count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)', 'number (money, increase)', '31 Oct 2026', '58,950,000 IDR'),
        ('trading', 'let k = all(SalesInvoice, i: i.overdue)\nif count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)', 'number (money, position)', '15 Nov 2026', '12,800,500 IDR'),
        ('clinic', 'let k = all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026))\ncount(all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and a.appointment_status = no_show)) ÷ count(k)', 'number (position)', '31 Oct 2026', '25%'),
        ('clinic', 'let k = all(Bill, b: b.bill_date in range(1 Oct 2026, 1 Nov 2026) and b.visit.patient.payer.payer_type = bpjs)\nif count(k) = 0 then 0 IDR else sum(k, b: b.bill_total)', 'number (money, increase)', '31 Oct 2026', '1,285,000 IDR'),
        ('insurance', 'let y = range(1 Jan 2026, 1 Dec 2026)\nlet claims_paid = sum(all(ClaimPayment, p: p.claim.policy.product.line_of_business = health and p.payment_date in y), p: p.amount)\nlet premium = sum(all(PremiumPayment, p: p.premium_bill.policy.product.line_of_business = health and p.payment_date in y), p: p.amount)\nclaims_paid ÷ premium', 'number (position)', '30 Nov 2026', '0.325'),
        ('insurance', 'count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))', 'number (position)', '30 Nov 2026', '2'),
    ]
    for n, (dom, f, t, T, exp) in enumerate(KEY):
        print(dom, run(dom, f, t, T, exp, tag='key%d' % n))
