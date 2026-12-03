## C1
answer_kind:  lookup
where:        Patient.medical_record_number (find the Patient whose Patient.patient_name = "Siti Aminah")
free_text:    no
formula:
T:
action:
parts:
notes:        The medical record number is an identifier, so it is read as it is stored. If more than one patient is named Siti Aminah, the person needs to say which one.

## C2
answer_kind:  lookup
where:        Patient.patient_name "Siti" → Visit.patient (reverse) → LabOrder.visit (reverse) → LabOrder.lab_test_type → LabTestType.test_name = fasting blood glucose, and LabOrder.order_date = 17 Oct 2026 → LabResult.lab_order (reverse) → LabResult.abnormal
free_text:    no
formula:
T:
action:
parts:
notes:        `LabResult.abnormal` is a computed yes/no property. It is yes when `result_value` is below `LabTestType.normal_low` or above `LabTestType.normal_high`. A bound that is not recorded is ignored. Several patients may be called "Bu Siti", so confirm which one (Siti Aminah?). I assumed 2026 and that "tanggal 17 Oktober" means the order date. `LabResult.result_date` could differ from it. The raw value is in `LabResult.result_value`, which is marked personal.

## C3
answer_kind:  lookup
where:        Doctor.consultation_fee (find the Doctor whose Doctor.doctor_name contains "Andi")
free_text:    no
formula:
T:
action:
parts:
notes:        `doctor_name` includes the title, so the match is on "Andi". If several doctors match, ask which one. The fee is in IDR.

## C4
answer_kind:  formula
where:        Medicine.below_minimum (uses Medicine.stock and Medicine.reorder_point) → Medicine.medicine_name
free_text:    no
formula:
```
each(all(Medicine, m: m.below_minimum), m: m.medicine_name)
```
T:            2 Dec 2026 10:00 WIB
action:
parts:
notes:        "Menipis" is read as the model defines it: stock below `reorder_point`. A medicine with no `reorder_point` is never listed, because `below_minimum` is then no.

## C5
answer_kind:  formula
where:        Bill.patient_outstanding, then Bill.visit → Visit.patient → Patient.patient_name
free_text:    no
formula:
```
each(all(Bill, b: b.patient_outstanding > 0 IDR), b: b.visit.patient.patient_name)
```
T:            2 Dec 2026 10:00 WIB
action:
parts:
notes:        `patient_outstanding` is `patient_share` minus `patient_paid`. The patient share is the bill total less the lines covered by the payer. A patient with several unpaid bills appears once per bill. Payer claims are not counted, because only the patient's own debt is asked about.

## C6
answer_kind:  formula
where:        Appointment.appointment_date, Appointment.appointment_status (= no_show)
free_text:    no
formula:
```
let oct = all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026))
let missed = count(all(Appointment, a: a.appointment_date in range(1 Oct 2026, 1 Nov 2026) and a.appointment_status = no_show))
if count(oct) = 0 then not_computable("no appointments in October 2026") else round(100 × missed ÷ count(oct), 0.1, nearest)
```
T:            2 Dec 2026 10:00 WIB
action:
parts:
notes:        The result is a percentage rounded to 0.1. The denominator is all October appointments, including cancelled ones. To leave cancelled ones out, add `and a.appointment_status ≠ cancelled` to `oct`. I assumed October 2026.

## C7
answer_kind:  formula
where:        Bill.bill_total, with Bill.visit → Visit.patient → Patient.payer → Payer.payer_type = bpjs, and Bill.visit → Visit.visit_date
free_text:    no
formula:
```
sum(all(Bill, b: b.visit.visit_date in range(1 Oct 2026, 1 Nov 2026) and b.visit.patient.payer.payer_type = bpjs), b: b.bill_total) + 0 IDR
```
T:            2 Dec 2026 10:00 WIB
action:
parts:
notes:        I assumed that "kunjungan bulan Oktober" means the visit date, and that "pasien BPJS" means the patient's registered payer. `Bill.payer` could differ for an individual bill. To use that instead, swap in `b.payer.payer_type = bpjs`. To filter by the date the bill was issued, use `b.bill_date`. The `+ 0 IDR` keeps the unit if no bill matches.

## C8
answer_kind:  not_in_model
where:        —
free_text:    no
formula:
T:
action:
parts:
notes:        The model has no waiting-room record. `Appointment` and `Visit` hold dates only, with no arrival, check-in or start-of-consultation times. Waiting time cannot be computed. To make it possible, the clinic would have to record arrival and consultation-start times on a visit.

## C9
answer_kind:  lookup
where:        Feedback.comment, filtered by Feedback.feedback_date in October 2026 (Feedback.rating and Feedback.patient / Feedback.visit give context)
free_text:    yes
formula:
T:
action:
parts:
notes:        The comments are free text and have to be read, not computed. The model has no field that marks a comment as a complaint. Read the comments for October, starting with those with a low `rating` (1 is bad, 5 is very good). Comments about doctors or medical care rather than service must be separated by hand.

## C10
answer_kind:  action
where:        Appointment (existing), found through Appointment.patient → Patient.patient_name = "Agus Salim" and Appointment.appointment_date = 3 Oct 2026
free_text:    no
formula:
T:
action:       mark_no_show
parts:
  appointment = Agus Salim's appointment on 3 October 2026
notes:        `mark_no_show` ("Tandai tidak datang") has one part, the existing appointment. It sets `appointment_status` to no_show by itself. Nothing else is required. I assumed 2026 and a single appointment on that day. If Agus Salim has several that day, ask which doctor it was with.

## Files read
- C:\Users\fareza\Desktop\Uniti\agent-test\clinic-stored\README.md
- C:\Users\fareza\Desktop\Uniti\agent-test\clinic-stored\questions.md
- C:\Users\fareza\Desktop\Uniti\agent-test\clinic-stored\model\about.md
- C:\Users\fareza\Desktop\Uniti\agent-test\clinic-stored\model\module.json
- C:\Users\fareza\Desktop\Uniti\agent-test\clinic-stored\model\formula-language.md