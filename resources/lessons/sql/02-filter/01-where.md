# WHERE: hanya baris yang cocok

**Intinya:** `WHERE` menyaring baris. Hanya baris yang memenuhi syarat yang masuk ke hasil.

**Analogi:** seperti saringan teh. Semua baris dituang ke saringan, yang lolos hanya yang cocok dengan syarat.

```sql
SELECT nama, harga
FROM produk
WHERE harga < 20000;
```

| nama | harga |
|------|-------|
| Teh Melati | 15000 |
| Keripik Singkong | 12000 |
| Cokelat Batang | 18000 |

Urutan penulisannya selalu `SELECT`, lalu `FROM`, lalu `WHERE`.

## Tanda pembanding

| Tanda | Artinya |
|-------|---------|
| `=` | sama dengan |
| `<>` | tidak sama dengan (boleh juga `!=`) |
| `<` dan `>` | kurang dari, lebih dari |
| `<=` dan `>=` | kurang dari atau sama, lebih dari atau sama |

## Membandingkan teks

Teks ditulis di antara tanda kutip satu:

```sql
SELECT nama
FROM pelanggan
WHERE kota = 'Jakarta';
```

Isi teks harus persis sama, termasuk huruf besar dan kecil. `'jakarta'` tidak sama dengan `'Jakarta'`.

Tanggal di data contoh ditulis sebagai teks `'2025-07-01'` (tahun-bulan-tanggal), jadi bisa dibandingkan dengan `<` dan `>`: `WHERE tanggal >= '2025-08-01'`.

## Di Excel ini seperti...

Fitur Filter di judul kolom, lalu memilih "Less Than 20000".

## Coba sendiri

[Latihan: Produk murah](/exercises/sql02_01_produk_murah)

## Kalau error

```text
no such column: Jakarta
```

Teksnya lupa diberi tanda kutip, jadi `Jakarta` dikira nama kolom. Tulis `'Jakarta'`. Tanda kutip dua `"..."` juga dibaca sebagai nama kolom, jadi pakai kutip satu.
