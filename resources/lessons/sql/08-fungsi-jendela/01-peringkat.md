# ROW_NUMBER dan RANK: memberi peringkat

**Intinya:** fungsi jendela menghitung sesuatu dari sekelompok baris, tapi **setiap baris tetap muncul**. Berbeda dengan `GROUP BY` yang meringkas banyak baris menjadi satu.

**Analogi:** papan skor lomba. Setiap peserta tetap tercantum, hanya ditambah kolom "juara ke berapa".

```sql
SELECT nama,
       harga,
       ROW_NUMBER() OVER (ORDER BY harga DESC) AS peringkat
FROM produk;
```

| nama | harga | peringkat |
|------|-------|-----------|
| Kopi Arabika 250g | 85000 | 1 |
| Kopi Robusta 250g | 60000 | 2 |
| Kacang Mete 200g | 55000 | 3 |
| ... | ... | ... |

`OVER (...)` adalah "jendela"-nya: baris mana yang dilihat dan dengan urutan apa.

## Peringkat per kelompok: PARTITION BY

`PARTITION BY` membuat peringkat dimulai lagi dari 1 untuk setiap kelompok:

```sql
SELECT kategori,
       nama,
       harga,
       ROW_NUMBER() OVER (PARTITION BY kategori ORDER BY harga DESC) AS peringkat
FROM produk;
```

Setiap kategori punya juara 1-nya sendiri.

## ROW_NUMBER, RANK, DENSE_RANK

Bedanya terlihat kalau ada nilai yang sama. Misalnya kita mengurutkan gaji empat staf (Bayu, Tono, Wati, Nina) dari yang terbesar. Gaji Tono dan Wati sama-sama 5000000:

| gaji | ROW_NUMBER | RANK | DENSE_RANK |
|------|------------|------|------------|
| 6000000 | 1 | 1 | 1 |
| 5000000 | 2 | 2 | 2 |
| 5000000 | 3 | 2 | 2 |
| 4500000 | 4 | 4 | 3 |

- `ROW_NUMBER`: selalu nomor urut, tidak ada yang kembar.
- `RANK`: yang sama diberi peringkat sama, lalu ada nomor yang dilompati.
- `DENSE_RANK`: yang sama diberi peringkat sama, tanpa lompatan.

## Mengambil juara 1 setiap kelompok

Fungsi jendela tidak boleh dipakai langsung di `WHERE`. Bungkus dulu dengan `WITH`:

```sql
WITH urut AS (
    SELECT kategori, nama, harga,
           ROW_NUMBER() OVER (PARTITION BY kategori ORDER BY harga) AS peringkat
    FROM produk
)
SELECT kategori, nama, harga
FROM urut
WHERE peringkat = 1;
```

Hasilnya produk termurah di setiap kategori. Pola ini sangat sering dipakai di tempat kerja, misalnya "transaksi terakhir setiap pelanggan".

## Coba sendiri

[Latihan: Produk termahal setiap kategori](/exercises/sql08_01_termahal_per_kategori)
