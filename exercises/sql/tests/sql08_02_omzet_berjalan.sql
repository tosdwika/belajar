WITH per_bulan AS (
    SELECT strftime('%Y-%m', p.tanggal) AS bulan,
           SUM(d.jumlah * d.harga_satuan) AS omzet
    FROM pesanan p
    JOIN detail_pesanan d ON d.pesanan_id = p.id
    WHERE p.status <> 'batal'
    GROUP BY bulan
)
SELECT bulan,
       omzet,
       SUM(omzet) OVER (ORDER BY bulan) AS omzet_berjalan,
       omzet - LAG(omzet) OVER (ORDER BY bulan) AS selisih
FROM per_bulan
ORDER BY bulan;
