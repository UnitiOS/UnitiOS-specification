## I1
```
answer_kind:  lookup
where:        Policy.agent → Agent.agent_name (Policy found by Policy.policy_number = POL-H-0002)
free_text:    no
notes:        Agent.agent_name is marked personal. The policy's agent is a reference on the policy itself, so no date filter is needed.
```

## I2
```
answer_kind:  lookup
where:        Claim.claim_status (Claim found by Claim.claim_number = CLM-0005)
free_text:    no
notes:        claim_status is a recorded choice (submitted, under_review, approved, rejected, paid). The answer is its value at 1 Dec 2026 10:00 WIB.
```

## I3
```
answer_kind:  lookup
where:        Benefit.annual_limit (Benefit.product → Product.product_name = "Health Plus", and Benefit.benefit_name = the inpatient benefit, "rawat inap")
free_text:    no
notes:        The model has no benefit for "rawat inap" by name. benefit_name is free text, so the name must match the data (about.md uses "inpatient care" as its example). annual_limit is the most paid in one policy year. If there is more than one matching benefit, all of them are returned.
```

## I4
```
answer_kind:  formula
formula:      all(Policy, p: p.in_force)
T:            1 Dec 2026 10:00 WIB
free_text:    no
notes:        Uses the computed Policy.in_force, which is yes when policy_status = active and T lies within start_date to end_date. This is stricter than policy_status alone, which can still say active after the end date has passed.
```

## I5
```
answer_kind:  formula
formula:
let overdue = all(PremiumBill, b: (b.due_date < T) and (sum(all(PremiumPayment, q: q.premium_bill = b), q: q.amount) < b.premium_amount))
group(overdue, by: b: b.policy.policyholder)
T:            1 Dec 2026 10:00 WIB
free_text:    no
notes:        "Nunggak" is read as a premium bill whose due_date has passed and which is not fully paid. Each group's key is the Policyholder; its members are the overdue bills. Policy.premium_outstanding is NOT used because it also counts bills not yet due. Policyholder.holder_name is personal, so handle the output accordingly. The formula reads the premium payments through a nested binding; this is the one part I could not check against a running machine.
```

## I6
```
answer_kind:  not_in_model
where:        —
free_text:    no
notes:        The model has no claim ratio (loss ratio) and no earned premium. It has Claim.claimed_total, Claim.approved_total, Claim.paid_total, and Policy.premium_paid / premium_billed, and health products can be selected via Claim.policy.product.line_of_business = health. But the definition is missing: which claims count (by claim_date or incident_date), whether the premium is earned or paid, and whether the ratio uses approved, paid, or claimed amounts. Those must be defined before this can be computed. "Sampai akhir November" means the period 1 Jan to 30 Nov 2026, which the model can express with range(), but it does not say what year-to-date means for premium.
```

## I7
```
answer_kind:  formula
formula:      count(all(Claim, c: c.open and (difference(c.claim_date, T, day) > 30 days)))
T:            30 Nov 2026 10:00 WIB
free_text:    no
notes:        "Belum diputuskan" is Claim.open (status submitted or under_review). The 30 days are counted from Claim.claim_date (date submitted), not incident_date. The question names only the day, so 10:00 WIB is used as the time of the day, following the default in the questions file.
```

## I8
```
answer_kind:  not_in_model
where:        —
free_text:    no
notes:        The model has no IBNR concept, no claim reserve, and no reserving method. It holds claim dates (claim_date, incident_date), claim amounts, and assessments, which are the raw inputs of any reserve calculation, but no rule for the reserve. The organisation must define the method and add the reserve concept to the model first.
```

## I9
```
answer_kind:  lookup
where:        Complaint.complaint_text, for complaints where Complaint.claim is set (the customer is Complaint.policyholder → Policyholder.holder_name)
free_text:    yes
notes:        The reasons are in the policyholder's own words, in Complaint.complaint_text, and must be read rather than computed. "Soal klaim" is read as complaints with a Complaint.claim reference. Complaint.complaint_text and Policyholder.holder_name are personal, so handle them with care. Complaints with no claim linked are not included.
```

## I10
```
answer_kind:  action
action:       approve_claim
parts:
  claim = CLM-0004 (existing Claim, found by claim_number)
  assessment (new ClaimAssessment):
    adjuster = Fajar
    approved_amount = 10,000,000 IDR
    assessment_date = 1 Dec 2026
    assessment_notes = "bemper diganti, lampu diperbaiki"
  fixed by the model, not asked: assessment.claim = claim; claim.claim_status = approved
notes:        "Hari ini" is taken as 1 Dec 2026, the default date of the questions. "10 juta" is 10,000,000 IDR. Fajar must already exist as an Adjuster, since the adjuster is a reference and the model does not create one here. The model does not state a precondition for approve_claim, so check first that CLM-0004 is under review, since the normal flow is start_review, then approve_claim. approve_claim does not pay the money; that is a separate pay_claim action.
```

## Files read
- README.md
- model/about.md
- model/module.json
- model/formula-language.md
- questions.md