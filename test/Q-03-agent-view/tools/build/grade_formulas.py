"""Run every formula the agents wrote for the six formula questions, exactly as written."""
from run_formula import run

F = [
 # trading
 ('trading','T6','map-sonnet','let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))\nif count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)','number (money, increase)','16 Nov 2026 10:00 WIB','58,950,000 IDR'),
 ('trading','T6','stored-sonnet','sum(all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026)), i: i.net_sales)','number (money, increase)','16 Nov 2026 10:00 WIB','58,950,000 IDR'),
 ('trading','T6','map-haiku','let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))\nif count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)','number (money, increase)','16 Nov 2026 10:00 WIB','58,950,000 IDR'),
 ('trading','T6','stored-haiku','let period = range(1 Oct 2026, 1 Nov 2026)\nsum(all(SalesInvoice, i: i.invoice_date in period), i: i.net_sales)','number (money, increase)','16 Nov 2026 10:00 WIB','58,950,000 IDR'),
 ('trading','T7','map-sonnet','let k = all(SalesInvoice, i: i.overdue)\nif count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)','number (money, position)','15 Nov 2026','12,800,500 IDR'),
 ('trading','T7','stored-sonnet','sum(all(SalesInvoice, i: i.overdue), i: i.outstanding)','number (money, position)','15 Nov 2026','12,800,500 IDR'),
 ('trading','T7','map-haiku','let k = all(SalesInvoice, i: i.overdue)\nif count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)','number (money, position)','15 Nov 2026','12,800,500 IDR'),
 ('trading','T7','stored-haiku','sum(all(SalesInvoice, i: i.overdue), i: i.outstanding)','number (money, position)','15 Nov 2026','12,800,500 IDR'),
 # clinic
 ('clinic','C6','map-sonnet','let oct = all(Appointment, a: a.appointment_date in range(1 October 2026, 1 November 2026))\nlet missed = count(all(Appointment, a: a.appointment_date in range(1 October 2026, 1 November 2026) and a.appointment_status = no_show))\nif count(oct) = 0 then 0 else round(missed ÷ count(oct) × 100, 0.1, nearest)','number (position)','2 Dec 2026 10:00 WIB','25'),
 ('clinic','C6','stored-sonnet','let oct = all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026))\nlet missed = count(all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and a.appointment_status = no_show))\nif count(oct) = 0 then not_computable("no appointments in October 2026") else round(100 × missed ÷ count(oct), 0.1, nearest)','number (position)','2 Dec 2026 10:00 WIB','25'),
 ('clinic','C6','map-haiku','let p = range(1 Oct 2026, 1 Nov 2026)\nlet janji = all(Appointment, a: a.appointment_date in p and a.appointment_status ≠ cancelled)\nlet tidak = count(all(Appointment, a: a.appointment_date in p and a.appointment_status = no_show))\nif count(janji) = 0 then not_computable("no appointments in October 2026") else round(tidak ÷ count(janji) × 100, 0.1, nearest)','number (position)','2 Dec 2026 10:00 WIB','25'),
 ('clinic','C6','stored-haiku','let oct = all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and not (a.appointment_status = cancelled))\nlet missed = count(all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and a.appointment_status = no_show))\nfloor_multiple(100 × missed ÷ count(oct), of: 0.1)','number (position)','2 Dec 2026 10:00 WIB','25'),
 ('clinic','C7','map-sonnet','sum(all(Bill, b: b.payer.payer_type = bpjs and b.visit.visit_date in range(1 October 2026, 1 November 2026)), b: b.bill_total)','number (money, increase)','2 Dec 2026 10:00 WIB','1,285,000 IDR'),
 ('clinic','C7','stored-sonnet','sum(all(Bill, b: b.visit.visit_date in range(1 Oct 2026, 1 Nov 2026) and b.visit.patient.payer.payer_type = bpjs), b: b.bill_total) + 0 IDR','number (money, increase)','2 Dec 2026 10:00 WIB','1,285,000 IDR'),
 ('clinic','C7','map-haiku','let p = range(1 Oct 2026, 1 Nov 2026)\nlet k = all(Bill, b: b.payer.payer_type = bpjs and b.visit.visit_date in p)\nif count(k) = 0 then 0 IDR else sum(k, b: b.bill_total)','number (money, increase)','2 Dec 2026 10:00 WIB','1,285,000 IDR'),
 ('clinic','C7','stored-haiku','let bills = all(Bill, b: (b.payer.payer_type = bpjs) and (b.visit.visit_date in range(1 Oct 2026, 1 Nov 2026)))\nif count(bills) = 0 then 0 IDR else sum(bills, b: b.bill_total)','number (money, increase)','2 Dec 2026 10:00 WIB','1,285,000 IDR'),
 # insurance
 ('insurance','I6','map-sonnet','let r = range(1 Jan 2026, 1 Dec 2026)\nlet paid = sum(all(ClaimPayment, c: c.claim.policy.product.line_of_business = health and c.payment_date in r), c: c.amount)\nlet prem = sum(all(PremiumBill, b: b.policy.product.line_of_business = health and b.bill_date in r), b: b.premium_amount)\nif prem = 0 IDR then not_computable("no health premium billed in the period") else round(paid ÷ prem, 0.0001, nearest)','number (position)','1 Dec 2026 10:00 WIB','0.325'),
 ('insurance','I6','stored-sonnet','let period = range(1 Jan 2026, 1 Dec 2026)\nlet paid = sum(all(ClaimPayment, c: c.payment_date in period and c.claim.policy.product.line_of_business = health), c: c.amount)\nlet billed = sum(all(PremiumBill, b: b.bill_date in period and b.policy.product.line_of_business = health), b: b.premium_amount)\nround(paid ÷ billed, 0.0001, nearest)','number (position)','1 Dec 2026 10:00 WIB','0.325'),
 ('insurance','I7','map-sonnet','count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))','number (position)','30 Nov 2026','2'),
 ('insurance','I7','stored-sonnet','count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))','number (position)','30 Nov 2026','2'),
 ('insurance','I7','map-haiku','count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))','number (position)','30 Nov 2026','2'),
 ('insurance','I7','stored-haiku','count(all(Claim, c: c.open and (difference(c.claim_date, T, day) > 30 days)))','number (position)','30 Nov 2026 10:00 WIB','2'),
]

if __name__ == '__main__':
    import sys
    only = sys.argv[1:]
    for n, (dom, q, who, f, t, T, exp) in enumerate(F):
        if only and q not in only:
            continue
        st, det = run(dom, f, t, T, exp, tag='g%d' % n)
        print('%-4s %-14s %-6s | %s' % (q, who, st, det.replace('\n', ' / ')[:400]))
