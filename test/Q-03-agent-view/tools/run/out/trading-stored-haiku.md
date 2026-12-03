## T1
```
answer_kind:  lookup
where:        SalesInvoice.customer... (see below)
```
Correction: for T1 the path starts at the customer, not an invoice.

```
## T1
answer_kind:  lookup
where:        Customer.customer_name ("Toko Maju") → Customer.salesperson → Employee.employee_name
free_text:    no
notes:        Salesperson is a required property of Customer. Employee.employee_name is marked personal: true, so treat the name as personal data.
```

## T2
```
## T2
answer_kind:  formula
where:        Item.item_name ("Tenda Dome 4 Orang"), Warehouse.warehouse_name ("Gudang Cakung"), Item.on_hand_in(place)
free_text:    no
formula:
  let w = single(all(Warehouse, x: x.warehouse_name = "Gudang Cakung"))
  let i = single(all(Item, x: x.item_name = "Tenda Dome 4 Orang"))
  i.on_hand_in(w)
T:            16 Nov 2026 10:00 WIB
notes:        on_hand_in counts inbound minus outbound StockMovement quantities for this item in this warehouse. The model has no uniqueness rule on item_name or warehouse_name. If either name matches zero or several records, single() is not computable, so check the names in the data.
```

## T3
```
## T3
answer_kind:  lookup
where:        SalesInvoice.invoice_number ("INV-1003") → SalesInvoice.due_date
free_text:    no
notes:        The model has no uniqueness rule on invoice_number. If INV-1003 is not found, the answer is empty.
```

## T4
```
## T4
answer_kind:  formula
where:        Customer.over_credit_limit (uses Customer.receivable and Customer.credit_limit)
free_text:    no
formula:
  all(Customer, x: x.over_credit_limit)
T:            16 Nov 2026 10:00 WIB
notes:        "Plafon" is read as Customer.credit_limit, and "piutang" as Customer.receivable (sum of outstanding on all the customer's invoices). over_credit_limit is no for customers without a credit limit, so they are not listed.
```

## T5
```
## T5
answer_kind:  formula
where:        Item.below_reorder_point (uses Item.on_hand and Item.reorder_point)
free_text:    no
formula:
  all(Item, x: x.below_reorder_point)
T:            16 Nov 2026 10:00 WIB
notes:        "Harus di-PO ulang" is read as on hand below reorder point, with on hand across all warehouses. Items without a reorder point are not listed.
```

## T6
```
## T6
answer_kind:  formula
where:        SalesInvoice.net_sales (from SalesInvoice.invoice_date), via SalesInvoiceLine.gross_amount, discount_amount
free_text:    no
formula:
  let period = range(1 Oct 2026, 1 Nov 2026)
  sum(all(SalesInvoice, i: i.invoice_date in period), i: i.net_sales)
T:            16 Nov 2026 10:00 WIB
notes:        Net sales is gross less discounts, before VAT, as the model defines it. Sales are counted in the month of invoice_date. Sales returns are not deducted, because SalesInvoice.net_sales does not deduct them. If the person means returns-adjusted revenue, the model has no property for that. Figures are before VAT.
```

## T7
```
## T7
answer_kind:  formula
where:        SalesInvoice.overdue (uses SalesInvoice.due_date and SalesInvoice.outstanding)
free_text:    no
formula:
  sum(all(SalesInvoice, i: i.overdue), i: i.outstanding)
T:            15 Nov 2026
notes:        "Piutang lewat jatuh tempo" is read as the outstanding amount on invoices whose due date has passed and that still owe money. The question's date is used as T, not the default 16 Nov.
```

## T8
```
## T8
answer_kind:  not_in_model
where:        none
free_text:    no
notes:        The model has no advertising or marketing-expense concept, and no expense concept at all. SupplierInvoice covers bills from suppliers for purchase orders, but the model does not say which supplier or purchase is advertising, so it cannot be used to find Instagram ad spend. To answer this, the organisation would need to add an expense concept with a category (for example advertising) and a channel (for example Instagram). "Last month" would be October 2026 relative to 16 Nov 2026.
```

## T9
```
## T9
answer_kind:  formula
where:        Complaint.item → Item.category → ItemCategory.category_name; Complaint.complaint_category
free_text:    no
formula:
  let tenda = all(Complaint, c: exists(c.item) and c.item.category.category_name = "Tenda")
  each(group(tenda, by: c: c.complaint_category), g: {kategori: g.key, jumlah: count(g.members)})
T:            16 Nov 2026 10:00 WIB
notes:        "Soal tenda" is read as complaints whose item is in the tent category. The category name "Tenda" is my assumption and must match ItemCategory.category_name in the data. The result gives the number of complaints per complaint category; the most frequent is the row with the largest jumlah. Complaints with no item are not counted. Complaint.description is free text and may also mention tents. The model cannot count that reliably, so it is not included.
```

## T10
```
## T10
answer_kind:  action
where:        Complaint: none. Action: record_customer_payment (PaymentMethod.bank_transfer)
free_text:    no
action:       record_customer_payment
parts:
  amount = 12,800,000 IDR
  invoice = INV-1001
  method = bank_transfer
  payment_date = 16 Nov 2026
notes:        "12,8 juta" is read as 12,800,000 IDR. "Hari ini" is read as 16 Nov 2026, the date given for these questions. The system date is 2 Dec 2026, so confirm the payment date before recording. The action has no customer part, so check that INV-1001 belongs to Toko Maju before recording. Nothing has been written.
```

## Files read
- README.md
- model/about.md
- model/module.json (read in full, in three parts)
- model/formula-language.md
- questions.md