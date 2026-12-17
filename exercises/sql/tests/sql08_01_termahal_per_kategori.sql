WITH urut AS (
    SELECT kategori, nama, harga,
           ROW_NUMBER() OVER (PARTITION BY kategori ORDER BY harga DESC) AS peringkat
    FROM produk
)
SELECT kategori, nama, harga
FROM urut
WHERE peringkat = 1
ORDER BY kategori;
