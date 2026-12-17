-- # Pesanan dan nama pemesannya
--
-- Tampilkan setiap pesanan dengan tiga kolom: `id` pesanan, `tanggal`, dan `nama` pelanggan yang memesan.
-- Urutkan berdasarkan `id` pesanan.
--
-- Hasil yang diharapkan: 12 baris.

SELECT id, tanggal, pelanggan_id
FROM pesanan
ORDER BY id;
