SELECT p.id, pl.nama, SUM(d.jumlah * d.harga_satuan) AS total
FROM pesanan p
JOIN pelanggan pl ON pl.id = p.pelanggan_id
JOIN detail_pesanan d ON d.pesanan_id = p.id
GROUP BY p.id, pl.nama
ORDER BY p.id;
