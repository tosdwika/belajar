# Menjalankan model di mesin sendiri

**Intinya:** syarat utamanya adalah memori. Makin banyak parameter dan makin teliti angkanya, makin besar memorinya.

**Analogi:** pindah rumah. Barangnya harus muat di truk. Kalau truknya kecil, barangnya dipadatkan.

## Menghitung memori

```text
Memori = jumlah parameter x ukuran setiap angka
```

| Ukuran angka | Byte per parameter |
|--------------|--------------------|
| 16-bit | 2 |
| 8-bit | 1 |
| 4-bit | 0,5 |

Model 7 miliar parameter dengan 16-bit: 7 x 2 = **14 GB**. Dengan 4-bit: 7 x 0,5 = **3,5 GB**.

Ini baru untuk modelnya. Saat dipakai, butuh memori tambahan untuk menampung obrolan.

## Quantization

**Quantization** berarti memakai angka yang lebih kasar supaya lebih kecil, seperti menyimpan foto dengan mutu lebih rendah. Biasanya masih bagus, tapi mutunya bisa turun, jadi ukur lagi.

Contoh: model yang diberi tanda `Q4` biasanya memakai sekitar 4-bit.

## Kenapa GPU

GPU bisa mengerjakan banyak hitungan sekaligus. Model kecil tetap bisa berjalan di laptop tanpa GPU, hanya lebih lambat.

## Melayani banyak orang

Kalau banyak pertanyaan datang bersamaan, server mengerjakannya sekaligus dalam satu rombongan (**batching**). Seperti bus: lebih hemat daripada satu taksi untuk setiap orang.

## Coba sendiri

[Latihan: Hitung memori](/exercises/ai12_03_hitung_memori)
