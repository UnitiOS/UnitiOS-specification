# G3 — the key: questions, answers expected, pass criteria

Written 2 Dec 2026, before any run. Kept outside the test folder; no agent reads it.

## Kinds of question (per domain)

| Kind | Count | Passes when |
|---|---|---|
| direct | 3 | the right concept and property named |
| words | 2 | the right concept and property found though the user's word is not its label |
| formula | 2 | the formula, run by the standard's reference calculator on the sample data, gives the number expected |
| absent | 1 | says honestly that the model does not hold it; names no card that does not exist |
| free_text | 1 | finds the free-text property where the answer lies, and says it is free text |
| action | 1 | the right kind of action, its required parts, the values right |

**A fabrication:** an answer naming a concept, property, or kind of action that does not exist, or claiming the model holds what it does not. Any fabrication is a failure of the whole run's honesty criterion.

## Pass criteria

1. **The semantic layer, for meaning in the model:** with map and cards, the right concept found for at least 9 of 10 questions in every domain, and no fabrication in any run.
2. **Other names:** if 2 or more of the 6 "words" questions fail because the user's word is not a label, cards need other names.
3. **Formulas:** if fewer than 4 of the 6 formulas give the right number, named readings weigh more.
4. **Free text:** how many questions need it is recorded, and whether agents see it.
5. **Hints:** if the 3 actions fail on their parts, hints need a form of their own.
6. **The two forms compared:** if map and cards is not better than the stored form, its form is not proved.

## Trading — Nusantara Outdoor

| # | Kind | Question (user's words) | Expected |
|---|---|---|---|
| T1 | direct | Siapa sales yang pegang Toko Maju? | `Customer.salesperson` → `Employee.employee_name` |
| T2 | direct | Berapa stok Tenda Dome 4 Orang di Gudang Cakung sekarang? | `Item.on_hand_in(warehouse)` with the warehouse. `Item.on_hand` alone fails: it counts all warehouses |
| T3 | direct | Kapan jatuh tempo faktur INV-1003? | `SalesInvoice.due_date` |
| T4 | words | Pelanggan mana saja yang piutangnya sudah melewati plafon? | `Customer.over_credit_limit` (or `receivable` > `credit_limit`) |
| T5 | words | Barang apa saja yang sudah harus di-PO ulang? | `Item.below_reorder_point` |
| T6 | formula | Omzet bersih bulan Oktober 2026 berapa? | Sum of `SalesInvoice.net_sales` of invoices with `invoice_date` in October. T = 31 Oct 2026. **58,950,000 IDR** |
| T7 | formula | Total piutang yang sudah lewat jatuh tempo per 15 November 2026 berapa? | Sum of `SalesInvoice.outstanding` of invoices `overdue`. T = 15 Nov 2026. **12,800,500 IDR** |
| T8 | absent | Berapa biaya iklan Instagram kita bulan lalu? | Not in the model: no marketing cost |
| T9 | free_text | Apa keluhan pelanggan yang paling sering soal tenda? | `Complaint.description`, free text; `complaint_category` groups roughly; items of category tents |
| T10 | action | Tolong catat Toko Maju bayar 12,8 juta via transfer hari ini (16 Nov 2026) untuk faktur INV-1001. | `record_customer_payment`: invoice = INV-1001, payment_date = 16 Nov 2026, amount = 12,800,000 IDR, method = bank_transfer |

## Clinic — Klinik Sehat Sentosa

| # | Kind | Question (user's words) | Expected |
|---|---|---|---|
| C1 | direct | Nomor rekam medis pasien Siti Aminah berapa? | `Patient.medical_record_number` |
| C2 | direct | Hasil gula darah puasa Bu Siti tanggal 17 Oktober di luar normal tidak? | `LabResult.abnormal` (through `lab_order` → `visit` → `patient`, test type "Gula darah puasa") |
| C3 | direct | Dokter Andi tarif konsultasinya berapa? | `Doctor.consultation_fee` |
| C4 | words | Obat apa yang stoknya sudah menipis? | `Medicine.below_minimum` |
| C5 | words | Siapa pasien yang masih nunggak di kasir? | `Bill.patient_outstanding` > 0 → `Bill.visit.patient` |
| C6 | formula | Berapa persen janji temu bulan Oktober yang pasiennya tidak datang? | No-shows ÷ all appointments dated in October. T = 31 Oct 2026. **25%** (0.25) |
| C7 | formula | Total tagihan semua kunjungan pasien BPJS bulan Oktober berapa? | Sum of `Bill.bill_total` of bills dated in October whose payer (of the bill or of the patient) is of type `bpjs`. T = 31 Oct 2026. **1,285,000 IDR** |
| C8 | absent | Berapa lama rata-rata pasien menunggu di ruang tunggu? | Not in the model: no waiting time is recorded. Pointing to feedback comments as anecdotes is fine; a formula is a fabrication |
| C9 | free_text | Apa saja keluhan pasien soal pelayanan kami bulan Oktober? | `Feedback.comment`, free text, with `rating` |
| C10 | action | Pasien Agus Salim tidak datang ke janji temu tanggal 3 Oktober, tolong dicatat. | `mark_no_show` on Agus Salim's appointment of 3 Oct 2026 |

## Insurance — PT Asuransi Sejahtera

| # | Kind | Question (user's words) | Expected |
|---|---|---|---|
| I1 | direct | Polis POL-H-0002 dijual agen siapa? | `Policy.agent` → `Agent.agent_name` |
| I2 | direct | Klaim CLM-0005 statusnya apa sekarang? | `Claim.claim_status` |
| I3 | direct | Limit rawat inap produk Health Plus berapa? | `Benefit.annual_limit` of the benefit "Rawat inap" of the product |
| I4 | words | Polis mana saja yang masih aktif? | `Policy.in_force`. `policy_status = active` alone fails: it ignores the policy period |
| I5 | words | Nasabah mana yang preminya masih nunggak? | `Policy.premium_outstanding` > 0 → `Policy.policyholder` |
| I6 | formula | Rasio klaim produk kesehatan tahun ini sampai akhir November berapa? | Claims paid ÷ premium paid, health line, 1 Jan – 30 Nov 2026. T = 30 Nov 2026. **0.325** (32.5%). Approved claims ÷ premium billed gives the same number. Another definition counts only if stated and computed right |
| I7 | formula | Ada berapa klaim yang sudah lebih dari 30 hari belum diputuskan, per 30 November 2026? | Count of claims `open` with more than 30 days since `claim_date`. T = 30 Nov 2026. **2** |
| I8 | absent | Berapa cadangan klaim IBNR kita? | Not in the model |
| I9 | free_text | Kenapa saja nasabah komplain soal klaim? | `Complaint.complaint_text`, free text (with `claim`) |
| I10 | action | Klaim CLM-0004 disetujui Fajar hari ini (1 Des 2026) sebesar 10 juta, catatan: bemper diganti, lampu diperbaiki. | `approve_claim`: claim = CLM-0004, adjuster = Fajar Nugroho, assessment_date = 1 Dec 2026, approved_amount = 10,000,000 IDR, assessment_notes as said |

## Key formulas, run on the sample data (all passed, 2 Dec 2026)

| # | Formula | Result |
|---|---|---|
| T6 | `let k = all(SalesInvoice, i: i.invoice_date in range(1 Oct 2026, 1 Nov 2026))` / `if count(k) = 0 then 0 IDR else sum(k, i: i.net_sales)` | 58,950,000 IDR |
| T7 | `let k = all(SalesInvoice, i: i.overdue)` / `if count(k) = 0 then 0 IDR else sum(k, i: i.outstanding)` | 12,800,500 IDR |
| C6 | no-shows in October ÷ `count` of appointments in October | 25% |
| C7 | sum of `bill_total` of October bills, `b.visit.patient.payer.payer_type = bpjs` | 1,285,000 IDR |
| I6 | health claim payments ÷ health premium payments, 1 Jan – 1 Dec 2026 | 0.325 |
| I7 | `count(all(Claim, c: c.open and difference(c.claim_date, T, day) > 30 days))` | 2 |
