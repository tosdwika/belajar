-- # Produk termahal setiap kategori
--
-- Tampilkan satu produk **termahal** dari setiap kategori, dengan kolom `kategori`, `nama`, dan `harga`.
-- Urutkan berdasarkan `kategori`.
--
-- Hasil yang diharapkan: 4 baris, satu untuk setiap kategori.

SELECT kategori, nama, harga
FROM produk
ORDER BY kategori;
