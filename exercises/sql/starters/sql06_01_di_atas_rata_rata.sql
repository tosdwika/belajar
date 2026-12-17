-- # Di atas rata-rata
--
-- Tampilkan `nama` dan `harga` produk yang harganya **di atas rata-rata** harga semua produk.
-- Urutkan dari yang termahal.
--
-- Jangan menulis angka rata-ratanya langsung. Hitung dengan subquery,
-- supaya query tetap benar kalau harga berubah.

SELECT nama, harga
FROM produk
ORDER BY harga DESC;
