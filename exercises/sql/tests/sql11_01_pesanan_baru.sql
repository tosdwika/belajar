BEGIN;

INSERT INTO pesanan (id, pelanggan_id, tanggal, status)
VALUES (13, 8, '2025-09-20', 'baru');

INSERT INTO detail_pesanan (pesanan_id, produk_id, jumlah, harga_satuan)
VALUES (13, 8, 3, 18000);

UPDATE produk SET stok = stok - 3 WHERE id = 8;

COMMIT;

-- @cek
BEGIN;
SELECT p.id, p.pelanggan_id, p.status, d.produk_id, d.jumlah, d.harga_satuan, pr.stok
FROM pesanan p
JOIN detail_pesanan d ON d.pesanan_id = p.id
JOIN produk pr ON pr.id = d.produk_id
WHERE p.id = 13;
