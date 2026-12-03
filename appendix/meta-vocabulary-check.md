# Check of the meta view's vocabulary

*Run 3 Dec 2026 for D-203. Cited by [C2 rules and examples](../spec/3-components/c2-model-store/05-rules-and-examples.md#calculation-rules-and-constraints), point 6.*

A small meta vocabulary, six concepts of the full one: module, concept card, property card, a line of "applies to", a formula, and a node of a formula. Three quality rules are written over it as ordinary computed properties, and run by the standard's reference calculator on meta facts written by hand for three domains:

- the mandatory rule on settings (trading);
- two health measures (clinic);
- the Studio's warning on an optional value compared unguarded (insurance).

**Result: 9 of 9 examples pass.** The first run failed one example, and that failure is a finding: the warning's own rule compared the parent of a node without guarding the root, which has none. That is the very trap the warning finds.

`value_count` stands for addition D of D-203: a number given by the system from the kernel, since a formula cannot count the facts of a property known only as a meta entity. Kinds are written as text here; the full vocabulary uses choice lists.

**To run** (from `uniti-standard/reference`): `python -m calculator.examples ../../system-design/appendix/meta-vocabulary-check.md`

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
