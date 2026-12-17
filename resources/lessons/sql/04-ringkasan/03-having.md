# HAVING: menyaring kelompok

**Intinya:** `WHERE` menyaring baris sebelum dikelompokkan. `HAVING` menyaring kelompok setelah dirangkum.

**Analogi:** panitia lomba. `WHERE` memilih peserta yang boleh ikut. `HAVING` memilih tim yang anggotanya cukup banyak setelah tim terbentuk.

```sql
SELECT kota, COUNT(*) AS jumlah
FROM pelanggan
GROUP BY kota
HAVING COUNT(*) >= 2;
```

Hasilnya hanya Jakarta (3) dan Bandung (2).

## Kenapa tidak pakai WHERE?

`WHERE COUNT(*) >= 2` akan error. Saat `WHERE` dikerjakan, kelompoknya belum terbentuk, jadi jumlahnya belum ada.

Urutan kerja database kira-kira begini:

1. `FROM`: ambil tabel
2. `WHERE`: saring baris
3. `GROUP BY`: kelompokkan
4. `HAVING`: saring kelompok
5. `SELECT`: pilih kolom
6. `ORDER BY`: urutkan
7. `LIMIT`: potong

Urutan ini berbeda dengan urutan penulisan, tapi berguna untuk memahami kenapa sebuah query error.

## Coba sendiri

[Latihan: Kategori yang ramai](/exercises/sql04_03_kategori_ramai)

## Kalau error

```text
misuse of aggregate: COUNT()
```

Fungsi ringkasan dipakai di `WHERE`. Pindahkan syaratnya ke `HAVING`.
