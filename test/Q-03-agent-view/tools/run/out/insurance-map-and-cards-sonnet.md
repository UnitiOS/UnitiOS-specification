## I1
answer_kind:  lookup
where:        Policy.agent → Agent.agent_name (find the Policy with policy_number = POL-H-0002). Agent.agent_code is also available.
free_text:    no
notes:        Agent.agent_name is marked personal data.

## I2
answer_kind:  lookup
where:        Claim.claim_status (find the Claim with claim_number = CLM-0005)
free_text:    no
notes:        The value is one of submitted, under_review, approved, rejected or paid. `Claim.open` says whether the claim is still waiting for a decision.

## I3
answer_kind:  lookup
where:        Benefit.annual_limit, for the Benefit whose Benefit.product → Product.product_name = "Health Plus" and whose Benefit.benefit_name is the inpatient benefit (rawat inap)
free_text:    no
notes:        The limit is per policy year. I can't see the data, so I don't know the exact text of benefit_name. Read the Health Plus benefits and pick the inpatient one.

## I4
answer_kind:  formula
where:        Policy.in_force (computed). It is yes when policy_status = active and T falls within start_date up to before end_date.
free_text:    no
formula:      all(Policy, p: p.in_force)
T:            1 December 2026 10:00 WIB
notes:        This returns the list of active policies. Wrap it in `count(...)` if only the number is wanted. A policy marked active whose end_date has passed is not counted.

## I5
answer_kind:  formula
where:        Policyholder → Policy (Policy.policyholder), PremiumBill (PremiumBill.policy, due_date, premium_amount), PremiumPayment (PremiumPayment.premium_bill, amount)
free_text:    no
formula:      all(Policyholder, h: sum(all(PremiumBill, b: b.policy.policyholder = h and b.due_date < T), b: b.premium_amount) − sum(all(PremiumPayment, p: p.premium_bill.policy.policyholder = h and p.premium_bill.due_date < T), p: p.amount) > 0 IDR)
T:            1 December 2026 10:00 WIB
notes:        "Nunggak" is read as overdue. A policyholder is listed when the bills already past their due date exceed the payments made on those bills. I did not use `Policy.premium_outstanding`, because it also counts bills not yet due. If "still unpaid" should include those, use `any_match(all(Policy, p: p.policyholder = h), p: p.premium_outstanding > 0 IDR)` instead. Payments are matched to bills through PremiumPayment.premium_bill.

## I6
answer_kind:  formula
where:        The model has no claim-ratio property, so I compute it. Claims side: ClaimPayment.amount, linked through ClaimPayment.claim → Claim.policy → Policy.product → Product.line_of_business = health. Premium side: PremiumBill.premium_amount, linked through PremiumBill.policy → Policy.product → Product.line_of_business.
free_text:    no
formula:      let r = range(1 Jan 2026, 1 Dec 2026)
              let paid = sum(all(ClaimPayment, c: c.claim.policy.product.line_of_business = health and c.payment_date in r), c: c.amount)
              let prem = sum(all(PremiumBill, b: b.policy.product.line_of_business = health and b.bill_date in r), b: b.premium_amount)
              if prem = 0 IDR then not_computable("no health premium billed in the period") else round(paid ÷ prem, 0.0001, nearest)
T:            1 December 2026 10:00 WIB
notes:        I defined the ratio as claims paid in 1 Jan to 30 Nov 2026 divided by premium billed in the same period. The model has no earned premium and no reserves, so this is a cash-and-billing proxy. 0.6500 means 65%. The result is rounded to 4 decimals. If "claims" should mean approved amounts, use `Claim.approved_total` for health claims dated in the period instead. `round` comes from the `uniti/calc` library.

## I7
answer_kind:  formula
where:        Claim.open (submitted or under_review) and Claim.claim_date
free_text:    no
formula:      count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))
T:            30 November 2026
notes:        Counts claims still undecided at T (submitted or under_review) whose claim_date is more than 30 days before 30 Nov 2026. Claims already approved, rejected or paid are excluded. Asking at T = 30 Nov reads the status as it stood then.

## I8
answer_kind:  not_in_model
where:        —
free_text:    no
notes:        The model has no IBNR or claim reserve concept, property or computed property. Claim only has claimed_total, approved_total, paid_total and open. IBNR means claims incurred but not yet reported, which needs an actuarial estimate. To answer, the model would need a reserve concept or a reserving method, such as a development-factor rule. I did not invent one.

## I9
answer_kind:  lookup
where:        Complaint.complaint_text, for Complaints that have Complaint.claim set. Optionally follow Complaint.claim → Claim.claim_number and Complaint.policyholder → Policyholder.holder_name for context.
free_text:    yes
notes:        The reasons are in the free text of the complaints, to be read and summarised, not computed. Keep only complaints linked to a claim. Complaint.channel and complaint_date can narrow them down. complaint_text is personal data.

## I10
answer_kind:  action
where:        Claim CLM-0004 (Claim.claim_number)
free_text:    no
action:       approve_claim
parts:        claim = CLM-0004
              adjuster = Fajar
              assessment_date = 1 December 2026
              approved_amount = 10,000,000 IDR
              assessment_notes = "bemper diganti, lampu diperbaiki"
notes:        This creates a ClaimAssessment and sets the claim status to approved. "Hari ini" is read as 1 Dec 2026. The adjuster must exist as an Adjuster named Fajar. Payment is a separate step, `pay_claim`, and I did not include it.

## Files read
- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Policy.md
- model/cards/Claim.md
- model/cards/Benefit.md
- model/cards/Complaint.md
- model/cards/ClaimAssessment.md
- model/cards/Agent.md
- model/cards/Product.md