# WITH: memberi nama pada langkah

**Intinya:** `WITH` (disebut CTE) memberi nama pada sebuah query, lalu nama itu dipakai seperti tabel di query berikutnya.

**Analogi:** resep masakan yang ditulis per langkah. "Langkah 1: buat bumbu halus. Langkah 2: tumis bumbu halus." Bumbu halus diberi nama, supaya langkah 2 mudah dibaca.

Contoh subquery sebagai tabel di pelajaran sebelumnya bisa ditulis ulang begini:

```sql
WITH per_pesanan AS (
    SELECT pesanan_id, SUM(jumlah * harga_satuan) AS total
    FROM detail_pesanan
    GROUP BY pesanan_id
)
SELECT AVG(total) AS rata_rata_belanja
FROM per_pesanan;
```

Hasilnya sama, tapi lebih mudah dibaca dari atas ke bawah.

## Beberapa langkah sekaligus

Pisahkan dengan koma. Langkah berikutnya boleh memakai langkah sebelumnya:

```sql
WITH selesai AS (
    SELECT id, pelanggan_id FROM pesanan WHERE status = 'selesai'
),
belanja AS (
    SELECT s.pelanggan_id, SUM(d.jumlah * d.harga_satuan) AS total
    FROM selesai s
    JOIN detail_pesanan d ON d.pesanan_id = s.id
    GROUP BY s.pelanggan_id
)
SELECT pelanggan_id, total
FROM belanja
ORDER BY total DESC;
```

## Kapan pakai WITH?

Saat query mulai panjang dan bertingkat. Di tempat kerja, laporan biasanya ditulis dengan beberapa `WITH`, supaya rekan kerja bisa membaca dan memeriksa setiap langkah.

## Coba sendiri

[Latihan: Pelanggan dengan belanja besar](/exercises/sql06_02_belanja_besar)
