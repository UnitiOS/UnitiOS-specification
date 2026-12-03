## C1
answer_kind:  lookup
where:        Patient.medical_record_number. Find the Patient whose Patient.patient_name = "Siti Aminah".
free_text:    no
formula:      –
T:            –
action:       –
parts:        –
notes:        If more than one patient has this name, tell them apart by birth_date or phone.

## C2
answer_kind:  lookup
where:        LabResult.abnormal. Path: Patient.patient_name = "Siti…" ← Visit.patient ← LabOrder.visit ← LabResult.lab_order. Keep the LabOrder whose lab_test_type → LabTestType.test_name is fasting blood glucose and whose LabResult.result_date (or LabOrder.order_date) is 17 October 2026. Read LabResult.abnormal. To show the numbers, also read LabResult.result_value against LabTestType.normal_low and normal_high.
free_text:    no
formula:      –
T:            –
action:       –
parts:        –
notes:        "Bu Siti" is only a first name, so it may match several patients. Confirm which one (for example Siti Aminah). I assumed the year is 2026. abnormal is yes when the value is below normal_low or above normal_high. If a bound is not set, that side is not checked.

## C3
answer_kind:  lookup
where:        Doctor.consultation_fee. Find the Doctor whose Doctor.doctor_name matches "Andi". The name includes a title.
free_text:    no
formula:      –
T:            –
action:       –
parts:        –
notes:        If there is more than one Dr. Andi, ask which one. The fee is in IDR.

## C4
answer_kind:  formula
where:        Medicine.below_minimum, with Medicine.medicine_name for the names. Path: Medicine → MedicineMovement (through Medicine.stock).
free_text:    no
formula:      each(all(Medicine, m: m.below_minimum), m: m.medicine_name)
T:            2 December 2026 10:00 WIB
action:       –
parts:        –
notes:        "Menipis" is read as stock below the reorder point (Medicine.reorder_point). Medicines with no reorder_point are never counted.

## C5
answer_kind:  formula
where:        Bill.patient_outstanding. Path: Bill.visit → Visit.patient → Patient.patient_name.
free_text:    no
formula:      let owing = all(Bill, b: b.patient_outstanding > 0 IDR)
              let groups = group(owing, by: b: b.visit.patient)
              each(groups, g: g.key.patient_name)
T:            2 December 2026 10:00 WIB
action:       –
parts:        –
notes:        This lists each patient once, with the patient's name. A patient who still owes money on any bill is included. Bills fully covered by the payer have zero outstanding, so they are excluded.

## C6
answer_kind:  formula
where:        Appointment.appointment_status (no_show) and Appointment.appointment_date.
free_text:    no
formula:      let oct = all(Appointment, a: a.appointment_date in range(1 October 2026, 1 November 2026))
              let missed = count(all(Appointment, a: a.appointment_date in range(1 October 2026, 1 November 2026) and a.appointment_status = no_show))
              if count(oct) = 0 then 0 else round(missed ÷ count(oct) × 100, 0.1, nearest)
T:            2 December 2026 10:00 WIB
action:       –
parts:        –
notes:        The result is a percentage rounded to 0.1. All October appointments are in the denominator, including cancelled and booked ones. To exclude cancelled ones, add `and a.appointment_status ≠ cancelled` to `oct` and to `missed`. I assumed the year is 2026. The formula needs the uniti/calc library for `round`.

## C7
answer_kind:  formula
where:        Bill.bill_total. Filter on Bill.payer → Payer.payer_type = bpjs and on Bill.visit → Visit.visit_date in October.
free_text:    no
formula:      sum(all(Bill, b: b.payer.payer_type = bpjs and b.visit.visit_date in range(1 October 2026, 1 November 2026)), b: b.bill_total)
T:            2 December 2026 10:00 WIB
action:       –
parts:        –
notes:        I read "BPJS patient" as a bill whose payer is of type bpjs. The model also has Patient.payer (via Visit.patient). I assumed the year is 2026. "Bulan Oktober" is taken as the visit date, not Bill.bill_date. If you want the bill date, use b.bill_date instead. The sum is in IDR, and an empty set gives 0 IDR.

## C8
answer_kind:  not_in_model
where:        –
free_text:    no
formula:      –
T:            –
action:       –
parts:        –
notes:        The model has no arrival time, call-in time or waiting time. Visit and Appointment hold only dates. To answer this, the model would need timestamps for arrival and for being called in, and a way to record them.

## C9
answer_kind:  lookup
where:        Feedback.comment. Keep the Feedback records whose Feedback.feedback_date is in October 2026. Optionally use Feedback.rating to find the low ratings, and Feedback.visit → Visit.doctor or Feedback.patient → Patient.patient_name for context.
free_text:    yes
formula:      –
T:            –
action:       –
parts:        –
notes:        The comments are free text, so they must be read, not computed. The model does not mark which comments are about service. Judge that by reading them. Comment is optional, so some records have none. I assumed the year is 2026.

## C10
answer_kind:  action
where:        Appointment, found through Appointment.patient → Patient.patient_name = "Agus Salim" and Appointment.appointment_date = 3 October 2026.
free_text:    no
formula:      –
T:            –
action:       mark_no_show
parts:        appointment = Agus Salim's appointment on 3 October 2026
notes:        The only part is the existing appointment. The action fixes appointment_status = no_show. If Agus Salim had several appointments that day (for example with different doctors), confirm which one. I assumed the year is 2026. I have not run the action. This is the form to submit.

## Files read
- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Patient.md
- model/cards/LabResult.md
- model/cards/Doctor.md
- model/cards/Medicine.md
- model/cards/Bill.md
- model/cards/Appointment.md
- model/cards/Visit.md
- model/cards/Feedback.md
- model/cards/Payer.md