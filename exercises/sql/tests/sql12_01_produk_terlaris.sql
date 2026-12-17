SELECT pr.nama, SUM(d.jumlah) AS terjual
FROM detail_pesanan d
JOIN pesanan p ON p.id = d.pesanan_id
JOIN produk pr ON pr.id = d.produk_id
WHERE p.status <> 'batal'
GROUP BY pr.id, pr.nama
ORDER BY terjual DESC, pr.nama
LIMIT 3;
