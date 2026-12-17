# AND, OR, dan NOT

**Intinya:** beberapa syarat bisa digabung. `AND` artinya semua syarat harus benar. `OR` artinya cukup salah satu. `NOT` membalik syarat.

**Analogi:** lowongan kerja. "Lulusan S1 **dan** bisa Excel" artinya dua-duanya wajib. "Lulusan S1 **atau** punya pengalaman 3 tahun" artinya salah satu saja sudah cukup.

```sql
SELECT nama, kategori, stok
FROM produk
WHERE kategori = 'Camilan' AND stok < 20;
```

Hasilnya hanya Kacang Mete 200g: kategorinya Camilan, dan stoknya 15.

```sql
SELECT nama, stok
FROM produk
WHERE stok = 0 OR stok > 50;
```

Hasilnya produk yang stoknya habis atau sangat banyak.

## Pakai kurung kalau mencampur AND dan OR

`AND` dikerjakan lebih dulu daripada `OR`, seperti kali dikerjakan sebelum tambah. Supaya tidak salah arti, beri kurung:

```sql
SELECT nama, kategori, harga
FROM produk
WHERE (kategori = 'Minuman' OR kategori = 'Camilan')
  AND harga > 50000;
```

Tanpa kurung, query di atas artinya "semua Minuman, ditambah Camilan yang harganya di atas 50000". Hasilnya jadi berbeda.

## NOT

```sql
SELECT nama, status
FROM pesanan
WHERE NOT status = 'batal';
```

Sama artinya dengan `WHERE status <> 'batal'`.

## Coba sendiri

[Latihan: Minuman yang agak mahal](/exercises/sql02_02_minuman_mahal)

## Kalau error

Kalau hasilnya kebanyakan, cek apakah ada `OR` yang perlu diberi kurung.
