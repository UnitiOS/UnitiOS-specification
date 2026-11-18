# Checks 2

```uniti
module check/stock@v1

concept Item
concept Receipt
concept Invoice
property issued : number (position)
property item : reference Item
property received : date
property quantity : number (position)
property unit_cost : number (money, position)
property due : date
property amount : number (money, position)
property paid : number (money, position)

applies to Item:
  issued       required

applies to Receipt:
  item         required
  received     required
  quantity     required
  unit_cost    required

applies to Invoice:
  due          required
  amount       required
  paid

computed Item.fifo : number (money, increase), closed:
  fold(all(Receipt, r: r.item = this), order_by: r: r.received,
       initial: {left: this.issued, cost: 0 IDR},
       step: (s, r): {left: s.left − min(s.left, r.quantity),
                    cost: s.cost + min(s.left, r.quantity) × r.unit_cost}).cost

computed Invoice.outstanding : number (money, position), closed:
  if exists(this.paid) then this.amount − this.paid else this.amount

computed Invoice.days_overdue : number (duration, position), closed:
  if this.outstanding > 0 IDR and T ≥ this.due + 1 day
  then floor_multiple(difference(this.due, T, day), of: 1 day)
  else 0 day

computed Invoice.first : yes_no, closed:
  this.days_overdue ≥ 1 day

example fifo_ex
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        recorded 6 Oct 2026 10:00
    tent type Item valid 1 Oct 2026
    tent issued 15 valid 6 Oct 2026
    r1 type Receipt valid 1 Oct 2026
    r1 item tent valid 1 Oct 2026
    r1 received 1 Oct 2026 valid 1 Oct 2026
    r1 quantity 10 valid 1 Oct 2026
    r1 unit_cost 100 IDR valid 1 Oct 2026
    r2 type Receipt valid 5 Oct 2026
    r2 item tent valid 5 Oct 2026
    r2 received 5 Oct 2026 valid 5 Oct 2026
    r2 quantity 10 valid 5 Oct 2026
    r2 unit_cost 120 IDR valid 5 Oct 2026
    r3 type Receipt valid 5 Oct 2026
    r3 item tent valid 5 Oct 2026
    r3 received 5 Oct 2026 valid 5 Oct 2026
    r3 quantity 10 valid 5 Oct 2026
    r3 unit_cost 150 IDR valid 5 Oct 2026
  ask          tent.fifo   T: 7 Oct 2026   R: 7 Oct 2026
  result       1,600 IDR

example first_yes
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        recorded 20 Oct 2026 09:00
    inv1 type Invoice valid 1 Oct 2026
    inv1 due 31 Oct 2026 valid 1 Oct 2026
    inv1 amount 1,000,000 IDR valid 1 Oct 2026
  ask          inv1.first   T: 1 Nov 2026 00:00   R: 1 Nov 2026 00:00
  result       yes

example first_no
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        as in first_yes
  ask          inv1.first   T: 31 Oct 2026 23:59:59   R: 31 Oct 2026 23:59:59
  result       no
```
