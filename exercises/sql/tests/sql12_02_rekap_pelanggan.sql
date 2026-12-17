SELECT pl.nama,
       COUNT(DISTINCT p.id) AS jumlah_pesanan,
       COALESCE(SUM(d.jumlah * d.harga_satuan), 0) AS total_belanja
FROM pelanggan pl
LEFT JOIN pesanan p ON p.pelanggan_id = pl.id AND p.status <> 'batal'
LEFT JOIN detail_pesanan d ON d.pesanan_id = p.id
GROUP BY pl.id, pl.nama
ORDER BY total_belanja DESC, pl.nama;
