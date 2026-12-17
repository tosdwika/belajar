# CREATE TABLE dan aturan kolom

**Intinya:** `CREATE TABLE` membuat tabel baru. Setiap kolom punya nama, tipe data, dan boleh diberi aturan.

**Analogi:** mencetak formulir kosong. Sebelum ada yang mengisi, kamu tentukan dulu kolom apa saja, mana yang wajib diisi, dan isinya harus seperti apa.

```sql
CREATE TABLE ulasan (
    id INTEGER PRIMARY KEY,
    produk_id INTEGER NOT NULL REFERENCES produk (id),
    bintang INTEGER NOT NULL CHECK (bintang BETWEEN 1 AND 5),
    komentar TEXT,
    dibuat_pada TEXT NOT NULL DEFAULT (date('now'))
);
```

## Tipe data yang sering dipakai

| Tipe | Untuk |
|------|-------|
| `INTEGER` | angka bulat: jumlah, nomor, harga dalam rupiah |
| `REAL` | angka berkoma: berat, nilai rata-rata |
| `TEXT` | teks: nama, alamat, email |

Database lain punya tipe yang lebih rinci, misalnya `VARCHAR(100)`, `DECIMAL(12,2)` untuk uang, `DATE`, dan `BOOLEAN`.

## Aturan kolom (constraint)

| Aturan | Artinya |
|--------|---------|
| `PRIMARY KEY` | nomor unik setiap baris |
| `NOT NULL` | wajib diisi |
| `UNIQUE` | tidak boleh ada isi yang sama, misalnya email |
| `DEFAULT nilai` | isi bawaan kalau tidak diisi |
| `CHECK (syarat)` | isi harus memenuhi syarat |
| `REFERENCES tabel (kolom)` | foreign key: harus ada di tabel lain |

Aturan seperti ini adalah penjaga terakhir. Walaupun aplikasinya punya bug, database tetap menolak bintang 7 atau ulasan untuk produk yang tidak ada.

## Mengubah dan menghapus tabel

```sql
ALTER TABLE ulasan ADD COLUMN nama_pengulas TEXT;  -- tambah kolom
DROP TABLE ulasan;                                 -- hapus tabel beserta isinya
```

`DROP TABLE` menghapus semua isinya tanpa bertanya. Hati-hati.

## Coba sendiri

[Latihan: Buat tabel ulasan](/exercises/sql10_01_tabel_ulasan)

## Kalau error

```text
table ulasan already exists
```

Tabel dengan nama itu sudah ada. Pakai `CREATE TABLE IF NOT EXISTS`, atau pilih nama lain.
