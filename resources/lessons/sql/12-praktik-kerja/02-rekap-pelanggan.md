# Rekap semua pelanggan

**Intinya:** laporan "semua pelanggan" harus memakai `LEFT JOIN`, supaya pelanggan yang belum belanja tetap muncul dengan angka 0.

**Analogi:** rapor kelas. Murid yang tidak ikut ujian tetap tercantum di rapor, nilainya ditulis 0, bukan dihilangkan dari daftar.

Permintaan: *"Rekap semua pelanggan: berapa kali belanja dan total belanjanya. Pesanan batal tidak dihitung."*

```sql
SELECT pl.nama,
       COUNT(DISTINCT p.id) AS jumlah_pesanan,
       COALESCE(SUM(d.jumlah * d.harga_satuan), 0) AS total_belanja
FROM pelanggan pl
LEFT JOIN pesanan p
       ON p.pelanggan_id = pl.id AND p.status <> 'batal'
LEFT JOIN detail_pesanan d ON d.pesanan_id = p.id
GROUP BY pl.id, pl.nama
ORDER BY total_belanja DESC, pl.nama;
```

## Tiga hal penting di query ini

1. **Syarat status ditaruh di `ON`, bukan di `WHERE`.** Kalau ditaruh di `WHERE`, pelanggan tanpa pesanan ikut tersaring, karena status mereka `NULL`. `LEFT JOIN` jadi sama saja dengan `INNER JOIN`.
2. **`COUNT(DISTINCT p.id)`**, bukan `COUNT(*)`. Satu pesanan bisa punya beberapa baris detail. Tanpa `DISTINCT`, pesanan dengan 3 barang terhitung 3 kali.
3. **`COALESCE(..., 0)`** mengubah total `NULL` menjadi 0 untuk pelanggan yang belum belanja.

## Coba sendiri

[Latihan: Rekap belanja pelanggan](/exercises/sql12_02_rekap_pelanggan)
