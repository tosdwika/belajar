# GROUP BY: ringkasan per kelompok

**Intinya:** `GROUP BY` memecah baris menjadi kelompok, lalu fungsi ringkasan dihitung untuk setiap kelompok.

**Analogi:** guru membagi kertas ujian ke beberapa tumpukan sesuai kelas, lalu menghitung jumlah kertas di setiap tumpukan.

```sql
SELECT kategori, COUNT(*) AS jumlah_produk
FROM produk
GROUP BY kategori;
```

| kategori | jumlah_produk |
|----------|---------------|
| Bahan | 1 |
| Camilan | 3 |
| Minuman | 4 |
| Perlengkapan | 2 |

## Aturan penting

Kolom di `SELECT` harus salah satu dari dua ini:

1. kolom yang ada di `GROUP BY` (di contoh atas: `kategori`), atau
2. fungsi ringkasan (`COUNT`, `SUM`, dan lainnya).

Kenapa? Satu kelompok Camilan berisi 3 produk. Kalau kamu minta `nama`, database tidak tahu nama yang mana. SQLite dan MySQL kadang tetap menjawab dengan nama acak, sedangkan PostgreSQL langsung menolak. Jadi biasakan ikuti aturan ini.

## Urutan penulisan

```sql
SELECT kategori, SUM(stok) AS total_stok
FROM produk
WHERE stok > 0
GROUP BY kategori
ORDER BY total_stok DESC;
```

`WHERE` menyaring baris sebelum dikelompokkan. `ORDER BY` boleh memakai nama kolom dari `AS`.

## Di Excel ini seperti...

Pivot table: kategori di bagian Rows, jumlahnya di bagian Values.

## Coba sendiri

[Latihan: Pelanggan per kota](/exercises/sql04_02_pelanggan_per_kota)
