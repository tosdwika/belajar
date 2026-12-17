-- # Total setiap pesanan
--
-- Tampilkan setiap pesanan dengan tiga kolom:
--
-- - `id`: nomor pesanan
-- - `nama`: nama pelanggan yang memesan
-- - `total`: total uang pesanan itu, yaitu jumlah dari `jumlah * harga_satuan` semua barangnya
--
-- Urutkan berdasarkan `id` pesanan. Hasil yang diharapkan: 12 baris.

SELECT p.id, pl.nama
FROM pesanan p
JOIN pelanggan pl ON pl.id = p.pelanggan_id
ORDER BY p.id;
