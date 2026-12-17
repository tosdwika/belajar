SELECT nama, stok,
       CASE
           WHEN stok = 0 THEN 'Habis'
           WHEN stok < 20 THEN 'Menipis'
           ELSE 'Aman'
       END AS status_stok
FROM produk
ORDER BY stok, nama;
