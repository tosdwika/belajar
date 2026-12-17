# DELETE: menghapus baris

**Intinya:** `DELETE FROM tabel WHERE syarat` menghapus baris yang memenuhi syarat.

**Analogi:** merobek halaman dari buku catatan. Sekali dirobek, tidak bisa ditempel lagi.

```sql
DELETE FROM pelanggan
WHERE id = 8;
```

Sama seperti `UPDATE`: tanpa `WHERE`, **semua** baris terhapus. Cek dulu dengan `SELECT` memakai syarat yang sama.

## Foreign key menjaga data

Coba hapus pelanggan yang masih punya pesanan:

```sql
DELETE FROM pelanggan WHERE id = 1;
```

```text
FOREIGN KEY constraint failed
```

Database menolak, karena pesanan Budi akan kehilangan pemiliknya. Urutannya harus dari "anak" dulu: hapus detail pesanan, lalu pesanan, baru pelanggan.

## Hapus sungguhan atau tandai saja?

Di banyak aplikasi, data penting tidak benar-benar dihapus. Barisnya hanya ditandai, misalnya dengan kolom `dihapus_pada`. Cara ini disebut **soft delete**. Data bisa dikembalikan, dan riwayatnya tetap ada untuk laporan.

## Coba sendiri

[Latihan: Bersihkan pesanan batal](/exercises/sql09_03_hapus_pesanan_batal)

## Kalau error

Kalau muncul `FOREIGN KEY constraint failed`, masih ada baris di tabel lain yang menunjuk ke baris yang mau dihapus. Hapus baris itu lebih dulu.
