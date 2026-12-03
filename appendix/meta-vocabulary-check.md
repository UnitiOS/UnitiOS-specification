# Check of the meta view's vocabulary

*Run 3 Dec 2026 for D-203 and D-204. Cited by [C2 rules and examples](../spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints), point 6, and by [C6 building through the Studio](../spec/3-components/c6-doors-in.md#building-through-the-studio).*

A small meta vocabulary, six concepts of the full one: module, concept card, property card, a line of "applies to", a formula, and a node of a formula. Three quality rules are written over it as ordinary computed properties, and run by the standard's reference calculator on meta facts written by hand for three domains:

- the mandatory rule on settings (trading);
- two health measures (clinic);
- the Studio's warning on an optional value compared unguarded (insurance).

**Result: 9 of 9 examples pass.** The first run failed one example, and that failure is a finding: the warning's own rule compared the parent of a node without guarding the root, which has none. That is the very trap the warning finds.

`value_count` stands for addition D of D-203: a number given by the system from the kernel, since a formula cannot count the facts of a property known only as a meta entity. Kinds are written as text here; the full vocabulary uses choice lists.

**To run** (from `uniti-standard/reference`), with the insurance module of the agent test, which case 5 below uses: `python -m calculator.examples ../../system-design/test/Q-03-agent-view/tools/build/insurance.uniti ../../system-design/appendix/meta-vocabulary-check.md ../content/code-lists.md`

## The vocabulary and its rules

```uniti
module test/meta@v1

concept MetaModule
  label.en       Module
  definition.en  A version of a module in the set read.

concept MetaConcept
  label.en       Concept card
  definition.en  A concept card of a module.

concept MetaProperty
  label.en       Property card
  definition.en  A property card of a module, computed or not.

concept MetaApplies
  label.en       Applies to
  definition.en  One line of an applies-to card: a property applying to a concept.

concept MetaRule
  label.en       Formula
  definition.en  A formula of a card: a computed property's rule, a constraint, a
                 read rule's condition, or a reaction's condition.

concept MetaNode
  label.en       Formula node
  definition.en  One node of a formula tree.

property address : text
  label.en       Address
  definition.en  The address and version of a module.
  personal       no

property meta_name : text
  label.en       Name
  definition.en  The name of a card.
  personal       no

property module : reference MetaModule
  label.en       Module
  definition.en  The module a card belongs to.
  personal       no

property value_type : text
  label.en       Value type
  definition.en  The value type of a property card.
  personal       no

property is_setting : yes_no
  label.en       Setting
  definition.en  Whether a property card carries the mark "setting".
  personal       no

property concept_of : reference MetaConcept
  label.en       Concept
  definition.en  The concept a line or a formula belongs to.
  personal       no

property property_of : reference MetaProperty
  label.en       Property
  definition.en  The property a line or a computed formula is about.
  personal       no

property required : yes_no
  label.en       Required
  definition.en  Whether a property is required where it applies.
  personal       no

property rule_kind : text
  label.en       Kind of formula
  definition.en  computed, constraint, read_rule, or reaction.
  personal       no

property rule : reference MetaRule
  label.en       Formula
  definition.en  The formula a node belongs to.
  personal       no

property operation : text
  label.en       Operation
  definition.en  The operation of a node, or "read" for reading a property.
  personal       no

property parent : reference MetaNode
  label.en       Parent
  definition.en  The node a node is an operand of. Empty for the root.
  personal       no

property reads : reference MetaProperty
  label.en       Reads
  definition.en  The property a "read" node reads.
  personal       no

property value_count : number (position)
  label.en       Values recorded
  definition.en  How many entities hold a value of a property at the question's R.
                 Given by the system from the kernel, not by the compiler.
  personal       no

applies to MetaModule:
  address        required

applies to MetaConcept:
  meta_name      required
  module         required

applies to MetaProperty:
  meta_name      required
  module         required
  value_type     required
  is_setting     required
  value_count

applies to MetaApplies:
  concept_of     required
  property_of    required
  required       required

applies to MetaRule:
  rule_kind      required
  concept_of     required
  property_of

applies to MetaNode:
  rule           required
  operation      required
  parent
  reads

computed MetaProperty.read_by_rules : yes_no, closed
  label.en       Read by rules
  definition.en  Whether any formula of the set reads the property.
  personal       no
  rule:
    count(all(MetaNode, n: n.operation = "read" and n.reads = this)) > 0

computed MetaProperty.optional_somewhere : yes_no, closed
  label.en       Optional somewhere
  definition.en  Whether the property applies to some concept without being required.
  personal       no
  rule:
    any_match(all(MetaApplies, a: a.property_of = this), a: not a.required)

computed MetaProperty.has_who_rule : yes_no, closed
  label.en       Has a rule on who may change it
  definition.en  Whether a constraint reads the property and the action itself.
  personal       no
  rule:
    let mine = all(MetaRule, r: r.rule_kind = "constraint" and any_match(all(MetaNode, n: n.rule = r), n: n.operation = "read" and n.reads = this))
    any_match(mine, r: any_match(all(MetaNode, n: n.rule = r), n: n.operation = "this_action"))

computed MetaProperty.has_bounds_rule : yes_no, closed
  label.en       Has sensible bounds
  definition.en  Whether a constraint compares the property, without reading the action.
  personal       no
  rule:
    let mine = all(MetaRule, r: r.rule_kind = "constraint" and any_match(all(MetaNode, n: n.rule = r), n: n.operation = "read" and n.reads = this))
    any_match(mine, r: not any_match(all(MetaNode, n: n.rule = r), n: n.operation = "this_action"))

computed MetaProperty.setting_guarded : yes_no, closed
  label.en       Setting guarded
  definition.en  The mandatory quality rule: a setting has a rule on who may change it
                 and sensible bounds. Yes for a property that is not a setting.
  personal       no
  rule:
    not this.is_setting or (this.has_who_rule and this.has_bounds_rule)

computed MetaProperty.filled_not_read : yes_no, closed
  label.en       Filled, not read by rules
  definition.en  Health: values are recorded, but no formula reads the property.
  personal       no
  rule:
    exists(this.value_count) and this.value_count > 0 and not this.read_by_rules

computed MetaProperty.never_filled_never_read : yes_no, closed
  label.en       Never filled, never read
  definition.en  Health: no value is recorded and no formula reads the property.
  personal       no
  rule:
    exists(this.value_count) and this.value_count = 0 and not this.read_by_rules

computed MetaRule.unguarded_optional : yes_no, closed
  label.en       Optional value compared unguarded
  definition.en  Studio warning: the formula compares a property that is optional
                 somewhere, and has no exists over that property in the same formula.
  personal       no
  rule:
    let compared = all(MetaNode, n: n.rule = this and n.operation = "read" and exists(n.parent) and (n.parent.operation = "<" or n.parent.operation = ">" or n.parent.operation = "≤" or n.parent.operation = "≥" or n.parent.operation = "=" or n.parent.operation = "≠"))
    let guards = all(MetaNode, g: g.rule = this and g.operation = "exists")
    any_match(compared, n: n.reads.optional_somewhere and not any_match(guards, g: any_match(all(MetaNode, c: exists(c.parent) and c.parent = g), c: exists(c.reads) and c.reads = n.reads)))
```

## The examples

```uniti
module test/meta-checks@v1
  uses test/meta@v1

example t_setting_guarded
  kind         compute
  title        t setting guarded
  explanation  Sample data check.
  zone         WIB
  facts        recorded 1 Dec 2026 09:00 WIB
    m1       type         MetaModule                valid 1 Dec 2026
    m1       address      "nusantara/trading@v1"    valid 1 Dec 2026
    c_co     type         MetaConcept               valid 1 Dec 2026
    c_co     meta_name    "Company"                 valid 1 Dec 2026
    c_co     module       m1                        valid 1 Dec 2026
    p_limit  type         MetaProperty              valid 1 Dec 2026
    p_limit  meta_name    "approval_limit"          valid 1 Dec 2026
    p_limit  module       m1                        valid 1 Dec 2026
    p_limit  value_type   "number"                  valid 1 Dec 2026
    p_limit  is_setting   yes                       valid 1 Dec 2026
    p_disc   type         MetaProperty              valid 1 Dec 2026
    p_disc   meta_name    "max_discount"            valid 1 Dec 2026
    p_disc   module       m1                        valid 1 Dec 2026
    p_disc   value_type   "number"                  valid 1 Dec 2026
    p_disc   is_setting   yes                       valid 1 Dec 2026
    p_cname  type         MetaProperty              valid 1 Dec 2026
    p_cname  meta_name    "company_name"            valid 1 Dec 2026
    p_cname  module       m1                        valid 1 Dec 2026
    p_cname  value_type   "text"                    valid 1 Dec 2026
    p_cname  is_setting   no                        valid 1 Dec 2026
    r1       type         MetaRule                  valid 1 Dec 2026
    r1       rule_kind    "constraint"              valid 1 Dec 2026
    r1       concept_of   c_co                      valid 1 Dec 2026
    n1       type         MetaNode                  valid 1 Dec 2026
    n1       rule         r1                        valid 1 Dec 2026
    n1       operation    "if"                      valid 1 Dec 2026
    n2       type         MetaNode                  valid 1 Dec 2026
    n2       rule         r1                        valid 1 Dec 2026
    n2       operation    "read"                    valid 1 Dec 2026
    n2       parent       n1                        valid 1 Dec 2026
    n2       reads        p_limit                   valid 1 Dec 2026
    n3       type         MetaNode                  valid 1 Dec 2026
    n3       rule         r1                        valid 1 Dec 2026
    n3       operation    "this_action"             valid 1 Dec 2026
    n3       parent       n1                        valid 1 Dec 2026
    r2       type         MetaRule                  valid 1 Dec 2026
    r2       rule_kind    "constraint"              valid 1 Dec 2026
    r2       concept_of   c_co                      valid 1 Dec 2026
    n4       type         MetaNode                  valid 1 Dec 2026
    n4       rule         r2                        valid 1 Dec 2026
    n4       operation    "≤"                       valid 1 Dec 2026
    n5       type         MetaNode                  valid 1 Dec 2026
    n5       rule         r2                        valid 1 Dec 2026
    n5       operation    "read"                    valid 1 Dec 2026
    n5       parent       n4                        valid 1 Dec 2026
    n5       reads        p_limit                   valid 1 Dec 2026
    r3       type         MetaRule                  valid 1 Dec 2026
    r3       rule_kind    "constraint"              valid 1 Dec 2026
    r3       concept_of   c_co                      valid 1 Dec 2026
    n7       type         MetaNode                  valid 1 Dec 2026
    n7       rule         r3                        valid 1 Dec 2026
    n7       operation    "≤"                       valid 1 Dec 2026
    n8       type         MetaNode                  valid 1 Dec 2026
    n8       rule         r3                        valid 1 Dec 2026
    n8       operation    "read"                    valid 1 Dec 2026
    n8       parent       n7                        valid 1 Dec 2026
    n8       reads        p_disc                    valid 1 Dec 2026
    m2       type         MetaModule                valid 1 Dec 2026
    m2       address      "sentosa/clinic@v1"       valid 1 Dec 2026
    c_pat    type         MetaConcept               valid 1 Dec 2026
    c_pat    meta_name    "Patient"                 valid 1 Dec 2026
    c_pat    module       m2                        valid 1 Dec 2026
    p_phone  type         MetaProperty              valid 1 Dec 2026
    p_phone  meta_name    "phone"                   valid 1 Dec 2026
    p_phone  module       m2                        valid 1 Dec 2026
    p_phone  value_type   "text"                    valid 1 Dec 2026
    p_phone  is_setting   no                        valid 1 Dec 2026
    p_phone  value_count  120                       valid 1 Dec 2026
    p_blood  type         MetaProperty              valid 1 Dec 2026
    p_blood  meta_name    "blood_type"              valid 1 Dec 2026
    p_blood  module       m2                        valid 1 Dec 2026
    p_blood  value_type   "text"                    valid 1 Dec 2026
    p_blood  is_setting   no                        valid 1 Dec 2026
    p_blood  value_count  0                         valid 1 Dec 2026
    p_birth  type         MetaProperty              valid 1 Dec 2026
    p_birth  meta_name    "birth_date"              valid 1 Dec 2026
    p_birth  module       m2                        valid 1 Dec 2026
    p_birth  value_type   "date"                    valid 1 Dec 2026
    p_birth  is_setting   no                        valid 1 Dec 2026
    p_birth  value_count  120                       valid 1 Dec 2026
    r4       type         MetaRule                  valid 1 Dec 2026
    r4       rule_kind    "computed"                valid 1 Dec 2026
    r4       concept_of   c_pat                     valid 1 Dec 2026
    n9       type         MetaNode                  valid 1 Dec 2026
    n9       rule         r4                        valid 1 Dec 2026
    n9       operation    "read"                    valid 1 Dec 2026
    n9       reads        p_birth                   valid 1 Dec 2026
    m3       type         MetaModule                valid 1 Dec 2026
    m3       address      "sejahtera/insurance@v1"  valid 1 Dec 2026
    c_asmt   type         MetaConcept               valid 1 Dec 2026
    c_asmt   meta_name    "ClaimAssessment"         valid 1 Dec 2026
    c_asmt   module       m3                        valid 1 Dec 2026
    c_item   type         MetaConcept               valid 1 Dec 2026
    c_item   meta_name    "ClaimItem"               valid 1 Dec 2026
    c_item   module       m3                        valid 1 Dec 2026
    p_amt    type         MetaProperty              valid 1 Dec 2026
    p_amt    meta_name    "approved_amount"         valid 1 Dec 2026
    p_amt    module       m3                        valid 1 Dec 2026
    p_amt    value_type   "number"                  valid 1 Dec 2026
    p_amt    is_setting   no                        valid 1 Dec 2026
    p_clm    type         MetaProperty              valid 1 Dec 2026
    p_clm    meta_name    "claimed_amount"          valid 1 Dec 2026
    p_clm    module       m3                        valid 1 Dec 2026
    p_clm    value_type   "number"                  valid 1 Dec 2026
    p_clm    is_setting   no                        valid 1 Dec 2026
    a1       type         MetaApplies               valid 1 Dec 2026
    a1       concept_of   c_asmt                    valid 1 Dec 2026
    a1       property_of  p_amt                     valid 1 Dec 2026
    a1       required     no                        valid 1 Dec 2026
    a2       type         MetaApplies               valid 1 Dec 2026
    a2       concept_of   c_item                    valid 1 Dec 2026
    a2       property_of  p_clm                     valid 1 Dec 2026
    a2       required     yes                       valid 1 Dec 2026
    r5       type         MetaRule                  valid 1 Dec 2026
    r5       rule_kind    "constraint"              valid 1 Dec 2026
    r5       concept_of   c_asmt                    valid 1 Dec 2026
    n10      type         MetaNode                  valid 1 Dec 2026
    n10      rule         r5                        valid 1 Dec 2026
    n10      operation    "≤"                       valid 1 Dec 2026
    n11      type         MetaNode                  valid 1 Dec 2026
    n11      rule         r5                        valid 1 Dec 2026
    n11      operation    "read"                    valid 1 Dec 2026
    n11      parent       n10                       valid 1 Dec 2026
    n11      reads        p_amt                     valid 1 Dec 2026
    n12      type         MetaNode                  valid 1 Dec 2026
    n12      rule         r5                        valid 1 Dec 2026
    n12      operation    "read"                    valid 1 Dec 2026
    n12      parent       n10                       valid 1 Dec 2026
    n12      reads        p_clm                     valid 1 Dec 2026
    r6       type         MetaRule                  valid 1 Dec 2026
    r6       rule_kind    "constraint"              valid 1 Dec 2026
    r6       concept_of   c_asmt                    valid 1 Dec 2026
    n13      type         MetaNode                  valid 1 Dec 2026
    n13      rule         r6                        valid 1 Dec 2026
    n13      operation    "if"                      valid 1 Dec 2026
    n14      type         MetaNode                  valid 1 Dec 2026
    n14      rule         r6                        valid 1 Dec 2026
    n14      operation    "exists"                  valid 1 Dec 2026
    n14      parent       n13                       valid 1 Dec 2026
    n15      type         MetaNode                  valid 1 Dec 2026
    n15      rule         r6                        valid 1 Dec 2026
    n15      operation    "read"                    valid 1 Dec 2026
    n15      parent       n14                       valid 1 Dec 2026
    n15      reads        p_amt                     valid 1 Dec 2026
    n16      type         MetaNode                  valid 1 Dec 2026
    n16      rule         r6                        valid 1 Dec 2026
    n16      operation    "≤"                       valid 1 Dec 2026
    n16      parent       n13                       valid 1 Dec 2026
    n17      type         MetaNode                  valid 1 Dec 2026
    n17      rule         r6                        valid 1 Dec 2026
    n17      operation    "read"                    valid 1 Dec 2026
    n17      parent       n16                       valid 1 Dec 2026
    n17      reads        p_amt                     valid 1 Dec 2026
    n18      type         MetaNode                  valid 1 Dec 2026
    n18      rule         r6                        valid 1 Dec 2026
    n18      operation    "read"                    valid 1 Dec 2026
    n18      parent       n16                       valid 1 Dec 2026
    n18      reads        p_clm                     valid 1 Dec 2026
  ask          p_limit.setting_guarded   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       yes

example t_setting_no_who_rule
  kind         compute
  title        t setting no who rule
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          p_disc.setting_guarded   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       no

example t_not_a_setting
  kind         compute
  title        t not a setting
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          p_cname.setting_guarded   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       yes

example c_filled_not_read
  kind         compute
  title        c filled not read
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          p_phone.filled_not_read   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       yes

example c_never_filled_never_read
  kind         compute
  title        c never filled never read
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          p_blood.never_filled_never_read   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       yes

example c_read_by_a_rule
  kind         compute
  title        c read by a rule
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          p_birth.filled_not_read   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       no

example i_unguarded
  kind         compute
  title        i unguarded
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          r5.unguarded_optional   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       yes

example i_guarded
  kind         compute
  title        i guarded
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          r6.unguarded_optional   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       no

example i_no_optional
  kind         compute
  title        i no optional
  explanation  Sample data check.
  zone         WIB
  facts        as in t_setting_guarded
  ask          r4.unguarded_optional   T: 2 Dec 2026   R: 2 Dec 2026 09:00 WIB
  result       no
```

## Case 5: a measure built through the Studio

For D-204: the computed property an insurer's agent builds in the insurer's own module, over the insurance module of [the agent test](../test/Q-03-agent-view/README.md), with the definition the finance manager chose and one example. It passes with 0.325, the answer of the agent test's key.

```uniti
module sejahtera/own@v1
  uses sejahtera/insurance@v1

computed Insurer.health_claim_ratio(period) : number (position), closed
  label.en       Health claim ratio
  label.id       Rasio klaim kesehatan
  definition.en  Claims paid on health policies divided by health premium paid, both
                 by payment date within the period. Chosen by the finance manager.
  personal       no
  rule:
    let claims = all(ClaimPayment, p: p.claim.policy.product.line_of_business = health and p.payment_date in period)
    let premiums = all(PremiumPayment, p: p.premium_bill.policy.product.line_of_business = health and p.payment_date in period)
    if count(premiums) = 0 then not_computable("no health premium paid in the period")
    else (if count(claims) = 0 then 0 IDR else sum(claims, p: p.amount)) ÷ sum(premiums, p: p.amount)

example health_claim_ratio_to_november
  kind         compute
  title        Health claim ratio, January to November
  explanation  The finance manager checked the figure by hand: 32.5%.
  zone         WIB
  facts        recorded 1 Dec 2026 09:00 WIB
    ins   type                 Insurer                                                                             valid 1 Jan 2025
    ins   insurer_name         "PT Asuransi Sejahtera"                                                             valid 1 Jan 2025
    br1   type                 Branch                                                                              valid 1 Jan 2025
    br1   branch_name          "Jakarta"                                                                           valid 1 Jan 2025
    br1   city                 "Jakarta"                                                                           valid 1 Jan 2025
    br2   type                 Branch                                                                              valid 1 Jan 2025
    br2   branch_name          "Medan"                                                                             valid 1 Jan 2025
    br2   city                 "Medan"                                                                             valid 1 Jan 2025
    ag1   type                 Agent                                                                               valid 1 Jan 2025
    ag1   agent_name           "Rudi Hartono"                                                                      valid 1 Jan 2025
    ag1   agent_code           "AG-101"                                                                            valid 1 Jan 2025
    ag1   branch               br1                                                                                 valid 1 Jan 2025
    ag1   commission_rate      15%                                                                                 valid 1 Jan 2025
    ag2   type                 Agent                                                                               valid 1 Jan 2025
    ag2   agent_name           "Melati Putri"                                                                      valid 1 Jan 2025
    ag2   agent_code           "AG-102"                                                                            valid 1 Jan 2025
    ag2   branch               br2                                                                                 valid 1 Jan 2025
    ag2   commission_rate      10%                                                                                 valid 1 Jan 2025
    ph1   type                 Policyholder                                                                        valid 1 Jan 2025
    ph1   holder_name          "PT Maju Bersama"                                                                   valid 1 Jan 2025
    ph1   holder_type          company                                                                             valid 1 Jan 2025
    ph1   city                 "Jakarta"                                                                           valid 1 Jan 2025
    ph2   type                 Policyholder                                                                        valid 1 Jan 2025
    ph2   holder_name          "Bambang Susilo"                                                                    valid 1 Jan 2025
    ph2   holder_type          individual                                                                          valid 1 Jan 2025
    ph2   city                 "Medan"                                                                             valid 1 Jan 2025
    ph3   type                 Policyholder                                                                        valid 1 Jan 2025
    ph3   holder_name          "Lestari Dewi"                                                                      valid 1 Jan 2025
    ph3   holder_type          individual                                                                          valid 1 Jan 2025
    ph3   city                 "Jakarta"                                                                           valid 1 Jan 2025
    ip1   type                 InsuredPerson                                                                       valid 1 Jan 2025
    ip1   insured_name         "Bambang Susilo"                                                                    valid 1 Jan 2025
    ip1   birth_date           1 Apr 1970                                                                          valid 1 Jan 2025
    ip1   policyholder         ph2                                                                                 valid 1 Jan 2025
    ip2   type                 InsuredPerson                                                                       valid 1 Jan 2025
    ip2   insured_name         "Lestari Dewi"                                                                      valid 1 Jan 2025
    ip2   birth_date           15 Aug 1988                                                                         valid 1 Jan 2025
    ip2   policyholder         ph3                                                                                 valid 1 Jan 2025
    ip3   type                 InsuredPerson                                                                       valid 1 Jan 2025
    ip3   insured_name         "Andre Wijaya"                                                                      valid 1 Jan 2025
    ip3   birth_date           3 Mar 1992                                                                          valid 1 Jan 2025
    ip3   policyholder         ph1                                                                                 valid 1 Jan 2025
    ip4   type                 InsuredPerson                                                                       valid 1 Jan 2025
    ip4   insured_name         "Nina Kartika"                                                                      valid 1 Jan 2025
    ip4   birth_date           7 Jul 1995                                                                          valid 1 Jan 2025
    ip4   policyholder         ph1                                                                                 valid 1 Jan 2025
    pr1   type                 Product                                                                             valid 1 Jan 2025
    pr1   product_name         "Sejahtera Health Plus"                                                             valid 1 Jan 2025
    pr1   line_of_business     health                                                                              valid 1 Jan 2025
    pr2   type                 Product                                                                             valid 1 Jan 2025
    pr2   product_name         "Sejahtera Auto Comprehensive"                                                      valid 1 Jan 2025
    pr2   line_of_business     motor                                                                               valid 1 Jan 2025
    bn1   type                 Benefit                                                                             valid 1 Jan 2025
    bn1   product              pr1                                                                                 valid 1 Jan 2025
    bn1   benefit_name         "Rawat inap"                                                                        valid 1 Jan 2025
    bn1   annual_limit         100,000,000 IDR                                                                     valid 1 Jan 2025
    bn2   type                 Benefit                                                                             valid 1 Jan 2025
    bn2   product              pr1                                                                                 valid 1 Jan 2025
    bn2   benefit_name         "Rawat jalan"                                                                       valid 1 Jan 2025
    bn2   annual_limit         10,000,000 IDR                                                                      valid 1 Jan 2025
    bn3   type                 Benefit                                                                             valid 1 Jan 2025
    bn3   product              pr2                                                                                 valid 1 Jan 2025
    bn3   benefit_name         "Kerusakan sendiri"                                                                 valid 1 Jan 2025
    bn3   annual_limit         300,000,000 IDR                                                                     valid 1 Jan 2025
    po1   type                 Policy                                                                              valid 1 Jan 2026
    po1   policy_number        "POL-H-0001"                                                                        valid 1 Jan 2026
    po1   policyholder         ph1                                                                                 valid 1 Jan 2026
    po1   product              pr1                                                                                 valid 1 Jan 2026
    po1   agent                ag1                                                                                 valid 1 Jan 2026
    po1   start_date           1 Jan 2026                                                                          valid 1 Jan 2026
    po1   end_date             1 Jan 2027                                                                          valid 1 Jan 2026
    po1   policy_status        active                                                                              valid 1 Jan 2026
    po1   payment_frequency    annual                                                                              valid 1 Jan 2026
    po2   type                 Policy                                                                              valid 1 Mar 2026
    po2   policy_number        "POL-H-0002"                                                                        valid 1 Mar 2026
    po2   policyholder         ph2                                                                                 valid 1 Mar 2026
    po2   product              pr1                                                                                 valid 1 Mar 2026
    po2   agent                ag2                                                                                 valid 1 Mar 2026
    po2   start_date           1 Mar 2026                                                                          valid 1 Mar 2026
    po2   end_date             1 Mar 2027                                                                          valid 1 Mar 2026
    po2   policy_status        active                                                                              valid 1 Mar 2026
    po2   payment_frequency    semiannual                                                                          valid 1 Mar 2026
    po3   type                 Policy                                                                              valid 1 Feb 2026
    po3   policy_number        "POL-M-0001"                                                                        valid 1 Feb 2026
    po3   policyholder         ph3                                                                                 valid 1 Feb 2026
    po3   product              pr2                                                                                 valid 1 Feb 2026
    po3   agent                ag1                                                                                 valid 1 Feb 2026
    po3   start_date           1 Feb 2026                                                                          valid 1 Feb 2026
    po3   end_date             1 Feb 2027                                                                          valid 1 Feb 2026
    po3   policy_status        active                                                                              valid 1 Feb 2026
    po3   payment_frequency    annual                                                                              valid 1 Feb 2026
    po4   type                 Policy                                                                              valid 1 Jun 2025
    po4   policy_number        "POL-H-0003"                                                                        valid 1 Jun 2025
    po4   policyholder         ph3                                                                                 valid 1 Jun 2025
    po4   product              pr1                                                                                 valid 1 Jun 2025
    po4   agent                ag1                                                                                 valid 1 Jun 2025
    po4   start_date           1 Jun 2025                                                                          valid 1 Jun 2025
    po4   end_date             1 Jun 2026                                                                          valid 1 Jun 2025
    po4   policy_status        expired                                                                             valid 1 Jun 2025
    po4   payment_frequency    annual                                                                              valid 1 Jun 2025
    po5   type                 Policy                                                                              valid 1 Apr 2026
    po5   policy_number        "POL-M-0002"                                                                        valid 1 Apr 2026
    po5   policyholder         ph2                                                                                 valid 1 Apr 2026
    po5   product              pr2                                                                                 valid 1 Apr 2026
    po5   agent                ag2                                                                                 valid 1 Apr 2026
    po5   start_date           1 Apr 2026                                                                          valid 1 Apr 2026
    po5   end_date             1 Apr 2027                                                                          valid 1 Apr 2026
    po5   policy_status        cancelled                                                                           valid 1 Apr 2026
    po5   payment_frequency    annual                                                                              valid 1 Apr 2026
    pm1   type                 PolicyMember                                                                        valid 1 Jan 2026
    pm1   policy               po1                                                                                 valid 1 Jan 2026
    pm1   insured_person       ip3                                                                                 valid 1 Jan 2026
    pm2   type                 PolicyMember                                                                        valid 1 Jan 2026
    pm2   policy               po1                                                                                 valid 1 Jan 2026
    pm2   insured_person       ip4                                                                                 valid 1 Jan 2026
    pm3   type                 PolicyMember                                                                        valid 1 Mar 2026
    pm3   policy               po2                                                                                 valid 1 Mar 2026
    pm3   insured_person       ip1                                                                                 valid 1 Mar 2026
    pm4   type                 PolicyMember                                                                        valid 1 Jun 2025
    pm4   policy               po4                                                                                 valid 1 Jun 2025
    pm4   insured_person       ip2                                                                                 valid 1 Jun 2025
    vh1   type                 Vehicle                                                                             valid 1 Feb 2026
    vh1   policy               po3                                                                                 valid 1 Feb 2026
    vh1   plate_number         "B 1234 XYZ"                                                                        valid 1 Feb 2026
    vh1   make_and_model       "Toyota Avanza"                                                                     valid 1 Feb 2026
    vh1   year_built           2021                                                                                valid 1 Feb 2026
    vh2   type                 Vehicle                                                                             valid 1 Apr 2026
    vh2   policy               po5                                                                                 valid 1 Apr 2026
    vh2   plate_number         "BK 5678 AB"                                                                        valid 1 Apr 2026
    vh2   make_and_model       "Honda HR-V"                                                                        valid 1 Apr 2026
    vh2   year_built           2023                                                                                valid 1 Apr 2026
    pb1   type                 PremiumBill                                                                         valid 1 Jan 2026
    pb1   policy               po1                                                                                 valid 1 Jan 2026
    pb1   bill_date            1 Jan 2026                                                                          valid 1 Jan 2026
    pb1   due_date             31 Jan 2026                                                                         valid 1 Jan 2026
    pb1   premium_amount       12,000,000 IDR                                                                      valid 1 Jan 2026
    pb2   type                 PremiumBill                                                                         valid 1 Mar 2026
    pb2   policy               po2                                                                                 valid 1 Mar 2026
    pb2   bill_date            1 Mar 2026                                                                          valid 1 Mar 2026
    pb2   due_date             31 Mar 2026                                                                         valid 1 Mar 2026
    pb2   premium_amount       6,000,000 IDR                                                                       valid 1 Mar 2026
    pb3   type                 PremiumBill                                                                         valid 1 Sep 2026
    pb3   policy               po2                                                                                 valid 1 Sep 2026
    pb3   bill_date            1 Sep 2026                                                                          valid 1 Sep 2026
    pb3   due_date             30 Sep 2026                                                                         valid 1 Sep 2026
    pb3   premium_amount       6,000,000 IDR                                                                       valid 1 Sep 2026
    pb4   type                 PremiumBill                                                                         valid 1 Feb 2026
    pb4   policy               po3                                                                                 valid 1 Feb 2026
    pb4   bill_date            1 Feb 2026                                                                          valid 1 Feb 2026
    pb4   due_date             28 Feb 2026                                                                         valid 1 Feb 2026
    pb4   premium_amount       8,500,000 IDR                                                                       valid 1 Feb 2026
    pb5   type                 PremiumBill                                                                         valid 1 Apr 2026
    pb5   policy               po5                                                                                 valid 1 Apr 2026
    pb5   bill_date            1 Apr 2026                                                                          valid 1 Apr 2026
    pb5   due_date             30 Apr 2026                                                                         valid 1 Apr 2026
    pb5   premium_amount       9,000,000 IDR                                                                       valid 1 Apr 2026
    pb6   type                 PremiumBill                                                                         valid 1 Jun 2025
    pb6   policy               po4                                                                                 valid 1 Jun 2025
    pb6   bill_date            1 Jun 2025                                                                          valid 1 Jun 2025
    pb6   due_date             30 Jun 2025                                                                         valid 1 Jun 2025
    pb6   premium_amount       4,000,000 IDR                                                                       valid 1 Jun 2025
    pp1   type                 PremiumPayment                                                                      valid 20 Jan 2026
    pp1   premium_bill         pb1                                                                                 valid 20 Jan 2026
    pp1   payment_date         20 Jan 2026                                                                         valid 20 Jan 2026
    pp1   amount               12,000,000 IDR                                                                      valid 20 Jan 2026
    pp2   type                 PremiumPayment                                                                      valid 10 Mar 2026
    pp2   premium_bill         pb2                                                                                 valid 10 Mar 2026
    pp2   payment_date         10 Mar 2026                                                                         valid 10 Mar 2026
    pp2   amount               6,000,000 IDR                                                                       valid 10 Mar 2026
    pp3   type                 PremiumPayment                                                                      valid 15 Sep 2026
    pp3   premium_bill         pb3                                                                                 valid 15 Sep 2026
    pp3   payment_date         15 Sep 2026                                                                         valid 15 Sep 2026
    pp3   amount               6,000,000 IDR                                                                       valid 15 Sep 2026
    pp4   type                 PremiumPayment                                                                      valid 5 Feb 2026
    pp4   premium_bill         pb4                                                                                 valid 5 Feb 2026
    pp4   payment_date         5 Feb 2026                                                                          valid 5 Feb 2026
    pp4   amount               8,500,000 IDR                                                                       valid 5 Feb 2026
    pp5   type                 PremiumPayment                                                                      valid 10 Apr 2026
    pp5   premium_bill         pb5                                                                                 valid 10 Apr 2026
    pp5   payment_date         10 Apr 2026                                                                         valid 10 Apr 2026
    pp5   amount               9,000,000 IDR                                                                       valid 10 Apr 2026
    pp6   type                 PremiumPayment                                                                      valid 10 Jun 2025
    pp6   premium_bill         pb6                                                                                 valid 10 Jun 2025
    pp6   payment_date         10 Jun 2025                                                                         valid 10 Jun 2025
    pp6   amount               4,000,000 IDR                                                                       valid 10 Jun 2025
    pv1   type                 Provider                                                                            valid 1 Jan 2025
    pv1   provider_name        "RS Medika Utama"                                                                   valid 1 Jan 2025
    pv1   provider_type        hospital                                                                            valid 1 Jan 2025
    pv1   city                 "Jakarta"                                                                           valid 1 Jan 2025
    pv1   in_network           yes                                                                                 valid 1 Jan 2025
    pv2   type                 Provider                                                                            valid 1 Jan 2025
    pv2   provider_name        "Klinik Sehat Sentosa"                                                              valid 1 Jan 2025
    pv2   provider_type        clinic                                                                              valid 1 Jan 2025
    pv2   city                 "Jakarta"                                                                           valid 1 Jan 2025
    pv2   in_network           yes                                                                                 valid 1 Jan 2025
    pv3   type                 Provider                                                                            valid 1 Jan 2025
    pv3   provider_name        "Bengkel Jaya Motor"                                                                valid 1 Jan 2025
    pv3   provider_type        workshop                                                                            valid 1 Jan 2025
    pv3   city                 "Jakarta"                                                                           valid 1 Jan 2025
    pv3   in_network           yes                                                                                 valid 1 Jan 2025
    pv4   type                 Provider                                                                            valid 1 Jan 2025
    pv4   provider_name        "RS Harapan Medan"                                                                  valid 1 Jan 2025
    pv4   provider_type        hospital                                                                            valid 1 Jan 2025
    pv4   city                 "Medan"                                                                             valid 1 Jan 2025
    pv4   in_network           no                                                                                  valid 1 Jan 2025
    ad1   type                 Adjuster                                                                            valid 1 Jan 2025
    ad1   adjuster_name        "Fajar Nugroho"                                                                     valid 1 Jan 2025
    ad2   type                 Adjuster                                                                            valid 1 Jan 2025
    ad2   adjuster_name        "Wulan Sari"                                                                        valid 1 Jan 2025
    cl1   type                 Claim                                                                               valid 15 May 2026
    cl1   claim_number         "CLM-0001"                                                                          valid 15 May 2026
    cl1   policy               po1                                                                                 valid 15 May 2026
    cl1   insured_person       ip3                                                                                 valid 15 May 2026
    cl1   provider             pv1                                                                                 valid 15 May 2026
    cl1   incident_date        10 May 2026                                                                         valid 15 May 2026
    cl1   claim_date           15 May 2026                                                                         valid 15 May 2026
    cl1   claim_status         paid                                                                                valid 15 May 2026
    cl1   loss_description     "Rawat inap 3 hari karena demam berdarah"                                           valid 15 May 2026
    ci1   type                 ClaimItem                                                                           valid 15 May 2026
    ci1   claim                cl1                                                                                 valid 15 May 2026
    ci1   benefit              bn1                                                                                 valid 15 May 2026
    ci1   claimed_amount       5,000,000 IDR                                                                       valid 15 May 2026
    as1   type                 ClaimAssessment                                                                     valid 20 May 2026
    as1   claim                cl1                                                                                 valid 20 May 2026
    as1   adjuster             ad1                                                                                 valid 20 May 2026
    as1   assessment_date      20 May 2026                                                                         valid 20 May 2026
    as1   approved_amount      4,500,000 IDR                                                                       valid 20 May 2026
    as1   assessment_notes     "Kamar melebihi hak kelas, selisih tidak ditanggung"                                valid 20 May 2026
    cp1   type                 ClaimPayment                                                                        valid 1 Jun 2026
    cp1   claim                cl1                                                                                 valid 1 Jun 2026
    cp1   payment_date         1 Jun 2026                                                                          valid 1 Jun 2026
    cp1   amount               4,500,000 IDR                                                                       valid 1 Jun 2026
    cl2   type                 Claim                                                                               valid 5 Jul 2026
    cl2   claim_number         "CLM-0002"                                                                          valid 5 Jul 2026
    cl2   policy               po2                                                                                 valid 5 Jul 2026
    cl2   insured_person       ip1                                                                                 valid 5 Jul 2026
    cl2   provider             pv4                                                                                 valid 5 Jul 2026
    cl2   incident_date        1 Jul 2026                                                                          valid 5 Jul 2026
    cl2   claim_date           5 Jul 2026                                                                          valid 5 Jul 2026
    cl2   claim_status         paid                                                                                valid 5 Jul 2026
    cl2   loss_description     "Operasi usus buntu darurat"                                                        valid 5 Jul 2026
    ci2   type                 ClaimItem                                                                           valid 5 Jul 2026
    ci2   claim                cl2                                                                                 valid 5 Jul 2026
    ci2   benefit              bn1                                                                                 valid 5 Jul 2026
    ci2   claimed_amount       3,300,000 IDR                                                                       valid 5 Jul 2026
    as2   type                 ClaimAssessment                                                                     valid 10 Jul 2026
    as2   claim                cl2                                                                                 valid 10 Jul 2026
    as2   adjuster             ad2                                                                                 valid 10 Jul 2026
    as2   assessment_date      10 Jul 2026                                                                         valid 10 Jul 2026
    as2   approved_amount      3,300,000 IDR                                                                       valid 10 Jul 2026
    cp2   type                 ClaimPayment                                                                        valid 20 Jul 2026
    cp2   claim                cl2                                                                                 valid 20 Jul 2026
    cp2   payment_date         20 Jul 2026                                                                         valid 20 Jul 2026
    cp2   amount               3,300,000 IDR                                                                       valid 20 Jul 2026
    cl3   type                 Claim                                                                               valid 15 Oct 2026
    cl3   claim_number         "CLM-0003"                                                                          valid 15 Oct 2026
    cl3   policy               po1                                                                                 valid 15 Oct 2026
    cl3   insured_person       ip4                                                                                 valid 15 Oct 2026
    cl3   provider             pv2                                                                                 valid 15 Oct 2026
    cl3   incident_date        10 Oct 2026                                                                         valid 15 Oct 2026
    cl3   claim_date           15 Oct 2026                                                                         valid 15 Oct 2026
    cl3   claim_status         submitted                                                                           valid 15 Oct 2026
    cl3   loss_description     "Rawat jalan, batuk dan demam"                                                      valid 15 Oct 2026
    ci3   type                 ClaimItem                                                                           valid 15 Oct 2026
    ci3   claim                cl3                                                                                 valid 15 Oct 2026
    ci3   benefit              bn2                                                                                 valid 15 Oct 2026
    ci3   claimed_amount       315,000 IDR                                                                         valid 15 Oct 2026
    cl4   type                 Claim                                                                               valid 5 Nov 2026
    cl4   claim_number         "CLM-0004"                                                                          valid 5 Nov 2026
    cl4   policy               po3                                                                                 valid 5 Nov 2026
    cl4   provider             pv3                                                                                 valid 5 Nov 2026
    cl4   incident_date        1 Nov 2026                                                                          valid 5 Nov 2026
    cl4   claim_date           5 Nov 2026                                                                          valid 5 Nov 2026
    cl4   claim_status         under_review                                                                        valid 5 Nov 2026
    cl4   loss_description     "Mobil ditabrak dari belakang di tol, bemper dan lampu belakang rusak"              valid 5 Nov 2026
    ci4   type                 ClaimItem                                                                           valid 5 Nov 2026
    ci4   claim                cl4                                                                                 valid 5 Nov 2026
    ci4   benefit              bn3                                                                                 valid 5 Nov 2026
    ci4   claimed_amount       12,000,000 IDR                                                                      valid 5 Nov 2026
    cl5   type                 Claim                                                                               valid 20 Sep 2026
    cl5   claim_number         "CLM-0005"                                                                          valid 20 Sep 2026
    cl5   policy               po2                                                                                 valid 20 Sep 2026
    cl5   insured_person       ip1                                                                                 valid 20 Sep 2026
    cl5   provider             pv4                                                                                 valid 20 Sep 2026
    cl5   incident_date        15 Sep 2026                                                                         valid 20 Sep 2026
    cl5   claim_date           20 Sep 2026                                                                         valid 20 Sep 2026
    cl5   claim_status         under_review                                                                        valid 20 Sep 2026
    cl5   loss_description     "Rawat inap pneumonia lima hari"                                                    valid 20 Sep 2026
    ci5   type                 ClaimItem                                                                           valid 20 Sep 2026
    ci5   claim                cl5                                                                                 valid 20 Sep 2026
    ci5   benefit              bn1                                                                                 valid 20 Sep 2026
    ci5   claimed_amount       8,000,000 IDR                                                                       valid 20 Sep 2026
    cl6   type                 Claim                                                                               valid 1 Oct 2026
    cl6   claim_number         "CLM-0006"                                                                          valid 1 Oct 2026
    cl6   policy               po3                                                                                 valid 1 Oct 2026
    cl6   provider             pv3                                                                                 valid 1 Oct 2026
    cl6   incident_date        20 Sep 2026                                                                         valid 1 Oct 2026
    cl6   claim_date           1 Oct 2026                                                                          valid 1 Oct 2026
    cl6   claim_status         approved                                                                            valid 1 Oct 2026
    cl6   loss_description     "Kaca depan pecah terkena batu"                                                     valid 1 Oct 2026
    ci6   type                 ClaimItem                                                                           valid 1 Oct 2026
    ci6   claim                cl6                                                                                 valid 1 Oct 2026
    ci6   benefit              bn3                                                                                 valid 1 Oct 2026
    ci6   claimed_amount       4,000,000 IDR                                                                       valid 1 Oct 2026
    as6   type                 ClaimAssessment                                                                     valid 10 Oct 2026
    as6   claim                cl6                                                                                 valid 10 Oct 2026
    as6   adjuster             ad1                                                                                 valid 10 Oct 2026
    as6   assessment_date      10 Oct 2026                                                                         valid 10 Oct 2026
    as6   approved_amount      3,500,000 IDR                                                                       valid 10 Oct 2026
    as6   assessment_notes     "Harga kaca disesuaikan dengan harga pasar"                                         valid 10 Oct 2026
    en1   type                 Endorsement                                                                         valid 1 Jul 2026
    en1   policy               po1                                                                                 valid 1 Jul 2026
    en1   endorsement_date     1 Jul 2026                                                                          valid 1 Jul 2026
    en1   change_description   "Tambah peserta karyawan baru mulai Juli"                                           valid 1 Jul 2026
    en1   premium_change       1,500,000 IDR                                                                       valid 1 Jul 2026
    cn1   type                 Cancellation                                                                        valid 1 Aug 2026
    cn1   policy               po5                                                                                 valid 1 Aug 2026
    cn1   cancellation_date    1 Aug 2026                                                                          valid 1 Aug 2026
    cn1   cancellation_reason  "Mobil dijual"                                                                      valid 1 Aug 2026
    cn1   refund_amount        2,000,000 IDR                                                                       valid 1 Aug 2026
    cp_1  type                 Complaint                                                                           valid 15 Nov 2026
    cp_1  policyholder         ph2                                                                                 valid 15 Nov 2026
    cp_1  claim                cl5                                                                                 valid 15 Nov 2026
    cp_1  complaint_date       15 Nov 2026                                                                         valid 15 Nov 2026
    cp_1  channel              call_center                                                                         valid 15 Nov 2026
    cp_1  complaint_text       "Klaim rawat inap sudah dua bulan belum diputuskan, dokumen diminta berulang kali"  valid 15 Nov 2026
    cp_2  type                 Complaint                                                                           valid 1 Oct 2026
    cp_2  policyholder         ph1                                                                                 valid 1 Oct 2026
    cp_2  complaint_date       1 Oct 2026                                                                          valid 1 Oct 2026
    cp_2  channel              email                                                                               valid 1 Oct 2026
    cp_2  complaint_text       "Kartu peserta karyawan baru belum dikirim"                                         valid 1 Oct 2026
  ask          ins.health_claim_ratio(range(1 Jan 2026, 1 Dec 2026))   T: 30 Nov 2026   R: 1 Dec 2026 12:00
  result       0.325
```
