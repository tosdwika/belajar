# Laporan produk terlaris

**Intinya:** laporan kerja biasanya gabungan dari JOIN, WHERE, GROUP BY, dan ORDER BY. Kuncinya: pecah permintaan menjadi pertanyaan kecil.

**Analogi:** atasan bertanya, "Produk apa yang paling laku?" Sebelum menulis query, terjemahkan dulu ke bahasa data.

## Dari permintaan ke query

Permintaan: *"Tolong buatkan 5 produk terlaris, tidak usah hitung pesanan yang batal."*

1. **Data apa yang dibutuhkan?** Jumlah barang terjual ada di `detail_pesanan.jumlah`. Nama produk ada di `produk`. Status ada di `pesanan`.
2. **Disambung lewat apa?** `detail_pesanan.produk_id` ke `produk.id`, dan `detail_pesanan.pesanan_id` ke `pesanan.id`.
3. **Disaring bagaimana?** `pesanan.status <> 'batal'`.
4. **Dirangkum per apa?** Per produk: `GROUP BY` produk, lalu `SUM(jumlah)`.
5. **Diurutkan dan dipotong?** Terbanyak dulu, ambil 5.

```sql
SELECT pr.nama, SUM(d.jumlah) AS terjual
FROM detail_pesanan d
JOIN pesanan p ON p.id = d.pesanan_id
JOIN produk pr ON pr.id = d.produk_id
WHERE p.status <> 'batal'
GROUP BY pr.id, pr.nama
ORDER BY terjual DESC
LIMIT 5;
```

## Cek angkanya

Sebelum laporan dikirim, cek satu angka secara manual. Misalnya, ambil semua baris detail untuk Keripik Singkong, lalu jumlahkan sendiri. Kalau cocok, query-nya bisa dipercaya.

## Yang sering terlupa

- Nilai seri. Kalau dua produk sama-sama terjual 3, mana yang di atas? Tambahkan urutan kedua, misalnya `ORDER BY terjual DESC, pr.nama`.
- `GROUP BY` sebaiknya memakai `id`, bukan hanya nama. Dua produk bisa saja bernama sama.

## Coba sendiri

[Latihan: Tiga produk terlaris](/exercises/sql12_01_produk_terlaris)
