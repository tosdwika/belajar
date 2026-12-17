-- # Ringkasan produk
--
-- Buat satu baris ringkasan dari tabel `produk`, dengan tiga kolom:
--
-- - `jumlah_produk`: berapa produk yang ada
-- - `termurah`: harga paling murah
-- - `termahal`: harga paling mahal

SELECT COUNT(*) AS jumlah_produk
FROM produk;
