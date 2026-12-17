# INNER JOIN: gabungkan yang cocok

**Intinya:** `JOIN` menempelkan baris dari dua tabel yang kuncinya cocok. `ON` menyebutkan kolom mana yang harus sama.

**Analogi:** mencocokkan nomor antrean di catatan teller dengan daftar nama di meja depan, lalu menulis keduanya berdampingan.

```sql
SELECT pesanan.id, pesanan.tanggal, pelanggan.nama
FROM pesanan
JOIN pelanggan ON pelanggan.id = pesanan.pelanggan_id;
```

| id | tanggal | nama |
|----|---------|------|
| 1 | 2025-07-01 | Budi Santoso |
| 2 | 2025-07-03 | Siti Aminah |
| 3 | 2025-07-10 | Budi Santoso |
| ... | ... | ... |

`JOIN` dan `INNER JOIN` artinya sama. Hanya baris yang punya pasangan di kedua tabel yang masuk ke hasil.

## Nama tabel di depan kolom

Tabel `pesanan` dan `pelanggan` sama-sama punya kolom `id`. Supaya tidak bingung, tulis nama tabelnya: `pesanan.id`. Kalau kolomnya hanya ada di satu tabel, nama tabel boleh tidak ditulis, tapi menulisnya membuat query lebih mudah dibaca.

## Nama pendek untuk tabel

Nama tabel yang panjang bisa disingkat:

```sql
SELECT p.id, p.tanggal, pl.nama
FROM pesanan AS p
JOIN pelanggan AS pl ON pl.id = p.pelanggan_id
WHERE p.status = 'selesai';
```

`AS` di sini boleh tidak ditulis: `FROM pesanan p`.

## Di Excel ini seperti...

`VLOOKUP` atau `XLOOKUP`: mengambil nama dari lembar lain berdasarkan nomor yang sama.

## Coba sendiri

[Latihan: Pesanan dan nama pemesannya](/exercises/sql05_01_pesanan_dan_nama)

## Kalau error

```text
ambiguous column name: id
```

Kolom `id` ada di dua tabel. Tulis nama tabelnya di depan: `pesanan.id` atau `p.id`.

Kalau hasilnya tiba-tiba ratusan baris, kemungkinan `ON` lupa ditulis. Setiap baris jadi dipasangkan dengan semua baris tabel lain.
