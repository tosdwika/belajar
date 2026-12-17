# UPDATE: mengubah isi

**Intinya:** `UPDATE tabel SET kolom = nilai WHERE syarat` mengubah isi baris yang memenuhi syarat.

**Analogi:** mencoret harga lama di label rak, lalu menulis harga baru.

```sql
UPDATE produk
SET stok = 50
WHERE id = 4;
```

Beberapa kolom sekaligus, dipisah koma:

```sql
UPDATE produk
SET harga = 32000, stok = 20
WHERE id = 4;
```

Nilai baru boleh dihitung dari nilai lama:

```sql
UPDATE produk
SET stok = stok + 10
WHERE kategori = 'Camilan';
```

## Awas: jangan lupa WHERE

```sql
UPDATE produk SET harga = 1000;
```

Tanpa `WHERE`, **semua** produk harganya menjadi 1000. Database tidak bertanya "yakin?". Kebiasaan aman di tempat kerja:

1. Tulis dulu `SELECT * FROM produk WHERE ...` dengan syarat yang sama.
2. Pastikan baris yang muncul memang yang mau diubah.
3. Baru ganti `SELECT *` dengan `UPDATE ... SET ...`.

## Coba sendiri

[Latihan: Naikkan harga camilan](/exercises/sql09_02_naikkan_harga)
