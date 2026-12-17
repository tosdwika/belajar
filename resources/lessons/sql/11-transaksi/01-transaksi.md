# BEGIN, COMMIT, ROLLBACK

**Intinya:** transaksi mengikat beberapa perintah menjadi satu paket. Semua berhasil, atau semua dibatalkan. Tidak ada yang setengah jadi.

**Analogi:** transfer uang. Saldo A dikurangi, saldo B ditambah. Kalau listrik mati setelah saldo A dikurangi tapi sebelum saldo B ditambah, uangnya hilang. Transaksi menjamin dua langkah itu terjadi bersamaan, atau tidak terjadi sama sekali.

```sql
BEGIN;

INSERT INTO pesanan (id, pelanggan_id, tanggal, status)
VALUES (13, 8, '2025-09-15', 'baru');

INSERT INTO detail_pesanan (pesanan_id, produk_id, jumlah, harga_satuan)
VALUES (13, 2, 2, 60000);

UPDATE produk SET stok = stok - 2 WHERE id = 2;

COMMIT;
```

- `BEGIN` membuka paket.
- `COMMIT` menyimpan semua perubahan di dalam paket secara permanen.
- `ROLLBACK` membatalkan semua perubahan sejak `BEGIN`, seolah tidak pernah terjadi.

```sql
BEGIN;
DELETE FROM detail_pesanan;  -- salah, lupa WHERE
ROLLBACK;                    -- selamat, semua baris kembali
```

## ACID: empat janji transaksi

| Huruf | Janji | Bahasa sederhananya |
|-------|-------|---------------------|
| A | Atomicity | semua atau tidak sama sekali |
| C | Consistency | aturan tabel (seperti `CHECK` dan foreign key) selalu dipatuhi |
| I | Isolation | orang lain tidak melihat perubahanmu yang belum di-`COMMIT` |
| D | Durability | setelah `COMMIT`, data tetap aman walaupun listrik mati |

## Kapan pakai transaksi?

Setiap kali ada beberapa perubahan yang saling bergantung: pesanan dan stok, transfer saldo, atau impor data yang tidak boleh masuk setengah. Di banyak database, `START TRANSACTION` artinya sama dengan `BEGIN`.

## Coba sendiri

[Latihan: Pesanan baru dalam satu paket](/exercises/sql11_01_pesanan_baru)

## Kalau error

```text
cannot start a transaction within a transaction
```

Ada `BEGIN` yang belum ditutup dengan `COMMIT` atau `ROLLBACK`.
