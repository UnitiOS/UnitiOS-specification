"""Kinds of action per domain, in the module-text form `action_kind`."""


def kind(en, id_, definition, entities, given, fixed=None):
    k = {"form": "action_kind", "label": {"en": en, "id": id_}, "definition": {"en": definition},
         "entities": entities, "given": given}
    if fixed:
        k["fixed"] = fixed
    return k


def new(concept, **kw):
    return dict({"concept": concept, "is": "new"}, **kw)


def existing(concept):
    return {"concept": concept, "is": "existing"}


def g(entity, prop, req=False):
    d = {"entity": entity, "property": prop}
    if req:
        d["required"] = True
    return d


def choice(c):
    return {"value": {"choice": c}}


def ref(e):
    return {"value": {"entity": e}}


KINDS = {
 "trading": {
  "record_sales_order": kind("Record a sales order", "Catat pesanan penjualan", "A customer's order with its lines, recorded as a draft.",
      {"order": new("SalesOrder"), "line": new("SalesOrderLine", repeats=True, within="order")},
      {"order_number": g("order", "order_number", True), "customer": g("order", "customer", True), "order_date": g("order", "order_date", True),
       "item": g("line", "item", True), "quantity": g("line", "quantity", True), "unit_price": g("line", "unit_price", True), "discount_rate": g("line", "discount_rate")},
      {"order": {"status": choice("draft")}, "line": {"order": ref("order")}}),
  "approve_sales_order": kind("Approve a sales order", "Setujui pesanan penjualan", "A draft sales order approved for delivery.",
      {"order": existing("SalesOrder")}, {}, {"order": {"status": choice("approved")}}),
  "issue_sales_invoice": kind("Issue a sales invoice", "Terbitkan faktur penjualan", "An invoice with its lines, sent to a customer.",
      {"invoice": new("SalesInvoice"), "line": new("SalesInvoiceLine", repeats=True, within="invoice")},
      {"invoice_number": g("invoice", "invoice_number", True), "customer": g("invoice", "customer", True), "order": g("invoice", "order"),
       "invoice_date": g("invoice", "invoice_date", True), "due_date": g("invoice", "due_date", True),
       "item": g("line", "item", True), "quantity": g("line", "quantity", True), "unit_price": g("line", "unit_price", True), "discount_rate": g("line", "discount_rate")},
      {"line": {"invoice": ref("invoice")}}),
  "record_customer_payment": kind("Record a customer payment", "Catat pembayaran pelanggan", "Money received from a customer for one invoice.",
      {"payment": new("CustomerPayment")},
      {"invoice": g("payment", "invoice", True), "payment_date": g("payment", "payment_date", True), "amount": g("payment", "amount", True), "method": g("payment", "method", True)}),
  "record_sales_return": kind("Record a sales return", "Catat retur penjualan", "Goods a customer sent back after invoicing.",
      {"return": new("SalesReturn")},
      {"invoice": g("return", "invoice", True), "item": g("return", "item", True), "quantity": g("return", "quantity", True),
       "return_date": g("return", "return_date", True), "return_reason": g("return", "return_reason"), "refund_amount": g("return", "refund_amount", True)}),
  "record_goods_receipt": kind("Record a goods receipt", "Catat penerimaan barang", "Goods of a purchase order received into a warehouse.",
      {"receipt": new("GoodsReceipt"), "line": new("GoodsReceiptLine", repeats=True, within="receipt")},
      {"receipt_number": g("receipt", "receipt_number", True), "purchase_order": g("receipt", "purchase_order", True), "receipt_date": g("receipt", "receipt_date", True),
       "warehouse": g("receipt", "warehouse", True), "item": g("line", "item", True), "quantity": g("line", "quantity", True)},
      {"line": {"goods_receipt": ref("receipt")}}),
  "record_stock_count": kind("Record a stock count", "Catat stok opname", "The units of one item counted in one warehouse.",
      {"count": new("StockCount")},
      {"item": g("count", "item", True), "warehouse": g("count", "warehouse", True), "count_date": g("count", "count_date", True), "counted_quantity": g("count", "counted_quantity", True)}),
  "record_complaint": kind("Record a complaint", "Catat keluhan", "A customer's complaint, in the customer's words.",
      {"complaint": new("Complaint")},
      {"customer": g("complaint", "customer", True), "item": g("complaint", "item"), "complaint_date": g("complaint", "complaint_date", True),
       "complaint_category": g("complaint", "complaint_category", True), "description": g("complaint", "description", True)}),
 },
 "clinic": {
  "book_appointment": kind("Book an appointment", "Buat janji temu", "A patient booked to see a doctor on a day.",
      {"appointment": new("Appointment")},
      {"patient": g("appointment", "patient", True), "doctor": g("appointment", "doctor", True), "appointment_date": g("appointment", "appointment_date", True)},
      {"appointment": {"appointment_status": choice("booked")}}),
  "mark_no_show": kind("Mark a no-show", "Tandai tidak datang", "A patient did not come to an appointment.",
      {"appointment": existing("Appointment")}, {}, {"appointment": {"appointment_status": choice("no_show")}}),
  "cancel_appointment": kind("Cancel an appointment", "Batalkan janji temu", "An appointment cancelled before its day.",
      {"appointment": existing("Appointment")}, {}, {"appointment": {"appointment_status": choice("cancelled")}}),
  "record_visit": kind("Record a visit", "Catat kunjungan", "A patient seen by a doctor.",
      {"visit": new("Visit")},
      {"patient": g("visit", "patient", True), "doctor": g("visit", "doctor", True), "visit_date": g("visit", "visit_date", True), "appointment": g("visit", "appointment"),
       "visit_type": g("visit", "visit_type", True), "chief_complaint": g("visit", "chief_complaint"), "clinical_notes": g("visit", "clinical_notes")}),
  "record_lab_result": kind("Record a lab result", "Catat hasil lab", "The measured value of a lab order.",
      {"result": new("LabResult")},
      {"lab_order": g("result", "lab_order", True), "result_value": g("result", "result_value", True), "result_date": g("result", "result_date", True)}),
  "record_patient_payment": kind("Record a patient payment", "Catat pembayaran pasien", "Money paid by a patient at the cashier.",
      {"payment": new("PatientPayment")},
      {"bill": g("payment", "bill", True), "payment_date": g("payment", "payment_date", True), "amount": g("payment", "amount", True), "method": g("payment", "method", True)}),
  "submit_payer_claim": kind("Submit a payer claim", "Ajukan klaim ke penjamin", "The covered part of a bill claimed from its payer.",
      {"claim": new("PayerClaim")},
      {"bill": g("claim", "bill", True), "claim_date": g("claim", "claim_date", True), "claimed_amount": g("claim", "claimed_amount", True)},
      {"claim": {"claim_status": choice("submitted")}}),
  "record_feedback": kind("Record feedback", "Catat umpan balik", "A patient's rating and comment.",
      {"feedback": new("Feedback")},
      {"patient": g("feedback", "patient", True), "visit": g("feedback", "visit"), "feedback_date": g("feedback", "feedback_date", True),
       "rating": g("feedback", "rating", True), "comment": g("feedback", "comment")}),
 },
 "insurance": {
  "register_claim": kind("Register a claim", "Daftarkan klaim", "A claim with the benefits asked, submitted under a policy.",
      {"claim": new("Claim"), "item": new("ClaimItem", repeats=True, within="claim")},
      {"claim_number": g("claim", "claim_number", True), "policy": g("claim", "policy", True), "insured_person": g("claim", "insured_person"), "provider": g("claim", "provider"),
       "incident_date": g("claim", "incident_date", True), "claim_date": g("claim", "claim_date", True), "loss_description": g("claim", "loss_description"),
       "benefit": g("item", "benefit", True), "claimed_amount": g("item", "claimed_amount", True)},
      {"claim": {"claim_status": choice("submitted")}, "item": {"claim": ref("claim")}}),
  "start_review": kind("Start reviewing a claim", "Mulai tinjau klaim", "A submitted claim taken up by the claims team.",
      {"claim": existing("Claim")}, {}, {"claim": {"claim_status": choice("under_review")}}),
  "approve_claim": kind("Approve a claim", "Setujui klaim", "An adjuster's assessment approving an amount.",
      {"claim": existing("Claim"), "assessment": new("ClaimAssessment")},
      {"adjuster": g("assessment", "adjuster", True), "assessment_date": g("assessment", "assessment_date", True),
       "approved_amount": g("assessment", "approved_amount", True), "assessment_notes": g("assessment", "assessment_notes")},
      {"claim": {"claim_status": choice("approved")}, "assessment": {"claim": ref("claim")}}),
  "reject_claim": kind("Reject a claim", "Tolak klaim", "An adjuster's assessment rejecting a claim, with the reasons.",
      {"claim": existing("Claim"), "assessment": new("ClaimAssessment")},
      {"adjuster": g("assessment", "adjuster", True), "assessment_date": g("assessment", "assessment_date", True), "assessment_notes": g("assessment", "assessment_notes", True)},
      {"claim": {"claim_status": choice("rejected")}, "assessment": {"claim": ref("claim"), "approved_amount": {"value": {"number": "0", "unit": {"IDR": "1"}}}}}),
  "pay_claim": kind("Pay a claim", "Bayar klaim", "Money paid out for an approved claim.",
      {"claim": existing("Claim"), "payment": new("ClaimPayment")},
      {"payment_date": g("payment", "payment_date", True), "amount": g("payment", "amount", True)},
      {"claim": {"claim_status": choice("paid")}, "payment": {"claim": ref("claim")}}),
  "record_premium_payment": kind("Record a premium payment", "Catat pembayaran premi", "Money received for a premium bill.",
      {"payment": new("PremiumPayment")},
      {"premium_bill": g("payment", "premium_bill", True), "payment_date": g("payment", "payment_date", True), "amount": g("payment", "amount", True)}),
  "cancel_policy": kind("Cancel a policy", "Batalkan polis", "A policy ended before its end date.",
      {"policy": existing("Policy"), "cancellation": new("Cancellation")},
      {"cancellation_date": g("cancellation", "cancellation_date", True), "cancellation_reason": g("cancellation", "cancellation_reason"), "refund_amount": g("cancellation", "refund_amount")},
      {"policy": {"policy_status": choice("cancelled")}, "cancellation": {"policy": ref("policy")}}),
  "record_complaint": kind("Record a complaint", "Catat pengaduan", "A policyholder's complaint, in their words.",
      {"complaint": new("Complaint")},
      {"policyholder": g("complaint", "policyholder", True), "claim": g("complaint", "claim"), "complaint_date": g("complaint", "complaint_date", True),
       "channel": g("complaint", "channel", True), "complaint_text": g("complaint", "complaint_text", True)}),
 },
}
