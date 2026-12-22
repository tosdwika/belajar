# Temperature: seberapa bebas model memilih

**Intinya:** temperature mengatur apakah model selalu memilih tebakan paling mungkin, atau sesekali mencoba yang lain.

**Analogi:** memesan makanan. Temperature rendah selalu memesan menu favorit. Temperature tinggi suka mencoba menu lain.

| Temperature | Hasilnya | Cocok untuk |
|-------------|----------|-------------|
| rendah, misalnya 0 | mirip-mirip terus | mengambil data dari teks, memberi label |
| tinggi, misalnya 1 | lebih beragam | ide nama produk, cerita |

## Pengatur lain

- **Top-k**: hanya memilih dari sekian tebakan teratas. Top-k 3 berarti tiga teratas.
- **Top-p**: hanya memilih dari tebakan teratas yang jumlah peluangnya mencapai batas. Top-p 0,9 berarti sampai 90%.
- **Max tokens**: batas panjang jawaban. Kalau terlalu kecil, jawaban terpotong di tengah.

Tidak semua model menyediakan semua pengatur ini, jadi baca dokumentasi modelnya.

## Temperature 0 belum tentu selalu sama

Hasilnya jadi lebih stabil, tapi masih bisa berbeda sedikit. Dan stabil tidak sama dengan benar. Model bisa salah dengan jawaban yang sama terus.

## Coba sendiri

[Latihan: Pilih pengaturannya](/exercises/ai01_04_temperature)
