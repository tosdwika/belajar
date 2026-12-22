# Proyek 2: menguji aturan asisten

**Intinya:** kapan AI boleh menjawab dan kapan harus menyerahkan ke manusia adalah aturan paling penting di asisten pelanggan. Aturan ini harus dites.

**Analogi:** satpam gedung. Ia harus tahu siapa yang boleh masuk, dan kapan harus memanggil atasan.

## Aturan Toko Sinau

Asisten **menjawab** sendiri kalau semuanya terpenuhi:

1. Topiknya **ongkir** atau **retur**.
2. Tingkat keyakinannya **80 atau lebih**.
3. Pelanggan **tidak sedang marah**.

Selain itu, obrolan diserahkan ke **manusia**. Topik **pembayaran** selalu ke manusia, karena menyangkut uang.

## Kenapa dites lewat batasnya

Kesalahan paling sering ada di perbatasan: keyakinan tepat 80, atau topik yang benar tapi pelanggannya marah. Kalau sudah belajar materi QA, kamu mengenal cara ini sebagai nilai batas.

Angka keyakinan yang disebut model sendiri belum tentu bisa dipercaya. Lebih baik pakai skor pencarian atau hasil pemeriksaan yang sudah kamu uji ke data nyata.

## Coba sendiri

[Latihan: Jawab atau serahkan?](/exercises/ai14_02_jawab_atau_serahkan)
