# SQL untuk QA

**Intinya:** layar bisa berkata "Berhasil" padahal datanya salah. Dengan SQL, kamu bisa melihat langsung isi database.

**Analogi:** kasir bilang uangmu sudah masuk. Kamu tetap mengecek saldo di rekening.

## Empat pemeriksaan yang sering dipakai

**1. Apakah datanya tersimpan?**

```sql
SELECT * FROM pesanan WHERE id = 1052;
```

**2. Apakah ada data ganda?**

```sql
SELECT email, COUNT(*) AS jumlah
FROM pelanggan
GROUP BY email
HAVING COUNT(*) > 1;
```

**3. Apakah ada data yang tidak masuk akal?**

```sql
SELECT nama, stok FROM produk WHERE stok < 0;
```

**4. Apakah ada data tanpa induk?** Misalnya pesanan milik pelanggan yang tidak ada:

```sql
SELECT pesanan.id
FROM pesanan
LEFT JOIN pelanggan ON pelanggan.id = pesanan.pelanggan_id
WHERE pelanggan.id IS NULL;
```

Untuk nomor 2 sampai 4, hasil yang baik adalah **0 baris**.

## Aturan aman

- Pakai database **test**, jangan database asli.
- Untuk memeriksa, cukup `SELECT`. Minta akun yang hanya bisa membaca.

Belum bisa SQL? Belajar dari nol di [materi SQL](/sql). Modul 0 sampai 5 sudah cukup untuk pekerjaan QA sehari-hari.

## Coba sendiri

[Latihan: Baca hasil pemeriksaan data](/exercises/qa08_03_cek_data)
