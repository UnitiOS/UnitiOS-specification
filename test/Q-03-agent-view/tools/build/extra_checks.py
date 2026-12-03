from run_formula import run
X = [
 ('insurance','I5 map-sonnet','all(Policyholder, h: sum(all(PremiumBill, b: b.policy.policyholder = h and b.due_date < T), b: b.premium_amount) − sum(all(PremiumPayment, p: p.premium_bill.policy.policyholder = h and p.premium_bill.due_date < T), p: p.amount) > 0 IDR)','reference Policyholder, many','1 Dec 2026 10:00 WIB','[]'),
 ('insurance','I5 stored-sonnet','all(Policyholder, h:\n  any_match(all(PremiumBill, b: b.policy.policyholder = h and b.due_date + 1 day ≤ T),\n    b: b.premium_amount > sum(all(PremiumPayment, p: p.premium_bill = b), p: p.amount)))','reference Policyholder, many','1 Dec 2026 10:00 WIB','[]'),
 ('insurance','I5 map-haiku','let overdue = all(PremiumBill, b: b.due_date < T and sum(all(PremiumPayment, p: p.premium_bill = b), p: p.amount) < b.premium_amount)\neach(overdue, b: b.policy.policyholder.holder_name)','text, many','1 Dec 2026 10:00 WIB','[]'),
 ('trading','T2 stored-sonnet','single(all(Item, i: i.item_name = "Tenda Dome 4 Orang")).on_hand_in(single(all(Warehouse, w: w.warehouse_name = "Gudang Cakung")))','number (position)','16 Nov 2026 10:00 WIB','0'),
 ('trading','T2 map-haiku','let item = single(all(Item, i: i.item_name = "Tenda Dome 4 Orang"))\nlet place = single(all(Warehouse, w: w.warehouse_name = "Gudang Cakung"))\nitem.on_hand_in(place)','number (position)','16 Nov 2026 10:00 WIB','0'),
]
for n, (dom, who, f, t, T, exp) in enumerate(X):
    st, det = run(dom, f, t, T, exp, tag='x%d' % n)
    print('%-18s %-8s | %s' % (who, st, det.replace('\n', ' / ')[:350]))
