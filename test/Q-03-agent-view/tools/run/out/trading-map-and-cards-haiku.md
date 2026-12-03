## T1
```
answer_kind:  lookup
where:        Customer.customer_name = "Toko Maju" → Customer.salesperson → Employee.employee_name
free_text:    no
notes:        Customers have no unique identifier in the model, so this assumes one customer named "Toko Maju". If there are several, the lookup must be narrowed by city or customer type (Customer.city, Customer.customer_name). Customer.salesperson is optional in the card's "applies to" list only as "required", so it should always be set.
```

## T2
```
answer_kind:  formula
where:        Item.on_hand_in(place) (Item named "Tenda Dome 4 Orang", Warehouse named "Gudang Cakung")
free_text:    no
formula:
let item = single(all(Item, i: i.item_name = "Tenda Dome 4 Orang"))
let place = single(all(Warehouse, w: w.warehouse_name = "Gudang Cakung"))
item.on_hand_in(place)
T:            16 Nov 2026 10:00 WIB
notes:        Stock is inbound minus outbound StockMovement quantities for that item in that warehouse. The model has no "current" stock beyond this, so the result is as of T. `single` returns "not computable" if the item name or warehouse name matches more than one entity, or none. Item names are not unique in the model, so check the result. The warehouse name "Gudang Cakung" is assumed; the actual name in the data may differ.
```

## T3
```
answer_kind:  lookup
where:        SalesInvoice.invoice_number = "INV-1003" → SalesInvoice.due_date
free_text:    no
notes:        due_date is a stored property ("the last day for paying an invoice"). The model does not compute it from Customer.payment_terms, so if it is empty for this invoice the model does not hold the answer.
```

## T4
```
answer_kind:  formula
where:        Customer.over_credit_limit (Customer.customer_name, over Customer.credit_limit)
free_text:    no
formula:
each(all(Customer, c: c.over_credit_limit), c: c.customer_name)
T:            16 Nov 2026 10:00 WIB
notes:        Customer.over_credit_limit is yes when receivable > credit_limit. Receivable is the sum of outstanding on all invoices, including invoices not yet due. Customers with no credit limit are not included. A customer exactly at its limit is not included ("above" the limit).
```

## T5
```
answer_kind:  formula
where:        Item.below_reorder_point (Item.item_name)
free_text:    no
formula:
each(all(Item, i: i.below_reorder_point), i: i.item_name)
T:            16 Nov 2026 10:00 WIB
notes:        "Below reorder point" means on hand (all warehouses) is below Item.reorder_point. Items with no reorder point are not included. The model has no open-PO quantity, so an item already on order still appears in the list.
```

## T6
```
answer_kind:  formula
where:        SalesInvoice.invoice_date (in October 2026) → SalesInvoice.net_sales
free_text:    no
formula:
let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))
if count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)
T:            16 Nov 2026 10:00 WIB
notes:        "Omzet bersih" is taken as net sales, which the model defines as the company's sales figure: gross sales less discounts, before VAT. Sales count in the month of invoice_date. SalesReturn amounts are not deducted here; they are in SalesInvoice.amount_returned. If the business wants returns netted off, that is a separate calculation.
```

## T7
```
answer_kind:  formula
where:        SalesInvoice.overdue (SalesInvoice.outstanding)
free_text:    no
formula:
let k = all(SalesInvoice, i: i.overdue)
if count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)
T:            15 Nov 2026
notes:        Overdue is "T > due_date and outstanding > 0", so an invoice due on 15 Nov is not overdue on 15 Nov. The amount is the outstanding balance (total due less payments and returns), not the invoice total. T is given as the day; if a time of day is preferred, use 15 Nov 2026 00:00 WIB, which gives the same result.
```

## T8
```
answer_kind:  not_in_model
where:        none
free_text:    no
notes:        The model has no concept for advertising or any other operating expense (Instagram ads, marketing spend). It covers sales, purchasing, stock, customer and supplier payments, complaints, and staff. SupplierInvoice bills only relate to purchase orders for goods, so an ad bill would not be identifiable as one. To answer this, the company needs an expense concept (for example, Expense with an amount, date, and category) in the model.
```

## T9
```
answer_kind:  formula
where:        Complaint.item → Item.category → ItemCategory.category_name ("Tenda"); grouped by Complaint.complaint_category
free_text:    yes
formula:
let k = all(Complaint, c: exists(c.item) and c.item.category.category_name = "Tenda")
each(group(k, by: c: c.complaint_category), g: {complaint_category: g.key, complaints: count(g.members)})
T:            16 Nov 2026 10:00 WIB
notes:        The counts are by complaint category, which is a closed choice (product_quality, late_delivery, wrong_item, price, service). The real content of the complaints is in Complaint.description, which is free text and must be read: use each(k, c: c.description) to list the texts. Complaints with no item, or whose item is not in a category named "Tenda", are excluded. The category name "Tenda" is assumed; the actual ItemCategory name may differ. A complaint that is about a tent but has no Item linked will not be counted, so the description should also be checked.
```

## T10
```
answer_kind:  action
where:        CustomerPayment.invoice → SalesInvoice.invoice_number = "INV-1001"
free_text:    no
action:       record_customer_payment
parts:
  invoice = INV-1001
  payment_date = 16 Nov 2026
  amount = 12,800,000 IDR
  method = bank_transfer
notes:        Not written; this is the entry to record. "Toko Maju" has no part in this action, because the invoice identifies the customer. Before recording, check that INV-1001 belongs to Toko Maju (SalesInvoice.customer). Check that 12,800,000 IDR does not exceed SalesInvoice.outstanding for INV-1001; otherwise the payment overpays the invoice. The model does not stop an overpayment. "Hari ini" is taken as 16 Nov 2026.
```

## Files read

- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Branch.md
- model/cards/Company.md
- model/cards/Warehouse.md
- model/cards/Customer.md
- model/cards/Employee.md
- model/cards/ItemCategory.md
- model/cards/Supplier.md
- model/cards/Delivery.md
- model/cards/Item.md
- model/cards/SalesOrder.md
- model/cards/SalesOrderLine.md
- model/cards/CustomerPayment.md
- model/cards/SalesInvoice.md
- model/cards/SalesInvoiceLine.md
- model/cards/SalesReturn.md
- model/cards/GoodsReceipt.md
- model/cards/GoodsReceiptLine.md
- model/cards/PurchaseOrder.md
- model/cards/PurchaseOrderLine.md
- model/cards/SupplierInvoice.md
- model/cards/SupplierPayment.md
- model/cards/StockMovement.md
- model/cards/StockCount.md
- model/cards/Complaint.md