DELETE FROM detail_pesanan
WHERE pesanan_id IN (SELECT id FROM pesanan WHERE status = 'batal');

DELETE FROM pesanan
WHERE status = 'batal';

-- @cek
SELECT p.id, p.status, COUNT(d.produk_id) AS jumlah_barang
FROM pesanan p
LEFT JOIN detail_pesanan d ON d.pesanan_id = p.id
GROUP BY p.id, p.status
ORDER BY p.id;
