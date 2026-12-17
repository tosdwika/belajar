-- # Kategori yang ramai
--
-- Tampilkan kategori yang punya **3 produk atau lebih**, dengan kolom `kategori` dan `jumlah_produk`.
--
-- Query di bawah error. Perbaiki.

SELECT kategori, COUNT(*) AS jumlah_produk
FROM produk
WHERE COUNT(*) >= 3
GROUP BY kategori;
