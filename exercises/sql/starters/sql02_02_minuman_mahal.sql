-- # Minuman yang agak mahal
--
-- Tampilkan `nama` dan `harga` produk yang kategorinya `Minuman`
-- **dan** harganya lebih dari 20000.
--
-- Hasil yang diharapkan: 3 baris.

SELECT nama, harga
FROM produk
WHERE kategori = 'Minuman';
