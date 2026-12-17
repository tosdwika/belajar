-- # Index untuk pelanggan pesanan
--
-- Aplikasi Toko Sinau sering mencari "semua pesanan milik pelanggan nomor sekian".
-- Buat index di tabel `pesanan` pada kolom `pelanggan_id`. Nama index-nya bebas.
--
-- Query `EXPLAIN QUERY PLAN` di bawah menunjukkan cara database mencari.
-- Sebelum ada index, hasilnya `SCAN pesanan`.

EXPLAIN QUERY PLAN
SELECT * FROM pesanan WHERE pelanggan_id = 1;
