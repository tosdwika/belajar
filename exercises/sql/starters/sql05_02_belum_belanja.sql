-- # Pelanggan yang belum pernah belanja
--
-- Tim promosi ingin mengirim voucher ke pelanggan yang **belum pernah** memesan.
-- Tampilkan `nama` dan `email` pelanggan yang tidak punya satu pun pesanan.
--
-- Query di bawah memakai INNER JOIN, jadi pelanggan tanpa pesanan malah tidak muncul.

SELECT pl.nama, pl.email
FROM pelanggan pl
JOIN pesanan p ON p.pelanggan_id = pl.id;
