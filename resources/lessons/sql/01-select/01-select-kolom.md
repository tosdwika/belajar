# SELECT: memilih kolom

**Intinya:** `SELECT kolom FROM tabel` mengambil kolom yang kamu sebut dari satu tabel.

**Analogi:** seperti meminta fotokopi sebagian kolom dari buku daftar. Buku aslinya tidak berubah, kamu hanya menerima salinan kolom yang diminta.

```sql
SELECT nama, harga
FROM produk;
```

Hasilnya:

| nama | harga |
|------|-------|
| Kopi Arabika 250g | 85000 |
| Kopi Robusta 250g | 60000 |
| ... | ... |

Aturannya:

- Nama kolom dipisah koma. Urutan di hasil mengikuti urutan yang kamu tulis.
- `*` artinya semua kolom: `SELECT * FROM produk;`
- Query boleh ditulis dalam beberapa baris. Database membaca sampai titik koma.

## Kapan pakai `*`?

`*` enak untuk melihat-lihat isi tabel. Untuk laporan atau aplikasi, tulis nama kolomnya satu per satu. Hasilnya lebih kecil, dan tidak tiba-tiba berubah kalau tabelnya ditambah kolom baru.

## Di Excel ini seperti...

Menyembunyikan kolom yang tidak perlu, lalu menyalin sisanya ke lembar baru.

## Coba sendiri

[Latihan: Nama dan harga produk](/exercises/sql01_01_nama_harga)

## Kalau error

```text
no such column: harg
```

Nama kolomnya tidak ada di tabel itu. Cek ejaannya, atau lihat lagi daftar kolom di pelajaran Data Toko Sinau.
