## C1
```
answer_kind:  lookup
where:        Patient.medical_record_number (find the Patient by Patient.patient_name = "Siti Aminah")
free_text:    no
notes:        Match on the full name. If more than one patient is named Siti Aminah, the model cannot tell them apart and the person should give a birth date or phone number to pick one.
```

## C2
```
answer_kind:  formula
where:        LabResult.abnormal (LabResult → LabResult.lab_order → LabOrder.visit → Visit.patient → Patient.patient_name; LabResult.lab_order → LabOrder.lab_test_type → LabTestType.test_name)
free_text:    no
formula:      let k = all(LabResult, x: x.lab_order.visit.patient.patient_name = "Siti" and x.result_date = 17 Oct 2026)
              if count(k) = 0 then not_computable("no lab result for Siti on 17 Oct 2026") else any_match(k, x: x.abnormal)
T:            2 Dec 2026 10:00 WIB
notes:        (1) "Siti" is only a first name. Replace it with the full name, since an exact match on "Siti" will find nothing. (2) The model has no fixed name for the fasting glucose test. LabTestType.test_name is free text, such as "fasting blood glucose". Add a condition on LabResult.lab_order.lab_test_type.test_name once the exact name is known. Without it, every lab result she had on that day is checked. (3) I used LabResult.result_date for "tanggal 17 Oktober". If the person means the order date, use LabOrder.order_date instead. (4) Abnormal means below normal_low or above normal_high.
```

## C3
```
answer_kind:  lookup
where:        Doctor.consultation_fee (find the Doctor by Doctor.doctor_name containing "Andi")
free_text:    no
notes:        doctor_name holds the full name with title, so find the doctor by the name as it appears in the record. If there is more than one Andi, the person should say which one. The fee is money, in IDR.
```

## C4
```
answer_kind:  formula
where:        Medicine.below_minimum (Medicine.stock is the balance of MedicineMovement, and Medicine.reorder_point is the minimum)
free_text:    no
formula:      all(Medicine, m: m.below_minimum)
T:            2 Dec 2026 10:00 WIB
notes:        "Sudah menipis" is read as "below the reorder point", which is what below_minimum means. The answer is the list of medicines. For each one, show medicine_name and stock. A medicine with no reorder_point is never flagged.
```

## C5
```
answer_kind:  formula
where:        Bill.patient_outstanding (Bill → Bill.visit → Visit.patient → Patient.patient_name)
free_text:    no
formula:      each(all(Bill, b: b.patient_outstanding > 0 IDR), b: b.visit.patient.patient_name)
T:            2 Dec 2026 10:00 WIB
notes:        The answer is a list of patient names, one per outstanding bill. A patient with two open bills appears twice, so remove duplicates when showing the list. "Masih nunggak" is read as patient_outstanding above zero, which is what is still owed at the cashier.
```

## C6
```
answer_kind:  formula
where:        Appointment.appointment_status, counted over Appointment.appointment_date in October 2026
free_text:    no
formula:      let p = range(1 Oct 2026, 1 Nov 2026)
              let janji = all(Appointment, a: a.appointment_date in p and a.appointment_status ≠ cancelled)
              let tidak = count(all(Appointment, a: a.appointment_date in p and a.appointment_status = no_show))
              if count(janji) = 0 then not_computable("no appointments in October 2026") else round(tidak ÷ count(janji) × 100, 0.1, nearest)
T:            2 Dec 2026 10:00 WIB
notes:        (1) The denominator is all October appointments except cancelled ones. A cancelled appointment cannot be a no-show. If the person wants the share of all booked appointments, remove the cancelled condition. (2) The result is a percentage rounded to 0.1. The rounding uses round from the calculation library uniti/calc. The library version must be named where the formula is run, and I could not find that version in this folder. (3) Patients who came without an appointment are not in this count, which is correct for "janji temu".
```

## C7
```
answer_kind:  formula
where:        Bill.bill_total, filtered by Bill.payer.payer_type = bpjs and Bill.visit.visit_date in October 2026
free_text:    no
formula:      let p = range(1 Oct 2026, 1 Nov 2026)
              let k = all(Bill, b: b.payer.payer_type = bpjs and b.visit.visit_date in p)
              if count(k) = 0 then 0 IDR else sum(k, b: b.bill_total)
T:            2 Dec 2026 10:00 WIB
notes:        The filter uses the payer on the bill (Bill.payer), not the one on the patient record, because the bill is what was charged. "Kunjungan bulan Oktober" is taken as the visit date. The total is the whole bill, including the part the patient pays. Result in IDR.
```

## C8
```
answer_kind:  not_in_model
where:        —
free_text:    no
notes:        The model has no waiting time. Visit has only visit_date, with no arrival time, call time, or time in the waiting room, and there is no waiting-room concept. To answer this, the clinic would need to record, for each visit, the time the patient arrived and the time the patient was called in, then compute the average of the difference. Neither is recorded today.
```

## C9
```
answer_kind:  lookup
where:        Feedback.comment (filtered by Feedback.feedback_date in October 2026; Feedback.rating shows how bad each one is)
free_text:    yes
notes:        The comments are free text, so they must be read, not computed. Use only comments about the service. Visit.chief_complaint is the reason the patient came in, not a complaint about the clinic, so it does not answer this question. Rating runs from 1 (bad) to 5 (very good), so low ratings are a useful first filter. Feedback is only recorded for patients who gave it.
```

## C10
```
answer_kind:  action
action:       mark_no_show
parts:        appointment = the Appointment of patient "Agus Salim" on 3 Oct 2026 (Appointment.patient = Agus Salim, Appointment.appointment_date = 3 Oct 2026)
notes:        This writes an existing Appointment and sets appointment_status to no_show. It has no other parts. Before recording it, confirm there is exactly one Agus Salim appointment on 3 Oct 2026. If there are two, or none, do not record it until the person says which one. Not executed: I can only write the record through this action kind, and I have not done so.
```

## Files read
- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Patient.md
- model/cards/Doctor.md
- model/cards/LabResult.md
- model/cards/LabOrder.md
- model/cards/LabTestType.md
- model/cards/Medicine.md
- model/cards/MedicineMovement.md
- model/cards/Appointment.md
- model/cards/Visit.md
- model/cards/Bill.md
- model/cards/PatientPayment.md
- model/cards/Payer.md
- model/cards/PayerClaim.md
- model/cards/Feedback.md