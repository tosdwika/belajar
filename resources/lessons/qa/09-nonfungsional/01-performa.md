# Mengetes kecepatan

**Intinya:** performance test memeriksa apakah aplikasi tetap cepat dan tetap hidup saat dipakai banyak orang.

**Analogi:** jembatan yang kuat dilewati satu motor belum tentu kuat dilewati seratus truk.

## Jenisnya

| Nama | Yang dicoba |
|------|-------------|
| Load test | jumlah pengguna yang **diperkirakan** |
| Stress test | melebihi perkiraan, sampai ketahuan batasnya |
| Spike test | pengguna **melonjak tiba-tiba**, misalnya saat flash sale |
| Soak test (endurance) | beban biasa tapi **lama**, misalnya 12 jam |

Alat yang sering dipakai: k6 dan JMeter.

## Jangan percaya rata-rata

Lihat 10 waktu tunggu ini, dalam milidetik:

`200, 200, 200, 200, 200, 200, 200, 200, 200, 3200`

Rata-ratanya 500. Padahal tidak ada satu pun orang yang menunggu 500. Sembilan orang puas, dan satu orang menunggu sangat lama.

Karena itu tim memakai **persentil**. `p95 = 800 ms` artinya 95% permintaan selesai dalam 800 ms atau kurang, dan 5% sisanya lebih lama.

**Median** (p50) adalah nilai yang ada di tengah setelah diurutkan.

## Contoh kebutuhan yang bisa dites

> Saat 500 orang memakai toko bersamaan, p95 halaman produk paling lama 1 detik, dan yang gagal di bawah 1%.

## Peringatan

Jangan menjalankan load test ke situs asli atau situs orang lain tanpa izin tertulis. Bebannya bisa membuat situs itu mati.

## Coba sendiri

[Latihan: Baca angka performa](/exercises/qa09_01_baca_performa)
