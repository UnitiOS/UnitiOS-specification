from run_formula import run
from grade_formulas import F
for n, (dom, q, who, f, t, T, exp) in enumerate(F):
    if 'round(' in f:
        st, det = run(dom, f, t, T, exp, tag='l%d' % n, lib=True)
        print('%-4s %-14s %-8s | %s' % (q, who, st, det.replace('\n', ' / ')[:400]))
        if st != 'passed' and 'paid' in f:
            f2 = f.replace('let paid', 'let claims_paid').replace('paid ÷', 'claims_paid ÷')
            st, det = run(dom, f2, t, T, exp, tag='m%d' % n, lib=True)
            print('     ...with the local name changed:', st, '|', det.replace('\n', ' / ')[:300])
