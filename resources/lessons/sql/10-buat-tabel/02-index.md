# Index: daftar isi untuk tabel

**Intinya:** index membuat pencarian di kolom tertentu jauh lebih cepat, seperti daftar isi buku.

**Analogi:** mencari kata "kopi" di buku 500 halaman tanpa daftar isi berarti membaca semua halaman. Dengan indeks di belakang buku, kamu langsung tahu halamannya.

```sql
CREATE INDEX idx_pesanan_tanggal ON pesanan (tanggal);
```

Setelah itu, query seperti ini tidak perlu membaca semua baris lagi:

```sql
SELECT * FROM pesanan WHERE tanggal >= '2025-09-01';
```

## Kapan perlu index?

- Kolom yang sering dipakai di `WHERE`, misalnya tanggal atau email.
- Kolom foreign key yang sering dipakai di `JOIN`, misalnya `pesanan.pelanggan_id`.
- Primary key dan kolom `UNIQUE` sudah otomatis punya index.

## Kenapa tidak semua kolom diberi index?

Index juga punya harga. Setiap kali ada `INSERT`, `UPDATE`, atau `DELETE`, index ikut diperbarui, jadi menulis data sedikit lebih lambat. Index juga memakan tempat. Buat index untuk kolom yang memang sering dicari.

## Melihat cara database mencari

Tulis `EXPLAIN QUERY PLAN` di depan query:

```sql
EXPLAIN QUERY PLAN
SELECT * FROM pesanan WHERE tanggal >= '2025-09-01';
```

Kalau hasilnya `SCAN pesanan`, database membaca semua baris. Kalau `SEARCH pesanan USING INDEX ...`, index-nya terpakai. Di MySQL dan PostgreSQL, perintahnya `EXPLAIN`.

Di data contoh yang kecil, perbedaannya tidak terasa. Di tabel jutaan baris, query bisa berubah dari puluhan detik menjadi sekejap.

## Coba sendiri

[Latihan: Index untuk pelanggan pesanan](/exercises/sql10_02_index_pelanggan)
