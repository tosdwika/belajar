# Subquery: pertanyaan di dalam pertanyaan

**Intinya:** subquery adalah query di dalam kurung yang hasilnya dipakai oleh query lain.

**Analogi:** "siapa saja yang nilainya di atas rata-rata kelas?" Kamu harus menghitung rata-rata kelas dulu, baru bisa menjawab. Menghitung rata-rata itulah subquery-nya.

```sql
SELECT nama, harga
FROM produk
WHERE harga > (SELECT AVG(harga) FROM produk);
```

Database mengerjakan bagian dalam kurung dulu (rata-ratanya 37700), lalu memakai angka itu di `WHERE`.

## Subquery yang menghasilkan daftar

Subquery boleh menghasilkan banyak baris, lalu dipakai dengan `IN`:

```sql
SELECT nama
FROM pelanggan
WHERE id IN (SELECT pelanggan_id FROM pesanan WHERE status = 'batal');
```

Hasilnya pelanggan yang pernah membatalkan pesanan.

## Subquery sebagai tabel

Hasil subquery juga bisa dipakai seperti tabel di `FROM`. Wajib diberi nama:

```sql
SELECT AVG(total) AS rata_rata_belanja
FROM (
    SELECT pesanan_id, SUM(jumlah * harga_satuan) AS total
    FROM detail_pesanan
    GROUP BY pesanan_id
) AS per_pesanan;
```

## Coba sendiri

[Latihan: Di atas rata-rata](/exercises/sql06_01_di_atas_rata_rata)
