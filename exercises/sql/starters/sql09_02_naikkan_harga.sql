-- # Naikkan harga camilan
--
-- Harga bahan naik. Naikkan harga **semua produk Camilan** sebesar 10%.
-- Produk kategori lain tidak boleh berubah.
--
-- Petunjuk: harga setelah naik 10% sama dengan `harga * 110 / 100`.
--
-- Query di bawah berbahaya: ia mengubah semua produk. Perbaiki.

UPDATE produk
SET harga = harga * 110 / 100;

SELECT nama, kategori, harga FROM produk;
