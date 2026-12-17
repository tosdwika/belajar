WITH belanja AS (
    SELECT p.pelanggan_id, SUM(d.jumlah * d.harga_satuan) AS total
    FROM pesanan p
    JOIN detail_pesanan d ON d.pesanan_id = p.id
    WHERE p.status = 'selesai'
    GROUP BY p.pelanggan_id
)
SELECT pl.nama, b.total
FROM belanja b
JOIN pelanggan pl ON pl.id = b.pelanggan_id
WHERE b.total >= 200000
ORDER BY b.total DESC;
