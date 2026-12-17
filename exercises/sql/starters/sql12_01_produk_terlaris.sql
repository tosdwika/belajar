-- # Tiga produk terlaris
--
-- Atasanmu minta: "Tolong buatkan 3 produk terlaris. Pesanan yang batal jangan dihitung."
--
-- Tampilkan kolom `nama` (nama produk) dan `terjual` (jumlah barang terjual).
-- Urutkan dari yang paling banyak terjual. Kalau jumlahnya sama, urutkan nama A ke Z.

SELECT pr.nama, d.jumlah
FROM detail_pesanan d
JOIN produk pr ON pr.id = d.produk_id;
