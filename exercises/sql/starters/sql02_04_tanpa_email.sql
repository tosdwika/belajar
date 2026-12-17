-- # Pelanggan tanpa email
--
-- Toko Sinau mau menelepon pelanggan yang belum punya email.
-- Tampilkan `nama` dan `kota` pelanggan yang kolom `email`-nya kosong (NULL).
--
-- Query di bawah sudah jalan, tapi hasilnya 0 baris. Kenapa?

SELECT nama, kota
FROM pelanggan
WHERE email = NULL;
