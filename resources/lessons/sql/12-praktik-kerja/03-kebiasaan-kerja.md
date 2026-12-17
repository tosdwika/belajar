# Kebiasaan aman di tempat kerja

**Intinya:** di database sungguhan, satu query yang salah bisa mengubah data ribuan pelanggan. Beberapa kebiasaan kecil mencegah masalah besar.

## Sebelum mengubah data

1. **`SELECT` dulu.** Sebelum `UPDATE` atau `DELETE`, jalankan `SELECT` dengan `WHERE` yang sama. Hitung barisnya. Kalau jumlahnya tidak sesuai dugaan, berhenti.
2. **Pakai transaksi.** Bungkus perubahan dengan `BEGIN`. Cek hasilnya. Kalau benar, `COMMIT`. Kalau salah, `ROLLBACK`.
3. **Pastikan ada backup** sebelum perubahan besar.
4. **Jangan coba-coba di database produksi.** Pakai salinan atau database uji.

## Saat menulis laporan

- Tulis query bertahap dengan `WITH`, beri nama yang jelas.
- Cek satu angka secara manual sebelum laporan dikirim.
- Tulis asumsinya di laporan, misalnya "pesanan batal tidak dihitung".
- Hati-hati dengan `NULL` dan JOIN yang membuat baris berlipat.

## Perbedaan antar database

Perintah yang kamu pelajari di sini berlaku di hampir semua database. Yang sering berbeda:

| Hal | SQLite | MySQL | PostgreSQL | SQL Server |
|-----|--------|-------|------------|------------|
| Ambil 10 baris | `LIMIT 10` | `LIMIT 10` | `LIMIT 10` | `TOP 10` |
| Sambung teks | `a \|\| b` | `CONCAT(a, b)` | `a \|\| b` | `a + b` |
| id otomatis | `INTEGER PRIMARY KEY` | `AUTO_INCREMENT` | `GENERATED AS IDENTITY` | `IDENTITY` |
| Ambil tahun | `strftime('%Y', t)` | `YEAR(t)` | `EXTRACT(YEAR FROM t)` | `YEAR(t)` |

Kalau sebuah fungsi tidak dikenal, cari namanya di dokumentasi database itu.

## Lanjut belajar ke mana?

- Coba database sungguhan, misalnya PostgreSQL atau MySQL, lewat aplikasi seperti DBeaver atau TablePlus.
- Pelajari cara membaca `EXPLAIN` untuk query yang lambat.
- Pelajari desain tabel (normalisasi) lebih dalam sebelum membuat aplikasi sendiri.

Selamat, kamu sudah menyelesaikan materi SQL di Sinau.
