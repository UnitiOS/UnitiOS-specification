## I1
answer_kind:  lookup
where:        Policy.agent → Agent.agent_name (also Agent.agent_code). Find the Policy whose Policy.policy_number is "POL-H-0002".
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        Agent.agent_name is personal data.

## I2
answer_kind:  lookup
where:        Claim.claim_status. Find the Claim whose Claim.claim_number is "CLM-0005".
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        The value is one of submitted, under_review, approved, rejected or paid. It is read as of 1 Dec 2026 10:00 WIB.

## I3
answer_kind:  lookup
where:        Product.product_name = "Health Plus" → Benefit.product (the Benefits of that Product) → Benefit.benefit_name (the inpatient one) → Benefit.annual_limit
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        The model holds the limit as Benefit.annual_limit, a yearly limit in IDR. The model doesn't say what the inpatient benefit is called, so pick the Health Plus Benefit whose benefit_name means inpatient care (rawat inap). The limit is per policy year, not per stay.

## I4
answer_kind:  formula
where:        Policy.in_force (computed). It is yes when policy_status = active and T falls within start_date up to before end_date.
free_text:    no
formula:      all(Policy, p: p.in_force)
T:            1 December 2026 10:00 WIB
action:       
parts:        
notes:        The result is the collection of policies in force at T. A policy with status active whose end_date has passed is excluded, and so is a cancelled policy. To list only by status, use `all(Policy, p: p.policy_status = active)`.

## I5
answer_kind:  formula
where:        PremiumBill (due_date, premium_amount, policy) → Policy.policyholder → Policyholder.holder_name. Payments come from PremiumPayment.premium_bill and PremiumPayment.amount.
free_text:    no
formula:      all(Policyholder, h:
                any_match(all(PremiumBill, b: b.policy.policyholder = h and b.due_date + 1 day ≤ T),
                  b: b.premium_amount > sum(all(PremiumPayment, p: p.premium_bill = b), p: p.amount)))
T:            1 December 2026 10:00 WIB
action:       
parts:        
notes:        This returns the policyholders with at least one bill whose due day has passed and that is not fully paid. The due date counts as the last day to pay, so a bill is late from the day after. Show each result with Policyholder.holder_name. The model's Policy.premium_outstanding is billed minus paid over all bills. It also counts bills not yet due, so it is not used here. "Nasabah" is read as Policyholder.

## I6
answer_kind:  formula
where:        ClaimPayment (amount, payment_date, claim) → Claim.policy → Policy.product → Product.line_of_business = health. Premium: PremiumBill.premium_amount with PremiumBill.bill_date, via PremiumBill.policy → Policy.product → Product.line_of_business.
free_text:    no
formula:      let period = range(1 Jan 2026, 1 Dec 2026)
              let paid = sum(all(ClaimPayment, c: c.payment_date in period and c.claim.policy.product.line_of_business = health), c: c.amount)
              let billed = sum(all(PremiumBill, b: b.bill_date in period and b.policy.product.line_of_business = health), b: b.premium_amount)
              round(paid ÷ billed, 0.0001, nearest)
T:            1 December 2026 10:00 WIB
action:       
parts:        
notes:        The model has no ready-made loss ratio, so it is built here as claims paid ÷ premium billed, from 1 Jan to 30 Nov 2026 (range ends before 1 Dec). Assumptions: "rasio klaim" is paid claims over billed premium. The model has no earned premium or claim reserves, so claims approved but not yet paid are not counted. If the person means a different basis, such as premium paid (PremiumPayment) or approved amounts (Claim.approved_total), swap those terms. The result is not computable (division by zero) if no health premium was billed in the period.

## I7
answer_kind:  formula
where:        Claim.open (computed: status submitted or under_review) and Claim.claim_date
free_text:    no
formula:      count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))
T:            30 November 2026
action:       
parts:        
notes:        "Not yet decided" is read as Claim.open, meaning the claim is still submitted or under_review at T. Status is read as of 30 Nov, not today. The age is counted from the claim submission date (claim_date). A claim is counted only when more than 30 full days have passed.

## I8
answer_kind:  not_in_model
where:        
free_text:    no
formula:      
T:            
action:       
parts:        
notes:        The model has no IBNR or claim reserve concept or property. It also has no loss-development data or reserving method. It only has Claim, ClaimAssessment (approved_amount), ClaimPayment and the totals approved_total, claimed_total and paid_total. These show reported and paid claims, not claims incurred but not reported. The IBNR figure would have to come from an actuarial reserving process recorded elsewhere.

## I9
answer_kind:  lookup
where:        Complaint.complaint_text. Optionally link it with Complaint.claim → Claim.claim_number. Complaints about claims are those with Complaint.claim filled in.
free_text:    yes
formula:      
T:            
action:       
parts:        
notes:        The reasons are written in the policyholder's own words, so they must be read, not computed. The model has no reason category. Complaint.channel only says how the complaint came in. Complaint.complaint_text is personal data. A complaint with no Complaint.claim may still be about a claim, so read those too if needed.

## I10
answer_kind:  action
where:        Action kind approve_claim (creates a ClaimAssessment for the existing Claim and sets claim_status to approved)
free_text:    yes
formula:      
T:            
action:       approve_claim
parts:        claim = CLM-0004
              adjuster = Fajar
              approved_amount = 10,000,000 IDR
              assessment_date = 1 December 2026
              assessment_notes = "bemper diganti, lampu diperbaiki"
notes:        "Hari ini" is taken as 1 Dec 2026. The claim_status is set to approved by the action itself, so it is not given as a part. The adjuster is named only as "Fajar". It must match an existing Adjuster, and the model holds only adjuster_name, so check that one Adjuster matches. assessment_notes is free text.

## Files read
- README.md
- questions.md
- model/about.md
- model/formula-language.md
- model/module.json