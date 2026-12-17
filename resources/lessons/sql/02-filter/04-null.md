# NULL: data yang kosong

**Intinya:** `NULL` artinya "tidak ada isinya" atau "tidak diketahui". Untuk mencarinya, pakai `IS NULL`, bukan `= NULL`.

**Analogi:** formulir yang kolom emailnya dibiarkan kosong. Kosong itu berbeda dengan angka nol atau teks kosong. Nol itu angka. Kosong artinya belum diisi sama sekali.

Di Toko Sinau, ada pelanggan yang tidak punya email:

```sql
SELECT nama, email
FROM pelanggan
WHERE email IS NULL;
```

Kebalikannya:

```sql
SELECT nama, email
FROM pelanggan
WHERE email IS NOT NULL;
```

## Kenapa `= NULL` tidak jalan?

Database membaca `NULL` sebagai "tidak diketahui". Pertanyaan "apakah email sama dengan sesuatu yang tidak diketahui?" jawabannya juga "tidak diketahui", bukan "ya". Akibatnya `WHERE email = NULL` selalu menghasilkan 0 baris, tanpa pesan error. Ini jebakan yang sering terjadi.

## NULL di dalam hitungan

Apa pun yang dihitung dengan `NULL` hasilnya `NULL`. `5 + NULL` hasilnya `NULL`. Untuk mengganti `NULL` dengan nilai lain, pakai `COALESCE`:

```sql
SELECT nama, COALESCE(email, '(belum ada)') AS email
FROM pelanggan;
```

`COALESCE` mengambil nilai pertama yang tidak kosong dari daftar di dalam kurungnya.

## Coba sendiri

[Latihan: Pelanggan tanpa email](/exercises/sql02_04_tanpa_email)

## Kalau error

Kalau hasilnya 0 baris padahal seharusnya ada, cek apakah kamu menulis `= NULL`. Ganti dengan `IS NULL`.
