-- # Pelanggan dengan belanja besar
--
-- Hitung total belanja setiap pelanggan dari pesanan yang statusnya `selesai` saja.
-- Total belanja adalah jumlah dari `jumlah * harga_satuan`.
--
-- Tampilkan `nama` dan `total` pelanggan yang totalnya **200000 atau lebih**,
-- diurutkan dari total terbesar.
--
-- Langkah pertama sudah dibuatkan. Lanjutkan.

WITH belanja AS (
    SELECT p.pelanggan_id, SUM(d.jumlah * d.harga_satuan) AS total
    FROM pesanan p
    JOIN detail_pesanan d ON d.pesanan_id = p.id
    WHERE p.status = 'selesai'
    GROUP BY p.pelanggan_id
)
SELECT pelanggan_id, total
FROM belanja;
