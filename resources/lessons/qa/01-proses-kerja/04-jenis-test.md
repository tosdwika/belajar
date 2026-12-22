# Jenis test yang sering disebut

**Intinya:** satu aplikasi bisa dites dengan tujuan berbeda. Setiap tujuan punya nama.

## Fungsional dan nonfungsional

- **Fungsional**: apakah fiturnya **bekerja benar**? Contoh: tombol Bayar membuat pesanan.
- **Nonfungsional**: **seberapa baik** kerjanya? Contoh: halaman terbuka dalam 2 detik, mudah dipakai, dan aman.

## Empat nama yang wajib hafal

| Nama | Pertanyaannya | Analogi |
|------|---------------|---------|
| Smoke test | Apakah hal paling dasar hidup? | Menyalakan mesin mobil sebelum memeriksa yang lain |
| Sanity test | Apakah bagian yang baru diubah masuk akal? | Mencoba lampu yang baru diganti |
| Retest (confirmation) | Apakah bug yang diperbaiki benar-benar hilang? | Mengecek lagi atap yang kemarin bocor |
| Regression test | Apakah yang dulu bisa, masih bisa? | Setelah atap diperbaiki, cek lampu dan pintu juga |

Yang paling sering tertukar adalah **retest** dan **regression**:

- Retest: mengulang langkah yang **dulu gagal**.
- Regression: mengulang langkah yang **dulu berhasil**, karena perbaikan bisa merusak bagian lain.

## Black box dan white box

- **Black box**: kamu mengetes dari luar, tanpa melihat kode. Seperti memakai mesin kopi: masukkan air dan kopi, lihat hasilnya.
- **White box**: kamu melihat isi kodenya untuk menentukan apa yang dites.

Pemula hampir selalu mulai dari black box.

## Coba sendiri

[Latihan: Nama test yang tepat](/exercises/qa01_04_jenis_test)
