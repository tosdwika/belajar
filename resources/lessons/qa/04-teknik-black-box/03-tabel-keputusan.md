# Tabel keputusan: kalau syaratnya banyak

**Intinya:** kalau hasil tergantung beberapa syarat sekaligus, tulis semua kombinasinya dalam tabel supaya tidak ada yang terlewat.

**Analogi:** memilih baju. Tergantung hujan atau tidak, dan ke kantor atau tidak. Dua syarat, masing-masing dua kemungkinan, jadi ada empat keadaan.

## Contoh

Aturan masuk ke ruang admin: harus **pegawai** dan akunnya **aktif**.

| Pegawai? | Aktif? | Hasil |
|----------|--------|-------|
| ya | ya | masuk |
| ya | tidak | ditolak |
| tidak | ya | ditolak |
| tidak | tidak | ditolak |

Jumlah kombinasi untuk syarat ya/tidak: 2 syarat ada 4, 3 syarat ada 8, 4 syarat ada 16.

## Dan atau Atau?

Bug yang paling sering ditangkap tabel ini adalah **dan** yang tertukar dengan **atau**. Baris 1 dan 4 hasilnya sama di kedua versi. Bug-nya baru terlihat di baris 2 dan 3, saat syaratnya hanya terpenuhi sebagian.

## Kalau kombinasinya terlalu banyak

Dengan 10 syarat ada 1.024 kombinasi. Saat itu tim biasanya memakai **pairwise**, yaitu memilih test supaya setiap **pasangan** syarat pernah muncul bersama. Ada alat gratis yang membuatkan daftarnya. Kamu cukup tahu namanya dulu.

## Coba sendiri

[Latihan: Gratis ongkir](/exercises/qa04_03_gratis_ongkir)
