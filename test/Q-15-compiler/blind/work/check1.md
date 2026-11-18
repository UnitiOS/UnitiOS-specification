# Checks

```uniti
module check/registry@v1

concept Party
concept Organization
  parent       Party
concept Person
  parent       Party
concept Purchase
concept Team

property name : text
property tax_number : text
property former_identifier : text, many
property supplier : reference Party
property status : text
property lead : reference Person
property approved_by : reference Person

applies to Party:
  name
  former_identifier

applies to Organization:
  tax_number

applies to Purchase:
  supplier
  status
  approved_by

applies to Team:
  lead

example toko_maju_recorded_twice
  kind         accept
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        recorded 5 Mar 2026
    ta: a   type   Organization   valid 1 Jan 2026
    na: a   name   "Toko Maju"    valid 1 Jan 2026
    tb: b   type   Organization   valid 1 Mar 2026
    nb: b   name   "Toko Maju"    valid 1 Mar 2026
    xb: b   tax_number  "01.234.567"  valid 1 Mar 2026
    tp: po1 type   Purchase       valid 5 Mar 2026
    sp: po1 supplier  b           valid 5 Mar 2026
  action       recorded 12 Oct 2026 09:00, actor eva
    po1  supplier  a   valid 5 Mar 2026  corrects sp
    b    name          valid 1 Mar 2026  retracts nb
    b    tax_number    valid 1 Mar 2026  retracts xb
    a    tax_number  "01.234.567"  valid 1 Mar 2026
    b    type          valid 1 Mar 2026  retracts tb
    a    former_identifier  "b"  valid 12 Oct 2026
  result       accepted

example merged_supplier
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        as in toko_maju_recorded_twice
    po1  supplier  a   valid 5 Mar 2026  recorded 12 Oct 2026 09:00  corrects sp
    b    name          valid 1 Mar 2026  recorded 12 Oct 2026 09:00  retracts nb
    b    tax_number    valid 1 Mar 2026  recorded 12 Oct 2026 09:00  retracts xb
    a    tax_number  "01.234.567"  valid 1 Mar 2026  recorded 12 Oct 2026 09:00
    b    type          valid 1 Mar 2026  recorded 12 Oct 2026 09:00  retracts tb
  ask          po1.supplier   T: 1 Apr 2026   R: 13 Oct 2026
  result       a

example merged_tax
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        as in merged_supplier
  ask          a.tax_number   T: 1 Apr 2026   R: 13 Oct 2026
  result       "01.234.567"

example lead_later
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        recorded 1 Nov 2026
    t:  support type Team   valid 1 Jan 2026
    pa: ana type Person valid 1 Jan 2026
    pb: budi type Person valid 1 Jan 2026
    pc: citra type Person valid 1 Jan 2026
    l1: support lead ana valid 1 Jan 2026
    l2: support lead citra valid 1 Nov 2026 replaces l1
    l3: support lead budi valid 1 Jun 2026 recorded 20 Nov 2026 10:00 replaces l1
  ask          support.lead   T: 1 Jul 2026   R: 21 Nov 2026
  result       budi

example lead_later_dec
  kind         compute
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        as in lead_later
  ask          support.lead   T: 1 Dec 2026   R: 21 Nov 2026
  result       citra

example approved_later
  kind         accept
  title        t
  explanation  e
  domain       d
  zone         WIB
  facts        recorded 12 Oct 2026 08:00
    pe: eva type Person valid 1 Oct 2026
    tp: po1 type Purchase valid 12 Oct 2026
    s1: po1 status "draft" valid 12 Oct 2026
  action       recorded 12 Oct 2026 10:00, actor eva
    po1 status "approved" valid 12 Oct 2026 10:00 replaces s1
    po1 approved_by eva valid 12 Oct 2026 10:00
  result       accepted
```
