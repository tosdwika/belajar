SELECT kota, COUNT(*) AS jumlah FROM pelanggan GROUP BY kota ORDER BY jumlah DESC, kota;
