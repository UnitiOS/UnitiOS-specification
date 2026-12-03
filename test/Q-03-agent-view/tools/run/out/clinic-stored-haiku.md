## C1
answer_kind:  lookup
where:        Patient.medical_record_number (find the patient by Patient.patient_name = "Siti Aminah")
free_text:    no
notes:        Two patients may share this name. If more than one matches, confirm which one with date of birth (Patient.birth_date) before giving the number. patient_name is personal data.

## C2
answer_kind:  formula
where:        LabResult.abnormal, reached through LabResult.lab_order → LabOrder.lab_test_type → LabTestType.test_name; LabResult.result_date
free_text:    no
formula:
```
let rs = all(LabResult, r: r.lab_order.visit.patient.patient_name = "Siti" and r.lab_order.lab_test_type.test_name = "fasting blood glucose" and r.result_date = 17 Oct 2026)
any_match(rs, r: r.abnormal)
```
T:            17 Oct 2026 10:00 WIB (the question names this day)
notes:        (1) "Siti" is only a partial name from "Bu Siti". Replace it with her full patient_name before running. (2) I read "tanggal 17 Oktober" as the result date (LabResult.result_date). If the person meant the order date, change it to LabOrder.order_date. (3) "fasting blood glucose" is the example test name in the model. Check that the clinic's LabTestType.test_name matches. (4) If the formula returns no, check whether there is a result on that day at all. An empty collection gives "no". (5) abnormal compares against normal_low and normal_high of the test type. If a test type has no range, it is never flagged.

## C3
answer_kind:  lookup
where:        Doctor.consultation_fee (find the doctor by Doctor.doctor_name, which includes the title, for example "dr. Andi …")
free_text:    no
notes:        Unit is IDR. Use the value as of 2 Dec 2026. If there are several doctors named Andi, confirm which one, for example by specialty (Doctor.specialty).

## C4
answer_kind:  formula
where:        Medicine.below_minimum (stock below reorder point), then Medicine.medicine_name; Medicine.stock is computed from MedicineMovement
free_text:    no
formula:
```
each(all(Medicine, m: m.below_minimum), m: m.medicine_name)
```
T:            2 Dec 2026 10:00 WIB
notes:        A medicine without a reorder_point (Medicine.reorder_point) is never flagged, because below_minimum needs that value to exist. Stock is counted from all recorded movements up to T.

## C5
answer_kind:  formula
where:        Bill.patient_outstanding (patient share less patient paid), then Bill.visit → Visit.patient → Patient.patient_name
free_text:    no
formula:
```
each(all(Bill, b: b.patient_outstanding > 0 IDR), b: b.visit.patient.patient_name)
```
T:            2 Dec 2026 10:00 WIB
notes:        "Masih nunggak" is read as a positive patient_outstanding. A patient with several unpaid bills will appear more than once. patient_name is personal data. Bills with an overpayment (negative outstanding) are not listed.

## C6
answer_kind:  formula
where:        Appointment.appointment_status (no_show), Appointment.appointment_date
free_text:    no
formula:
```
let oct = all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and not (a.appointment_status = cancelled))
let missed = count(all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and a.appointment_status = no_show))
floor_multiple(100 × missed ÷ count(oct), of: 0.1)
```
T:            2 Dec 2026 10:00 WIB
notes:        (1) Cancelled appointments are left out of the denominator, because a cancelled appointment cannot be a no-show. If the clinic counts them, remove the "not (… = cancelled)" part. (2) The result is a percentage, rounded down to one decimal place with floor_multiple. If the clinic wants another rounding, the calculation library's round helper can be used, but it needs its module and version named. (3) If there are no October appointments, the division gives "not computable", because the denominator is zero. (4) I took October as 2026.

## C7
answer_kind:  formula
where:        Bill.bill_total, Bill.payer → Payer.payer_type (bpjs), Bill.visit → Visit.visit_date
free_text:    no
formula:
```
let bills = all(Bill, b: (b.payer.payer_type = bpjs) and (b.visit.visit_date in range(1 Oct 2026, 1 Nov 2026)))
if count(bills) = 0 then 0 IDR else sum(bills, b: b.bill_total)
```
T:            2 Dec 2026 10:00 WIB
notes:        (1) "Pasien BPJS" is read as the bill's payer (Bill.payer) being BPJS. If the clinic means the patient's own payer, use Bill.visit → Visit.patient → Patient.payer instead. (2) "Bulan Oktober" is read as the visit date, not the bill date (Bill.bill_date). (3) The "0 IDR" branch keeps the unit right when there are no bills. (4) bill_total is the full bill, not only the BPJS-covered part. If the clinic wants only the covered part, use Bill.payer_share.

## C8
answer_kind:  not_in_model
where:        none. The nearest concepts are Visit.visit_date and Appointment.appointment_date, but both are dates only.
free_text:    no
notes:        The model has no arrival time, call time, or time seen for a visit or appointment. Appointment.appointment_status "arrived" has no time either. So a waiting time cannot be computed. What would have to be recorded: the time the patient arrived and the time the patient was seen, for each visit. The model has no kind of action for either, so the clinic would need a change to the model first. The model's average helper (in the calculation library) could be used once both times exist.

## C9
answer_kind:  lookup
where:        Feedback.comment, filtered by Feedback.feedback_date in October 2026
free_text:    yes
notes:        Read the comments in the Feedback concept to find complaints about service. Feedback.rating (1 = bad, 5 = very good) can help find low ratings, but the model defines no cut-off. Do not use Visit.chief_complaint. That field holds the patient's medical complaint, not feedback on the clinic's service. Feedback.comment is not personal data in the model. Comments may not all be complaints, so read them.

## C10
answer_kind:  action
action:       mark_no_show
parts:
  appointment = Agus Salim's appointment on 3 Oct 2026 (the Appointment whose Appointment.patient is Agus Salim and whose appointment_date is 3 Oct 2026)
notes:        (1) mark_no_show only applies to an existing appointment. It sets appointment_status to no_show and takes nothing else. (2) I have not written this to any system, because I can only give the action. Someone with access must run it. (3) If Agus Salim has no appointment on 3 Oct 2026, there is nothing to mark. A patient who did not come without an appointment cannot be recorded as a no-show in this model. Check the appointment list first. (4) I took the year as 2026.

## Files read
- README.md
- model/about.md
- model/module.json
- model/formula-language.md
- questions.md