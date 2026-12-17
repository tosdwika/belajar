# Apa itu database dan SQL

**Intinya:** database adalah tempat menyimpan data dengan rapi. SQL adalah bahasa untuk bertanya dan memberi perintah ke database.

**Analogi:** database itu lemari arsip. Di dalamnya ada beberapa map, satu map untuk satu jenis data: map pelanggan, map produk, map pesanan. Satu map itulah yang disebut **tabel**.

## Tabel, baris, kolom

Tabel bentuknya mirip lembar Excel:

| id | nama | kota |
|----|------|------|
| 1 | Budi Santoso | Jakarta |
| 2 | Siti Aminah | Bandung |

- **Kolom** adalah judul di atas: `id`, `nama`, `kota`. Setiap kolom menyimpan satu jenis keterangan.
- **Baris** adalah satu data lengkap. Baris pertama di atas adalah data Budi.
- **id** adalah nomor unik untuk setiap baris, seperti nomor KTP. Tidak ada dua baris dengan id yang sama.

## SQL: bertanya ke database

Kamu tidak membuka tabel lalu mencari dengan mata. Kamu bertanya dengan kalimat SQL, lalu database menjawab dengan tabel hasil:

```sql
SELECT nama, kota FROM pelanggan;
```

Dibaca: "ambil kolom nama dan kota dari tabel pelanggan". Kalimat SQL seperti ini disebut **query**. Titik koma `;` di akhir artinya kalimatnya selesai.

Huruf besar di `SELECT` dan `FROM` hanya kebiasaan supaya mudah dibaca. `select` dengan huruf kecil juga jalan.

## Kenapa tidak pakai Excel saja?

Excel enak untuk ratusan baris. Database dipakai saat datanya ribuan sampai jutaan baris, dibuka banyak orang sekaligus, dan tidak boleh rusak atau dobel. Hampir semua aplikasi (toko online, bank, aplikasi kantor) menyimpan datanya di database.

## Database yang dipakai di sini

Latihan di Sinau memakai **SQLite**, database kecil yang tidak perlu dipasang. Perintah dasarnya sama dengan MySQL, PostgreSQL, dan SQL Server. Kalau ada perbedaan penting, pelajaran akan menyebutkannya.

## Coba sendiri

[Latihan: Lihat isi tabel pelanggan](/exercises/sql00_01_lihat_pelanggan)

## Kalau error

```text
no such table: pelanggn
```

Artinya nama tabelnya tidak ditemukan. Biasanya salah ketik. Cek lagi ejaannya.
