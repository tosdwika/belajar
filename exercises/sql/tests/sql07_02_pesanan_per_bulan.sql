SELECT strftime('%Y-%m', tanggal) AS bulan, COUNT(*) AS jumlah_pesanan
FROM pesanan
GROUP BY bulan
ORDER BY bulan;
