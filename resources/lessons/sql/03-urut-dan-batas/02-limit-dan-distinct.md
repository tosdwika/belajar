# LIMIT dan DISTINCT

**Intinya:** `LIMIT` mengambil beberapa baris pertama saja. `DISTINCT` membuang baris yang sama persis, sehingga setiap nilai hanya muncul sekali.

## LIMIT: ambil beberapa saja

**Analogi:** juara 1 sampai 3. Urutkan dulu pesertanya, lalu ambil tiga teratas.

```sql
SELECT nama, harga
FROM produk
ORDER BY harga DESC
LIMIT 3;
```

Hasilnya tiga produk termahal. `LIMIT` hampir selalu dipasangkan dengan `ORDER BY`. Tanpa urutan yang jelas, "tiga teratas" bisa berbeda setiap kali.

Untuk melompati beberapa baris, tambahkan `OFFSET`. Ini dipakai untuk membuat halaman 1, 2, 3 di aplikasi:

```sql
SELECT nama FROM produk ORDER BY id LIMIT 5 OFFSET 5;  -- produk ke-6 sampai ke-10
```

Di SQL Server, `LIMIT` ditulis berbeda: `SELECT TOP 3 nama FROM produk`.

## DISTINCT: tanpa dobel

**Analogi:** daftar hadir yang namanya ditulis berkali-kali. `DISTINCT` membuat daftar nama tanpa pengulangan.

```sql
SELECT DISTINCT kategori
FROM produk;
```

Hasilnya 4 baris: Minuman, Bahan, Camilan, Perlengkapan. Tanpa `DISTINCT`, hasilnya 10 baris dengan kategori yang berulang.

Kalau `DISTINCT` dipakai dengan beberapa kolom, yang dibuang adalah baris yang **semua** kolomnya sama.

## Coba sendiri

[Latihan: Tiga produk termurah](/exercises/sql03_02_tiga_termurah)

[Latihan: Daftar kota pelanggan](/exercises/sql03_03_daftar_kota)
