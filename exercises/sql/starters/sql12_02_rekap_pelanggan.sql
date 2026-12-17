-- # Rekap belanja pelanggan
--
-- Buat rekap untuk **semua** pelanggan, termasuk yang belum pernah belanja, dengan kolom:
--
-- - `nama`
-- - `jumlah_pesanan`: berapa pesanan yang tidak batal
-- - `total_belanja`: total `jumlah * harga_satuan` dari pesanan yang tidak batal, 0 kalau belum ada
--
-- Urutkan dari total belanja terbesar. Kalau sama, urutkan nama A ke Z.
-- Hasil yang diharapkan: 8 baris.

SELECT pl.nama, COUNT(*) AS jumlah_pesanan
FROM pelanggan pl
JOIN pesanan p ON p.pelanggan_id = pl.id
GROUP BY pl.id, pl.nama;
