-- # Semua yang berbau kopi
--
-- Tampilkan `nama` dan `kategori` semua produk yang namanya **mengandung** kata `Kopi`,
-- di bagian mana saja. Gelas Kopi Keramik juga termasuk.
--
-- Hasil yang diharapkan: 4 baris.

SELECT nama, kategori
FROM produk
WHERE nama LIKE 'Kopi%';
