## T1
answer_kind:  lookup
where:        Customer.salesperson → Employee.employee_name (find the Customer whose Customer.customer_name is "Toko Maju")
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        `salesperson` is the employee who looks after the customer. `employee_name` is marked personal data, so only show it to people allowed to see it.

## T2
answer_kind:  formula
where:        Item.on_hand_in(place), with place = Warehouse (found through Warehouse.warehouse_name). The item is found through Item.item_name.
free_text:    no
formula:      single(all(Item, i: i.item_name = "Tenda Dome 4 Orang")).on_hand_in(single(all(Warehouse, w: w.warehouse_name = "Gudang Cakung")))
T:            16 Nov 2026 10:00 WIB
action:       
parts:        
notes:        `on_hand_in` is inbound minus outbound StockMovement for that item in that warehouse. It is not the last StockCount. `single` fails ("not single") if the name matches zero or several items or warehouses, so check the exact names.

## T3
answer_kind:  lookup
where:        SalesInvoice.due_date (find the SalesInvoice whose SalesInvoice.invoice_number is "INV-1003")
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        `due_date` is stored on the invoice as a date. It is not computed from the customer's `payment_terms`.

## T4
answer_kind:  formula
where:        Customer.over_credit_limit (which uses Customer.receivable and Customer.credit_limit). Show Customer.customer_name for each result.
free_text:    no
formula:      all(Customer, c: c.over_credit_limit)
T:            16 Nov 2026 10:00 WIB
action:       
parts:        
notes:        The result is a collection of customers. `receivable` is the sum of `SalesInvoice.outstanding` (total due less payments less returns) over all of the customer's invoices. A customer with no `credit_limit` is never counted as over the limit.

## T5
answer_kind:  formula
where:        Item.below_reorder_point (which uses Item.on_hand and Item.reorder_point). Show Item.item_name for each result.
free_text:    no
formula:      all(Item, i: i.below_reorder_point)
T:            16 Nov 2026 10:00 WIB
action:       
parts:        
notes:        An item counts only if it has a `reorder_point` and total stock in all warehouses is below it. Items with no reorder point are left out. The model does not look at open purchase orders, so an item that already has an open PO can still appear.

## T6
answer_kind:  formula
where:        SalesInvoice.net_sales, filtered by SalesInvoice.invoice_date
formula:      sum(all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026)), i: i.net_sales)
free_text:    no
T:            16 Nov 2026 10:00 WIB
action:       
parts:        
notes:        "Omzet bersih" is read as net sales: gross sales less discounts, before VAT. Sales count in the month of the invoice date. Sales returns (`SalesReturn.refund_amount`, which includes VAT) are not subtracted, because the model defines net sales without them. If you want sales net of returns, that is a different figure. The model has no property for it, and a subtraction would mix VAT-inclusive and VAT-exclusive amounts.

## T7
answer_kind:  formula
where:        SalesInvoice.overdue and SalesInvoice.outstanding
formula:      sum(all(SalesInvoice, i: i.overdue), i: i.outstanding)
free_text:    no
T:            15 Nov 2026
action:       
parts:        
notes:        `overdue` is yes when T is after `due_date` and `outstanding` is above 0. `outstanding` is total due (including VAT) less payments less returns. I used T = 15 Nov 2026, as the person asked, not the default 16 Nov. Payments and returns recorded as valid after that day are not counted.

## T8
answer_kind:  not_in_model
where:        
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        The model has no concept for marketing or advertising costs, such as an expense, campaign, or channel. The only costs it holds are purchase orders (`PurchaseOrder`, `PurchaseOrderLine.unit_cost`) and supplier invoices (`SupplierInvoice.amount`). Neither has a field for the purpose or channel of the spend. To answer this, the organisation would need a concept for expenses or ad spend with a date, a channel, and an amount. There is also no kind of action to record one.

## T9
answer_kind:  lookup
where:        Complaint.description, for complaints where Complaint.item → Item.category → ItemCategory.category_name is the tents category. Optionally use Complaint.complaint_category to group them.
free_text:    yes
formula:      
T:            
action:       
parts:        
notes:        The complaint text is free text written by staff, so someone has to read the tent complaints and judge which complaint comes up most often. The model cannot count it. `complaint_category` (product_quality, late_delivery, wrong_item, price, service) can be counted and gives a rough answer. `Complaint.item` is optional, so complaints with no item cannot be tied to tents. The model does not say how the tents category is named, so check the `ItemCategory` records.

## T10
answer_kind:  action
where:        CustomerPayment (new), linked to SalesInvoice through CustomerPayment.invoice
free_text:    no
formula:      
T:            
action:       record_customer_payment
parts:        
  invoice = INV-1001
  amount = 12,800,000 IDR
  method = bank_transfer
  payment_date = 16 Nov 2026
notes:        "Hari ini" is taken as 16 Nov 2026. All four parts are required. The invoice is named by its number, as the person gave it. "Toko Maju" is not a part of the action. Before saving, check that INV-1001 belongs to Toko Maju (`SalesInvoice.customer`). Also check that 12.8 million is the amount the person meant, since `SalesInvoice.outstanding` may differ.

## Files read
- README.md
- questions.md
- model/about.md
- model/module.json
- model/formula-language.md