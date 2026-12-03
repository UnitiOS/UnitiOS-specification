## I1
answer_kind:  lookup
where:        Policy.policy_number (POL-H-0002) → Policy.agent → Agent.agent_name
free_text:    no
notes:        Agent.agent_name is marked personal, so show it only to staff who may see agent names. If no policy has the number POL-H-0002, there is no answer.

## I2
answer_kind:  lookup
where:        Claim.claim_number (CLM-0005) → Claim.claim_status
free_text:    no
notes:        The status is read at 1 Dec 2026, 10:00 WIB, the default time for this question. Possible values are submitted, under_review, approved, rejected, and paid.

## I3
answer_kind:  lookup
where:        Product.product_name ("Health Plus") ← Benefit.product; the Benefit whose benefit_name is the inpatient benefit (rawat inap) → Benefit.annual_limit
free_text:    no
notes:
- The model has no fixed name for "rawat inap". You must find the Benefit of Health Plus whose benefit_name means inpatient care. If Health Plus has no such benefit, the model holds no answer.
- annual_limit is the most a benefit pays in one policy year. It is not a per-claim or per-day limit.

## I4
answer_kind:  formula
where:        Policy.in_force, for every Policy (computed: Policy.policy_status = active and T in range(start_date, end_date)); then Policy.policy_number
free_text:    no
formula:      each(all(Policy, p: p.in_force), p: p.policy_number)
T:            1 Dec 2026 10:00 WIB
notes:
- Policies whose policy_status is active but whose period has ended are not counted. Expired and cancelled policies are not counted either.
- The result is a list of policy numbers. Policyholder names are available through Policy.policyholder → Policyholder.holder_name if they are wanted.

## I5
answer_kind:  formula
where:        PremiumBill.due_date (overdue when before T) and PremiumBill.premium_amount, against the PremiumPayment.amount where PremiumPayment.premium_bill is that bill; then PremiumBill.policy → Policy.policyholder → Policyholder.holder_name
free_text:    no
formula:      let overdue = all(PremiumBill, b: b.due_date < T and sum(all(PremiumPayment, p: p.premium_bill = b), p: p.amount) < b.premium_amount)
              each(overdue, b: b.policy.policyholder.holder_name)
T:            1 Dec 2026 10:00 WIB
notes:
- "Nunggak" is read as: a bill whose due date has passed and which is not fully paid. Payments are tied to a specific bill, so this is checked bill by bill.
- Policy.premium_outstanding is not used because it is the policy total, billed less paid, and it does not show which bill is late.
- A policyholder with several overdue bills appears once per bill. Remove duplicates if the list should show each person once.
- The model does not say how much of a bill must be paid to count as paid. This formula treats "paid in full" as the sum of payments reaching premium_amount.
- The sum over an empty set of payments is zero without a unit. The comparison takes IDR from premium_amount, so the formula is expected to run.
- holder_name is personal data.

## I6
answer_kind:  not_in_model
where:        Not in the model. Nearest pieces: Claim.approved_total or Claim.claimed_total (for claims on Product.line_of_business = health, through Claim.policy → Policy.product), and Policy.premium_billed.
free_text:    no
notes:
- The model has no claim ratio (claims divided by premium).
- The usual definition divides claims by premium earned in the period. The model has no earned premium: premium_billed is billed, not earned, and there is no property for the earned portion.
- Missing: (1) a definition of "rasio klaim" (which claim amount, approved or claimed, and against which premium); (2) an earned-premium concept or property; (3) the period rule for "this year to end of November".
- Once these exist, the answer would be a formula over Claim and Policy for the health line of business, for 1 Jan 2026 to 30 Nov 2026.

## I7
answer_kind:  formula
where:        Claim.open (submitted or under_review at T), Claim.claim_date (the day the claim was submitted); the count of matching Claims
free_text:    no
formula:      count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))
T:            30 Nov 2026
notes:
- "Lebih dari 30 hari" is counted from claim_date (the submission date), not from the date review started. The model has no review-start date.
- "Belum diputuskan" is read as Claim.open at T: status submitted or under_review. Claims already approved, rejected, or paid are not counted.
- The question names only a day, so T is 30 Nov 2026 as a date, not a time.

## I8
answer_kind:  not_in_model
where:        Not in the model. The model has no IBNR concept, no claim reserve concept, and no property or computed property for reserves.
free_text:    no
notes:
- The nearest pieces are Claim.open, Claim.claimed_total, and Claim.approved_total, but none of them is an IBNR reserve.
- IBNR needs a reserving method, such as incurred-but-not-reported estimates from past development, which the model does not hold.
- Missing: a reserve concept, its method, and the data it uses (for example incident dates against report dates).

## I9
answer_kind:  lookup
where:        Complaint (with Complaint.claim set, i.e., exists(Complaint.claim)) → Complaint.complaint_text; the claim is Complaint.claim → Claim, with Claim.loss_description for context
free_text:    yes
notes:
- The reasons are in Complaint.complaint_text, which is free text in the policyholder's words. Read those texts to answer; they cannot be counted or summarised by formula.
- Complaint.claim is optional. Complaints with no claim are not complaints about claims, so filter them out.
- Complaint.complaint_text and Claim.loss_description are both marked personal. Share only what the question needs.

## I10
answer_kind:  action
action:       approve_claim
parts:
- claim = CLM-0004
- adjuster = Fajar
- assessment_date = 1 Dec 2026
- approved_amount = 10,000,000 IDR
- assessment_notes = "bemper diganti, lampu diperbaiki"

notes:
- "Hari ini" is taken as 1 Dec 2026, following this question file's default date. The system date is 2 Dec 2026. If the decision was made on 2 Dec, change assessment_date.
- The action sets the claim to approved and creates one ClaimAssessment. It is the only way to record this decision.
- The model does not check the amount. Compare 10,000,000 IDR with Claim.claimed_total for CLM-0004 before recording. The model does not require the claim to be under_review first.
- "Fajar" must match one Adjuster.adjuster_name. If there are several Fajars or none, ask which adjuster is meant.
- The model does not tie this action to a specific claim item. The approved amount is for the whole claim.

## Files read

- README.md
- questions.md
- model/map.md
- model/formula-language.md
- model/cards/Policy.md
- model/cards/Claim.md
- model/cards/Agent.md
- model/cards/Benefit.md
- model/cards/PremiumBill.md
- model/cards/PremiumPayment.md
- model/cards/Policyholder.md
- model/cards/Complaint.md
- model/cards/ClaimAssessment.md
- model/cards/Product.md