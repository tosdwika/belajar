# COUNT, SUM, AVG, MIN, MAX

**Intinya:** fungsi ringkasan mengubah banyak baris menjadi satu angka.

**Analogi:** kasir di akhir hari tidak membacakan setiap struk. Ia cukup melapor: ada 40 transaksi, totalnya Rp3 juta, yang paling besar Rp250 ribu.

| Fungsi | Artinya |
|--------|---------|
| `COUNT(*)` | berapa baris |
| `SUM(kolom)` | jumlah semua nilai |
| `AVG(kolom)` | rata-rata |
| `MIN(kolom)` | nilai terkecil |
| `MAX(kolom)` | nilai terbesar |

```sql
SELECT COUNT(*) AS jumlah_pelanggan
FROM pelanggan;
```

Hasilnya satu baris: `8`.

Beberapa ringkasan boleh sekaligus:

```sql
SELECT SUM(stok) AS total_stok,
       AVG(harga) AS rata_rata_harga
FROM produk;
```

Ringkasan juga bisa digabung dengan `WHERE`. Penyaringan dikerjakan dulu, baru dirangkum:

```sql
SELECT COUNT(*) AS pesanan_selesai
FROM pesanan
WHERE status = 'selesai';
```

## COUNT dan NULL

`COUNT(*)` menghitung semua baris. `COUNT(email)` hanya menghitung baris yang email-nya **tidak** kosong. Di Toko Sinau, `COUNT(*)` dari pelanggan hasilnya 8, sedangkan `COUNT(email)` hasilnya 6.

## Di Excel ini seperti...

Rumus `=COUNT()`, `=SUM()`, `=AVERAGE()`, `=MIN()`, dan `=MAX()` di bawah kolom.

## Coba sendiri

[Latihan: Ringkasan produk](/exercises/sql04_01_ringkasan_produk)
