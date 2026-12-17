# INSERT: menambah baris

**Intinya:** `INSERT INTO tabel (kolom) VALUES (isi)` menambahkan baris baru.

**Analogi:** menulis satu baris baru di buku daftar barang.

```sql
INSERT INTO pelanggan (id, nama, kota, email, tanggal_daftar)
VALUES (9, 'Putri Ayu', 'Malang', 'putri@example.com', '2025-10-01');
```

- Urutan isi di `VALUES` mengikuti urutan kolom yang kamu tulis.
- Teks dan tanggal pakai tanda kutip satu. Angka tanpa kutip.
- Kolom yang tidak ditulis akan diisi nilai bawaannya, atau `NULL`.

## Nomor id otomatis

Kolom `id` yang dibuat dengan `INTEGER PRIMARY KEY` di SQLite akan terisi otomatis kalau tidak ditulis:

```sql
INSERT INTO pelanggan (nama, kota, tanggal_daftar)
VALUES ('Fajar', 'Bogor', '2025-10-02');
```

Di MySQL ini disebut `AUTO_INCREMENT`, di PostgreSQL `SERIAL` atau `GENERATED AS IDENTITY`.

## Beberapa baris sekaligus

```sql
INSERT INTO produk (nama, kategori, harga, stok) VALUES
    ('Teh Hijau', 'Minuman', 20000, 30),
    ('Roti Gandum', 'Camilan', 25000, 12);
```

## Melihat hasilnya

`INSERT` tidak menampilkan tabel. Untuk memeriksa, jalankan `SELECT` sesudahnya. Di latihan, kamu boleh menulis keduanya berurutan:

```sql
INSERT INTO ...;
SELECT * FROM produk;
```

Kotak hasil di latihan menampilkan hasil kalimat terakhir.

## Coba sendiri

[Latihan: Tambah produk baru](/exercises/sql09_01_tambah_produk)

## Kalau error

```text
UNIQUE constraint failed: produk.id
```

Nomor `id` itu sudah dipakai baris lain. Pakai nomor lain, atau jangan tulis `id` supaya diisi otomatis.

```text
NOT NULL constraint failed: produk.kategori
```

Kolom itu wajib diisi, tapi tidak kamu tulis.
