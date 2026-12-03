## T1
answer_kind:  lookup
where:        Customer.salesperson → Employee.employee_name (start from the Customer whose Customer.customer_name is "Toko Maju")
free_text:    no
notes:        Customer.salesperson is required, so every customer has one. Employee.employee_name is personal data.

## T2
answer_kind:  lookup
where:        Item.on_hand_in(place) → Item.item_name = "Tenda Dome 4 Orang", with place = the Warehouse whose Warehouse.warehouse_name is "Gudang Cakung"
free_text:    no
notes:        This is a computed property: inbound minus outbound StockMovement for that item in that warehouse, as of T (16 Nov 2026, 10:00 WIB). It is computed from movements, not read from the latest StockCount. The two can differ if a count was not followed by a correcting movement.

## T3
answer_kind:  lookup
where:        SalesInvoice.due_date (the SalesInvoice whose SalesInvoice.invoice_number is "INV-1003")
free_text:    no
notes:        due_date is a recorded date property, not a computed one. The customer's Customer.payment_terms is the term it was based on.

## T4
answer_kind:  formula
where:        Customer.over_credit_limit (which uses Customer.receivable and Customer.credit_limit)
free_text:    no
formula:      all(Customer, c: c.over_credit_limit)
T:            16 Nov 2026 10:00 WIB
notes:        The result is the set of customers. Read Customer.customer_name for each to get the names. over_credit_limit is "no" for customers without a credit_limit, because the rule checks exists(credit_limit). Receivable is outstanding on all of a customer's invoices, whether or not they are due.

## T5
answer_kind:  formula
where:        Item.below_reorder_point (which uses Item.on_hand and Item.reorder_point)
free_text:    no
formula:      all(Item, i: i.below_reorder_point)
T:            16 Nov 2026 10:00 WIB
notes:        The result is the set of items. Read Item.item_name or Item.sku for each. Items with no reorder_point are left out. Stock is counted across all warehouses (on_hand). The model has no field for POs already placed, so an item that already has an open PurchaseOrder will still appear.

## T6
answer_kind:  formula
where:        SalesInvoice.net_sales, filtered by SalesInvoice.invoice_date
free_text:    no
formula:      let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))
              if count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)
T:            16 Nov 2026 10:00 WIB
notes:        I read "omzet bersih" as net sales: gross sales less discounts, before VAT. The model says the company's sales figures are net sales, counted in the month of the invoice date. SalesReturn refunds are not subtracted, because net_sales does not include them. If the person wants returns taken off as well, they should say so. That would need the sum of SalesReturn.refund_amount for invoices in the month, subtracted separately.

## T7
answer_kind:  formula
where:        SalesInvoice.overdue and SalesInvoice.outstanding
free_text:    no
formula:      let k = all(SalesInvoice, i: i.overdue)
              if count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)
T:            15 Nov 2026
notes:        The question names a day, so T is 15 Nov 2026, not the default 16 Nov. overdue is true when T is after due_date and outstanding is above 0. An invoice due on 15 Nov is therefore not yet overdue on 15 Nov. The sum is after payments and returns, and includes VAT. The model keeps only current payments, not payments by date, so payments dated after 15 Nov would also reduce the figure unless they are filtered out.

## T8
answer_kind:  not_in_model
where:        —
free_text:    no
notes:        The model has no concept for marketing or advertising expenses, and none for any operating cost. The only money concepts are sales, customer payments, returns, purchases and supplier invoices and payments. Instagram ad cost for last month (October 2026) cannot be answered or computed here. Recording it would need a new concept, such as an expense with a channel, an amount and a date. There is also no kind of action to record it. I did not treat SupplierInvoice or SupplierPayment as a substitute, because they relate to purchases of goods, not advertising.

## T9
answer_kind:  lookup
where:        Complaint.description (read as free text), for complaints where Complaint.item → Item.category → ItemCategory.category_name is the tents category
free_text:    yes
notes:        The answer has to be read from the Complaint.description text of those complaints, then judged by a person to see which complaint appears most often. It is not computed. Complaint.complaint_category (product_quality, late_delivery, wrong_item, price, service) is a choice that staff pick, and it can give a rough count by group. It does not give the specific complaint in the customer's words. Complaints with no item recorded (item is optional) cannot be linked to tents. I could not check how the tents category is named in ItemCategory.category_name, because I only have the model.

## T10
answer_kind:  action
where:        CustomerPayment (created by record_customer_payment)
free_text:    no
action:       record_customer_payment
parts:        invoice = INV-1001
              payment_date = 16 Nov 2026
              amount = 12,800,000 IDR
              method = bank_transfer
notes:        "Hari ini" is the default question day, 16 Nov 2026. Toko Maju is not a part of the action. The payment is linked only through the invoice, so INV-1001 should belong to Toko Maju. The model cannot check this here. The amount is read as 12,8 juta = 12,800,000 IDR, and "transfer" maps to bank_transfer. If the amount is more than INV-1001's outstanding, the outstanding will go negative.

## Files read
- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Customer.md
- model/cards/Item.md
- model/cards/SalesInvoice.md
- model/cards/Employee.md
- model/cards/CustomerPayment.md
- model/cards/Complaint.md