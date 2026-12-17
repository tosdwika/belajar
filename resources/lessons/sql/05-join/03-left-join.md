# LEFT JOIN: jangan ada yang tertinggal

**Intinya:** `LEFT JOIN` mengambil **semua** baris dari tabel kiri (yang ditulis di `FROM`), walaupun tidak punya pasangan. Kolom dari tabel kanan diisi `NULL` kalau pasangannya tidak ada.

**Analogi:** absen kelas. Semua murid tetap tercantum di daftar. Murid yang tidak mengumpulkan tugas, kolom nilainya dibiarkan kosong.

```sql
SELECT pl.nama, p.id AS pesanan_id
FROM pelanggan pl
LEFT JOIN pesanan p ON p.pelanggan_id = pl.id;
```

Semua pelanggan muncul. Maya Sari belum pernah memesan, jadi `pesanan_id`-nya `NULL`. Dengan `INNER JOIN`, Maya tidak akan muncul sama sekali.

## Mencari yang tidak punya pasangan

Ini pola yang sering dipakai di kantor: "pelanggan mana yang belum pernah belanja?"

```sql
SELECT pl.nama
FROM pelanggan pl
LEFT JOIN pesanan p ON p.pelanggan_id = pl.id
WHERE p.id IS NULL;
```

## RIGHT JOIN dan FULL JOIN

- `RIGHT JOIN` sama dengan `LEFT JOIN`, tapi yang diambil semua adalah tabel kanan. Biasanya orang cukup menukar urutan tabel lalu memakai `LEFT JOIN`.
- `FULL JOIN` mengambil semua baris dari kedua tabel, yang tidak punya pasangan diisi `NULL`.

SQLite mendukung keduanya sejak versi 3.39. MySQL belum punya `FULL JOIN`.

## Coba sendiri

[Latihan: Pelanggan yang belum pernah belanja](/exercises/sql05_02_belum_belanja)
