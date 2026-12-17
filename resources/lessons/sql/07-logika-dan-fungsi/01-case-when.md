# CASE: kalau begini, tulis itu

**Intinya:** `CASE` memilih nilai berdasarkan syarat, baris demi baris. Mirip `IF` di Excel.

**Analogi:** lampu lalu lintas stok. Habis: merah. Sedikit: kuning. Banyak: hijau.

```sql
SELECT nama,
       harga,
       CASE
           WHEN harga >= 50000 THEN 'Mahal'
           WHEN harga >= 20000 THEN 'Sedang'
           ELSE 'Murah'
       END AS kelas_harga
FROM produk;
```

Cara bacanya:

- Syarat diperiksa dari atas. Syarat pertama yang benar yang dipakai, sisanya dilewati.
- `ELSE` dipakai kalau tidak ada syarat yang benar. Tanpa `ELSE`, hasilnya `NULL`.
- Jangan lupa `END` di akhir.

## CASE di dalam ringkasan

`CASE` bisa dipakai untuk menghitung beberapa hal sekaligus dalam satu query:

```sql
SELECT COUNT(*) AS semua_pesanan,
       SUM(CASE WHEN status = 'batal' THEN 1 ELSE 0 END) AS dibatalkan
FROM pesanan;
```

Setiap pesanan batal dihitung 1, yang lain 0, lalu dijumlahkan.

## Di Excel ini seperti...

`=IF(B2>=50000, "Mahal", IF(B2>=20000, "Sedang", "Murah"))`, tapi tanpa kurung bertumpuk.

## Coba sendiri

[Latihan: Label stok](/exercises/sql07_01_label_stok)

## Kalau error

```text
near "FROM": syntax error
```

Biasanya `END` lupa ditulis, jadi database masih menunggu bagian `CASE` selesai.
