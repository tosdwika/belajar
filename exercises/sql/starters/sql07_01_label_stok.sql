-- # Label stok
--
-- Tampilkan `nama`, `stok`, dan kolom baru `status_stok` untuk setiap produk:
--
-- - `Habis` kalau stoknya 0
-- - `Menipis` kalau stoknya di bawah 20
-- - `Aman` untuk sisanya
--
-- Urutkan berdasarkan `stok`, lalu `nama`.

SELECT nama, stok
FROM produk
ORDER BY stok, nama;
