# Memotong dokumen (chunking)

**Intinya:** dokumen panjang dipotong menjadi bagian kecil, supaya yang diambil hanya bagian yang perlu.

**Analogi:** memotong kue. Terlalu besar sulit dimakan. Terlalu kecil jadi remah yang tidak terasa apa-apa.

| Potongan | Akibatnya |
|----------|-----------|
| terlalu besar | banyak isi yang tidak perlu ikut terbawa |
| terlalu kecil | kehilangan penjelasan di sekitarnya |

Contoh terlalu kecil: "Batasnya 7 hari." Batas apa? Model tidak tahu.

## Potongan yang saling tumpang tindih (overlap)

Akhir potongan pertama diulang di awal potongan kedua, supaya kalimat di perbatasan tidak terputus.

Dokumen 500 token, potongan 200, overlap 50:

| Potongan | Token |
|----------|-------|
| 1 | 0 sampai 200 |
| 2 | 150 sampai 350 |
| 3 | 300 sampai 500 |

Setiap potongan maju 150, yaitu 200 dikurangi 50.

## Tips

- Potong mengikuti bentuk dokumen: per judul, per paragraf, atau per pasal.
- Sertakan judul bagiannya di setiap potongan.
- Tidak ada ukuran terbaik untuk semua. Coba beberapa, lalu ukur.

Bersihkan dokumennya dulu. Kalau hasil baca PDF berantakan, jawabannya ikut berantakan.

## Coba sendiri

[Latihan: Potong dokumen](/exercises/ai06_02_potong_dokumen)
