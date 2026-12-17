-- # Pesanan baru dalam satu paket
--
-- Maya Sari (pelanggan nomor 8) memesan 3 Cokelat Batang (produk nomor 8, harga 18000) pada `2025-09-20`.
-- Lakukan tiga langkah ini di dalam **satu transaksi**, lalu simpan dengan `COMMIT`:
--
-- 1. Tambah pesanan nomor 13 dengan status `baru`.
-- 2. Tambah detail pesanan: pesanan 13, produk 8, jumlah 3, harga satuan 18000.
-- 3. Kurangi stok Cokelat Batang sebanyak 3.
--
-- Langkah 1 sudah dibuatkan.

BEGIN;

INSERT INTO pesanan (id, pelanggan_id, tanggal, status)
VALUES (13, 8, '2025-09-20', 'baru');
