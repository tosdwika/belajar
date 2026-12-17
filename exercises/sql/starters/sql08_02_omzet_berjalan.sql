-- # Omzet berjalan
--
-- Omzet adalah total uang penjualan. Pesanan yang `batal` tidak dihitung.
-- Langkah pertama (omzet per bulan) sudah dibuatkan. Tambahkan dua kolom:
--
-- - `omzet_berjalan`: total omzet dari bulan pertama sampai bulan itu
-- - `selisih`: omzet bulan itu dikurangi omzet bulan sebelumnya (bulan pertama dibiarkan kosong)
--
-- Urutkan dari bulan paling awal.

WITH per_bulan AS (
    SELECT strftime('%Y-%m', p.tanggal) AS bulan,
           SUM(d.jumlah * d.harga_satuan) AS omzet
    FROM pesanan p
    JOIN detail_pesanan d ON d.pesanan_id = p.id
    WHERE p.status <> 'batal'
    GROUP BY bulan
)
SELECT bulan, omzet
FROM per_bulan
ORDER BY bulan;
