# Fungsi teks dan tanggal

**Intinya:** database punya fungsi siap pakai untuk mengolah teks dan tanggal, mirip rumus di Excel.

## Fungsi teks

| Fungsi | Hasil | Contoh |
|--------|-------|--------|
| `UPPER(nama)` | huruf besar semua | `BUDI SANTOSO` |
| `LOWER(nama)` | huruf kecil semua | `budi santoso` |
| `LENGTH(nama)` | jumlah huruf | `12` |
| `SUBSTR(nama, 1, 4)` | potongan teks, mulai huruf ke-1 sebanyak 4 huruf | `Budi` |
| `TRIM(teks)` | buang spasi di awal dan akhir | |
| `REPLACE(nama, 'Kopi', 'Coffee')` | ganti sebagian teks | |

```sql
SELECT UPPER(nama) AS nama_besar, LENGTH(nama) AS panjang
FROM pelanggan;
```

## Fungsi tanggal

Di data contoh, tanggal disimpan sebagai teks `tahun-bulan-tanggal`. SQLite membaca tanggal dengan fungsi `strftime`:

| Kode | Artinya | Contoh dari `2025-07-15` |
|------|---------|---------------------------|
| `strftime('%Y', tanggal)` | tahun | `2025` |
| `strftime('%m', tanggal)` | bulan | `07` |
| `strftime('%Y-%m', tanggal)` | tahun dan bulan | `2025-07` |
| `date(tanggal, '+7 days')` | tanggal 7 hari kemudian | `2025-07-22` |
| `date('now')` | tanggal hari ini | |

Pola yang sering dipakai di laporan adalah mengelompokkan per bulan:

```sql
SELECT strftime('%Y-%m', tanggal) AS bulan, COUNT(*) AS jumlah
FROM pesanan
GROUP BY bulan;
```

## Perbedaan antar database

Fungsi tanggal paling sering berbeda antar database. Contoh untuk mengambil tahun:

| Database | Cara menulis |
|----------|--------------|
| SQLite | `strftime('%Y', tanggal)` |
| MySQL | `YEAR(tanggal)` atau `DATE_FORMAT(tanggal, '%Y')` |
| PostgreSQL | `EXTRACT(YEAR FROM tanggal)` atau `to_char(tanggal, 'YYYY')` |

Idenya sama, hanya nama fungsinya yang berbeda. Saat pindah database, cari nama fungsinya di dokumentasi.

## Coba sendiri

[Latihan: Pesanan per bulan](/exercises/sql07_02_pesanan_per_bulan)
