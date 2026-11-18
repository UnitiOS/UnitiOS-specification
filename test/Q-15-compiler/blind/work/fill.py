import json, copy, os, glob
BASE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# ---------- helpers ----------
def name(n): return {"op": "name", "name": n}
def V(node): return {"value": node}
def val(v): return {"op": "value", "value": v}
def num(n, unit=None):
    d = {"number": n}
    if unit: d["unit"] = unit
    return d
IDR = {"IDR": "1"}
def txt(t): return {"text": t}
def ent(e): return {"entity": e}
def ch(c): return {"choice": c}
def con(c): return {"concept": c}
def fact(e, p, v, **mark):
    d = {"entity": e, "property": p, "value": v}
    d.update({k: True for k in mark})
    return d
def rec(*facts): return {"recorded": list(facts)}
VIS = {"visible": True}
CLO = {"closed": True}
DIRECT = {"direct": True}
PROP = {"proposal": True}
def refused(*r): return {"refused": sorted(r)}
EMPTY = {"empty": True}
YES = V(val({"yes_no": True}))

A = {}  # (group, file) -> {example: [answers in walk order]}
def put(group, f, ex, *answers):
    A.setdefault((group, f), {})[ex] = list(answers)

# ================= system =================
put("system", "demo.team@v1.json", "a_lead_learned_later",
    rec(fact("support", "lead", ent("budi"))),
    V(name("budi")), V(name("citra")))
put("system", "demo.team@v1.json", "an_empty_roster",
    rec(fact("support", "members", ent("ana"), ended=1)))
put("system", "demo.team@v1.json", "never_a_member",
    rec(fact("support", "members", ent("budi"), retracted=1)),
    V({"op": "list", "members": [name("ana")]}))
put("system", "demo.team@v1.json", "the_lead_steps_down",
    rec(fact("support", "lead", ent("ana"), ended=1)),
    EMPTY)
put("system", "demo.team@v1.json", "two_join_at_once",
    rec(fact("support", "members", ent("budi"), added=1),
        fact("support", "members", ent("citra"), added=1)))
put("system", "demo.config@v1.json", "limit_lowered",
    rec(fact("nusantara", "approval_limit", num("5000000", IDR))))
put("system", "demo.payments@v1.json", "payment_of_a_known_customer",
    rec(fact("p1", "type", con("Payment")),
        fact("p1", "amount", num("15000", IDR)),
        fact("p1", "customer", ent("budi")),
        fact("p1", "invoice", ent("inv_7"))))
put("system", "demo.registry@v1.json", "a_company_is_registered",
    rec(fact("c1", "type", con("Organization")),
        fact("c1", "name", txt("Toko Maju")),
        fact("c1", "tax_number", txt("01.234.567"))))
put("system", "demo.registry@v1.json", "a_person_is_registered",
    rec(fact("p1", "type", con("Person")),
        fact("p1", "name", txt("Rina")),
        fact("p1", "birth_date", {"date": "1990-05-01"})))
put("system", "demo.registry@v1.json", "approved_two_hours_later",
    rec(fact("po1", "status", ch("approved")),
        fact("po1", "approved_by", ent("eva"))),
    V(name("draft")), V(name("approved")))
put("system", "demo.registry@v1.json", "toko_maju_recorded_twice",
    {"accepted": True},
    V(name("a")), V(val(txt("01.234.567"))))
put("system", "demo.restaurant@v1.json", "burger_with_two_extras",
    rec(fact("t4", "type", con("TableOrder")),
        fact("t4", "table", ent("table_4")),
        fact("a", "type", con("OrderLine")),
        fact("a", "dish", ent("burger")),
        fact("a", "quantity", num("1")),
        fact("a", "order", ent("t4")),
        fact("b", "type", con("OrderLine")),
        fact("b", "dish", ent("iced_tea")),
        fact("b", "quantity", num("2")),
        fact("b", "order", ent("t4")),
        fact("a1", "type", con("LineExtra")),
        fact("a1", "option", ch("no_onion")),
        fact("a1", "line", ent("a")),
        fact("a2", "type", con("LineExtra")),
        fact("a2", "option", ch("extra_cheese")),
        fact("a2", "line", ent("a"))))
put("system", "demo.sales@v1.json", "approve_a_cancelled_order",
    rec(fact("o2", "status", ch("approved"))))
put("system", "demo.work@v1.json", "ana_joins_the_team",
    rec(fact("support", "members", ent("ana"), added=1)))
put("system", "demo.work@v1.json", "three_shipments_delivered",
    rec(fact("s1", "status", ch("delivered")),
        fact("s1", "received_by", txt("Rina")),
        fact("s2", "status", ch("delivered")),
        fact("s3", "status", ch("delivered")),
        fact("s3", "received_by", txt("front desk"))))

# ================= rules =================
put("rules", "demo.approval@v1.json", "agent_for_a_director", {"accepted": True})
put("rules", "demo.approval@v1.json", "approved_through_the_general_door",
    {"rejected_by": "approved_only_through_its_kind", "entity": "o1", "at": "2026-10-12"})
put("rules", "demo.documents@v1.json", "cut_beyond_the_text",
    {"not_computable": "outside the domain of the function"})
put("rules", "demo.documents@v1.json", "reference_of_an_export", YES)
put("rules", "demo.geo@v1.json", "distance_between_two_depots", V(val(num("667.3", {"km": "1"}))))
put("rules", "demo.geo@v1.json", "side_not_exact", V(val(num("1.41", {"m": "1"}))))
put("rules", "demo.growth@v1.json", "continuous_interest", V(val(num("16487212", IDR))))
put("rules", "demo.loan@v1.json", "limit_of_steps_reached", {"not_computable": "limit of steps reached"})
put("rules", "demo.loan@v1.json", "rate_of_a_loan", V(val(num("0.012042"))))
put("rules", "demo.stock@v1.json", "first_in_first_out", V(val(num("1600", IDR))))
put("rules", "demo.stock@v1.json", "several_receipts_on_a_day", V(val(num("1"))))

# ================= reactions =================
put("reactions", "demo.dunning@v1.json", "payment_learned_after_the_reminder",
    [{"reaction": "first_reminder", "entity": "inv1", "at": "2026-11-01"}], [], [])
put("reactions", "demo.pricing@v1.json", "margin_stays_above", [])
put("reactions", "demo.reorder@v1.json", "two_points_of_one_supplier",
    [], [], [],
    [{"reaction": "reorder", "key": {"entity": "nusa_tents"}, "members": [
        {"entity": "tents_jakarta", "at": "2026-10-12T08:01:00+07:00"},
        {"entity": "stoves_jakarta", "at": "2026-10-12T08:07:00+07:00"}]},
     {"reaction": "reorder", "key": {"entity": "lumen"}, "members": [
        {"entity": "lamps_jakarta", "at": "2026-10-12T08:09:00+07:00"}]}])
put("reactions", "demo.ward@v1.json", "reminder_one_hour_before",
    [], [{"reaction": "appointment_reminder", "entity": "visit", "at": "2026-10-13T09:00:00+07:00"}], [])

# ================= mappings =================
put("mappings", "demo.courier@v1.json", "a_code_not_in_the_table",
    {"call": {"mapping": "courier_status", "number": "9003", "action_kind": "report_shipment_status",
              "actor": "courier_system", "valid": "2026-11-03T16:45:10+07:00",
              "entities": {"shipment": [{"id": "shipment_1", "given": {"status": ch("to_be_checked")}}]}}})
put("mappings", "demo.courier@v1.json", "a_return_reported",
    {"call": {"mapping": "courier_status", "number": "9002", "action_kind": "report_shipment_status",
              "actor": "courier_system", "valid": "2026-11-04T09:05:00+07:00",
              "entities": {"shipment": [{"id": "shipment_1", "given": {"status": ch("returned")}}]}}})
put("mappings", "demo.reminder@v1.json", "a_reminder_after_a_part_payment",
    {"recipient": "ana", "address": txt("ana@toko.example"),
     "fields": {"subject": txt("Reminder: invoice INV-9"),
                "body": txt("Invoice INV-9 of 300000 IDR was due on 2026-10-25.")}})
put("mappings", "demo.reminder@v1.json", "a_statement_lists_the_overdue_invoices",
    {"recipient": "ana", "address": txt("ana@toko.example"),
     "fields": {"subject": txt("Overdue invoices"), "body": txt("INV-7, INV-9")}})
put("mappings", "demo.shop@v1.json", "a_line_without_a_quantity", {"rejected": "field_missing"})
prices = ["10000", "20000.5", "30000", "40000.5", "50000", "60000.5", "70000", "80000.5",
          "90000", "100000.5", "110000", "120000.5"]
lines = []
for i in range(12):
    lines.append({"id": "line_%02d" % (i + 1),
                  "given": {"item": ent("item_%02d" % (i + 1)),
                            "quantity": num(str(i + 1)),
                            "unit_price": num(prices[i], IDR)}})
put("mappings", "demo.shop@v1.json", "an_order_of_twelve_lines",
    {"call": {"mapping": "shop_order_received", "number": "msg_501", "action_kind": "record_shop_order",
              "actor": "shop_system", "valid": "2026-11-06T08:15:00+07:00",
              "entities": {"customer": [{"id": "sari"}],
                           "order": [{"id": "so_1001", "given": {"order_number": txt("SO-1001")}}],
                           "line": lines}}})
put("mappings", "demo.shop@v1.json", "two_items_share_a_sku", {"rejected": "several_entities"})
put("mappings", "demo.stripe@v1.json", "a_payment_for_an_unknown_invoice", {"rejected": "entity_not_found"})
put("mappings", "demo.stripe@v1.json", "a_payment_with_cents",
    {"call": {"mapping": "stripe_payment_received", "number": "evt_2", "action_kind": "record_payment",
              "actor": "stripe_system", "valid": "2026-11-02T10:00:05+07:00",
              "entities": {"payment": [{"id": "the_payment", "given": {"amount": num("15000.05", IDR)}}],
                           "invoice": [{"id": "inv7"}]}}})
put("mappings", "demo.stripe@v1.json", "stripe_answers_with_its_number",
    {"call": {"mapping": "stripe_invoice_created", "action_kind": "record_stripe_invoice_number",
              "actor": "stripe_system", "valid": "2026-11-03T09:00:02+07:00",
              "entities": {"invoice": [{"id": "inv8", "given": {"number": txt("in_9Z")}}]}}})
put("mappings", "demo.trade@v1.json", "a_purchase_order_goes_out",
    {"recipient": "sinar", "address": txt("https://sinar.example/in/orders"),
     "fields": {"account": txt("ACC-204"), "number": txt("PO-77"), "ordered": {"date": "2026-11-02"},
                "lines": [{"code": txt("S-100"), "quantity": num("10"), "price": num("450000")},
                          {"code": txt("S-230"), "quantity": num("4"), "price": num("275000.5")},
                          {"code": txt("S-310"), "quantity": num("25"), "price": num("60000")}]}})

# ================= read =================
put("read", "demo.clinic@v1.json", "a_critical_result_goes_to_the_doctor_on_duty",
    {"recipient": "dr_adi", "address": txt("adi@klinik.example"),
     "fields": {"patient": txt("Tono"), "reading": num("6.8"),
                "subject": txt("Critical result: potassium"), "test": txt("potassium")}})
put("read", "demo.clinic@v1.json", "another_doctor_sees_nothing_of_it", CLO, CLO, VIS, VIS, CLO, VIS)
put("read", "demo.hr@v1.json", "a_colleague_sees_what_is_open", VIS, VIS, VIS, VIS, CLO, CLO, VIS, VIS, VIS, VIS)
put("read", "demo.hr@v1.json", "personnel_read_personal_data", VIS, VIS, VIS, VIS)
put("read", "demo.hr@v1.json", "the_lead_of_now_sees_the_whole_history", VIS, VIS, CLO, CLO)
put("read", "demo.payroll@v1.json", "a_colleague_and_the_pay_grade", CLO, VIS)
put("read", "demo.school@v1.json", "a_former_teacher_sees_their_own_time", VIS, CLO, CLO, CLO, CLO, CLO)
put("read", "demo.school@v1.json", "the_teacher_of_now_sees_the_whole_history", VIS, VIS, VIS, VIS)
put("read", "nusantara.app@v1.json", "a_closing_that_cannot_tell_closes", CLO, VIS, VIS)
put("read", "nusantara.app@v1.json", "and_to_no_one_else", VIS)
put("read", "nusantara.pricing@v1.json", "a_customer_sees_the_quote_and_not_the_item",
    VIS, VIS, VIS, CLO, CLO, CLO, VIS, CLO, CLO)
put("read", "nusantara.pricing@v1.json", "sales_staff_get_the_price_and_not_the_cost",
    VIS, VIS, CLO, CLO, VIS, VIS, VIS, VIS)

# ================= workflows =================
put("workflows", "demo.assistant@v1.json", "quotes_within_an_hour",
    DIRECT, VIS, CLO, DIRECT, refused("value_per_action"), PROP, refused("proposal_only"), refused("task_life"))
put("workflows", "demo.dunning-agent@v1.json", "a_flood_is_stopped",
    DIRECT, DIRECT, DIRECT, refused("actions_per_period"), refused("actions_per_period"), VIS, CLO, DIRECT, DIRECT)
put("workflows", "demo.purchasing@v1.json", "a_value_that_cannot_be_compared_counts_as_reached",
    refused("value_per_action", "total_per_task"))
put("workflows", "demo.purchasing@v1.json", "the_task_ends_midway",
    VIS, DIRECT, refused("task_life"), refused("task_life"), CLO)
put("workflows", "demo.tuning@v1.json", "a_stock_point_outside_its_task", CLO, DIRECT, CLO)

# ---------- fill ----------
def walk(o, p, out):
    if isinstance(o, dict):
        for k, v in o.items():
            if v == "?": out.append(p + [k])
            else: walk(v, p + [k], out)
    elif isinstance(o, list):
        for i, v in enumerate(o):
            if v == "?": out.append(p + [i])
            else: walk(v, p + [i], out)
def setp(o, p, v):
    for k in p[:-1]: o = o[k]
    o[p[-1]] = v
total_ex = total_blank = 0
for f in sorted(glob.glob(os.path.join(BASE, "documents", "*", "*.json"))):
    group = os.path.basename(os.path.dirname(f)); fn = os.path.basename(f)
    d = json.load(open(f, encoding="utf-8"))
    out = {}
    ans = A.get((group, fn), {})
    for n, c in d["content"].items():
        if c.get("form") != "example" or c.get("not_asked"): continue
        paths = []; walk(c, [], paths)
        if not paths: continue
        assert n in ans, (fn, n)
        assert len(ans[n]) == len(paths), (fn, n, len(ans[n]), len(paths))
        e = copy.deepcopy(c)
        for p, v in zip(paths, ans[n]): setp(e, p, copy.deepcopy(v))
        chk = []; walk(e, [], chk); assert not chk
        out[n] = e; total_ex += 1; total_blank += len(paths)
    assert set(out) == set(ans), (fn, set(ans) - set(out))
    od = os.path.join(BASE, "answers", group); os.makedirs(od, exist_ok=True)
    with open(os.path.join(od, fn), "w", encoding="utf-8") as w:
        json.dump(out, w, ensure_ascii=False, indent=1, sort_keys=True)
print(total_ex, total_blank)
