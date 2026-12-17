# JOIN lebih dari dua tabel

**Intinya:** `JOIN` bisa disambung terus. Setiap `JOIN` menambah satu tabel, dengan `ON`-nya sendiri.

**Analogi:** rantai. Detail pesanan tersambung ke pesanan, pesanan tersambung ke pelanggan.

```sql
SELECT p.id AS pesanan_id,
       pl.nama AS pelanggan,
       pr.nama AS produk,
       d.jumlah
FROM detail_pesanan d
JOIN pesanan p    ON p.id = d.pesanan_id
JOIN pelanggan pl ON pl.id = p.pelanggan_id
JOIN produk pr    ON pr.id = d.produk_id
ORDER BY p.id;
```

| pesanan_id | pelanggan | produk | jumlah |
|------------|-----------|--------|--------|
| 1 | Budi Santoso | Kopi Arabika 250g | 2 |
| 1 | Budi Santoso | Keripik Singkong | 3 |
| 2 | Siti Aminah | Teh Melati | 4 |
| ... | ... | ... | ... |

## JOIN lalu GROUP BY

JOIN sering dilanjutkan dengan ringkasan. Contoh: berapa total uang setiap pesanan?

```sql
SELECT d.pesanan_id,
       SUM(d.jumlah * d.harga_satuan) AS total
FROM detail_pesanan d
GROUP BY d.pesanan_id;
```

Total satu barang adalah `jumlah * harga_satuan`. Total satu pesanan adalah jumlah dari semua barangnya.

## Coba sendiri

[Latihan: Total setiap pesanan](/exercises/sql05_03_total_pesanan)

## Kalau error

Kalau angka total terlihat terlalu besar, cek setiap `ON`. Satu `ON` yang salah bisa membuat baris terhitung berkali-kali.
