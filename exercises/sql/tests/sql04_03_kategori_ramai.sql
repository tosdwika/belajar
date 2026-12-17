SELECT kategori, COUNT(*) AS jumlah_produk FROM produk GROUP BY kategori HAVING COUNT(*) >= 3;
