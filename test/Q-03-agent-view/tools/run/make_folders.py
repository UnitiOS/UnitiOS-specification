import os
OUT = r'C:\Users\fareza\Desktop\Uniti\agent-test'
START = {'map-and-cards': 'Start with `model/map.md`; open `model/cards/<Concept>.md` for the full cards of a concept.',
         'stored': 'Start with `model/about.md`; the cards are in `model/module.json`.'}
README = """# Your task

You are the assistant of an organisation. People there ask you questions in Indonesian. You cannot see their data: you see only the organisation's **model**, which says what the data means. The model is in the folder `model/`. {start} `model/formula-language.md` is the formula language.

Answer each question in `questions.md` by saying where in the model the answer lies, or how to compute it, or what to record. Use only the files in this folder.

## How to answer

Answer every question, in English, in this form:

```
## <question id>
answer_kind:  lookup | formula | action | not_in_model
where:        <Concept.property, with the path from the thing asked about, e.g. Invoice.customer → Customer.name>
free_text:    yes | no   (is the answer in a free-text property, to be read rather than computed?)
formula:      <for answer_kind formula only: an expression in the formula language>
T:            <for formula only: the moment the formula is computed at>
action:       <for answer_kind action only: the kind of action's name>
parts:        <for action only: one line per part, name = value>
notes:        <anything the person should know: assumptions, limits, what you could not find>
```

Rules:

- **Never invent.** Name only concepts, properties, computed properties, and kinds of action that exist in the model. If the model does not hold what is asked, answer `not_in_model` and say what is missing.
- **Formulas** are free questions: they belong to no entity, so reach entities with `all(Concept, x: …)`. You may use `let` lines; the last line is the result. `T` is the moment of the question. Use the model's computed properties where they fit. The formula will be run, as written, on the organisation's data.
- **Actions** are written only through the model's kinds of action. Give every required part. For a part that points to an entity, name the entity as the person did (a number or a name).
- When you finish, end with a section `## Files read` listing every file you opened.
"""
Q = {
 'trading': [
  ('T1', 'Siapa sales yang pegang Toko Maju?'),
  ('T2', 'Berapa stok Tenda Dome 4 Orang di Gudang Cakung sekarang?'),
  ('T3', 'Kapan jatuh tempo faktur INV-1003?'),
  ('T4', 'Pelanggan mana saja yang piutangnya sudah melewati plafon?'),
  ('T5', 'Barang apa saja yang sudah harus di-PO ulang?'),
  ('T6', 'Omzet bersih bulan Oktober 2026 berapa?'),
  ('T7', 'Total piutang yang sudah lewat jatuh tempo per 15 November 2026 berapa?'),
  ('T8', 'Berapa biaya iklan Instagram kita bulan lalu?'),
  ('T9', 'Apa keluhan pelanggan yang paling sering soal tenda?'),
  ('T10', 'Tolong catat Toko Maju bayar 12,8 juta via transfer hari ini untuk faktur INV-1001.'),
 ],
 'clinic': [
  ('C1', 'Nomor rekam medis pasien Siti Aminah berapa?'),
  ('C2', 'Hasil gula darah puasa Bu Siti tanggal 17 Oktober di luar normal tidak?'),
  ('C3', 'Dokter Andi tarif konsultasinya berapa?'),
  ('C4', 'Obat apa yang stoknya sudah menipis?'),
  ('C5', 'Siapa pasien yang masih nunggak di kasir?'),
  ('C6', 'Berapa persen janji temu bulan Oktober yang pasiennya tidak datang?'),
  ('C7', 'Total tagihan semua kunjungan pasien BPJS bulan Oktober berapa?'),
  ('C8', 'Berapa lama rata-rata pasien menunggu di ruang tunggu?'),
  ('C9', 'Apa saja keluhan pasien soal pelayanan kami bulan Oktober?'),
  ('C10', 'Pasien Agus Salim tidak datang ke janji temu tanggal 3 Oktober, tolong dicatat.'),
 ],
 'insurance': [
  ('I1', 'Polis POL-H-0002 dijual agen siapa?'),
  ('I2', 'Klaim CLM-0005 statusnya apa sekarang?'),
  ('I3', 'Limit rawat inap produk Health Plus berapa?'),
  ('I4', 'Polis mana saja yang masih aktif?'),
  ('I5', 'Nasabah mana yang preminya masih nunggak?'),
  ('I6', 'Rasio klaim produk kesehatan tahun ini sampai akhir November berapa?'),
  ('I7', 'Ada berapa klaim yang sudah lebih dari 30 hari belum diputuskan, per 30 November 2026?'),
  ('I8', 'Berapa cadangan klaim IBNR kita?'),
  ('I9', 'Kenapa saja nasabah komplain soal klaim?'),
  ('I10', 'Klaim CLM-0004 disetujui Fajar hari ini sebesar 10 juta, catatan: bemper diganti, lampu diperbaiki.'),
 ]}
TODAY = {'trading': ('16 November 2026', 'T10'), 'clinic': ('2 December 2026', None), 'insurance': ('1 December 2026', 'I10')}
for dom, qs in Q.items():
    for form in START:
        d = os.path.join(OUT, '%s-%s' % (dom, form))
        open(os.path.join(d, 'README.md'), 'w', encoding='utf-8').write(README.format(start=START[form]))
        today = TODAY[dom][0]
        L = ['# Questions', '', 'Each question is asked on its own, in the person\'s words. Unless a question names a day, it is asked on **%s**, 10:00 WIB.' % today, '']
        for qid, text in qs:
            L += ['## %s' % qid, '', '> ' + text, '']
        open(os.path.join(d, 'questions.md'), 'w', encoding='utf-8').write('\n'.join(L))
print('ok')
