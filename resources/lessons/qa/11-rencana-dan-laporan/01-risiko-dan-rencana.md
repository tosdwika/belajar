# Risiko dan rencana test

**Intinya:** waktu testing selalu kurang. Tes dulu yang paling berbahaya kalau rusak.

**Analogi:** sebelum mudik, kamu mengecek rem dan ban lebih dulu, bukan radio.

## Menghitung risiko

Beri nilai 1 sampai 5 untuk dua hal, lalu kalikan:

**risiko = kemungkinan rusak x dampak kalau rusak**

| Fitur | Kemungkinan | Dampak | Risiko |
|-------|-------------|--------|--------|
| Pembayaran (baru ditulis ulang) | 4 | 5 | 20 |
| Pencarian | 3 | 3 | 9 |
| Halaman Tentang Kami | 1 | 1 | 1 |

Yang nilainya paling besar dites paling dulu dan paling teliti.

## Isi rencana test

Rencana test tidak harus panjang. Satu halaman cukup kalau menjawab ini:

1. **Yang dites** dan **yang tidak dites** (ruang lingkup).
2. **Caranya**: manual, otomatis, atau keduanya.
3. **Siapa** dan **kapan**.
4. **Lingkungan dan data** yang dibutuhkan.
5. **Risiko** yang diketahui.
6. **Syarat mulai** (*entry criteria*), misalnya aplikasi sudah terpasang dan smoke test lulus.
7. **Syarat selesai** (*exit criteria*), misalnya semua test prioritas tinggi sudah dijalankan dan tidak ada bug parah yang terbuka.

Menulis yang **tidak** dites sama pentingnya, supaya tidak ada yang salah sangka.

## Coba sendiri

[Latihan: Mana yang dites dulu?](/exercises/qa11_01_hitung_risiko)
