# Jawaban yang punya sumber

**Intinya:** minta model menjawab hanya dari potongan yang diberikan, menyebut sumbernya, dan mengaku kalau tidak ada.

**Analogi:** saksi yang baik. Ia menceritakan yang dilihat, dan berkata "saya tidak tahu" untuk sisanya.

```text
Jawab pertanyaan memakai sumber di bawah.
Sebut nomor sumbernya, misalnya [1].
Kalau jawabannya tidak ada di sumber, tulis:
"Saya tidak menemukan informasinya. Silakan hubungi admin."

[1] Pengembalian paling lambat 7 hari setelah diterima.
[2] Ongkir gratis untuk belanja di atas Rp200.000.

Pertanyaan: Berapa lama batas retur?
```

Jawaban yang diharapkan: `Paling lambat 7 hari setelah barang diterima [1].`

## Penjaga sebelum menjawab

Sebelum memanggil model, aplikasimu bisa memeriksa skor pencarian. Kalau skor tertingginya rendah, mungkin memang tidak ada dokumennya. Langsung saja bilang tidak tahu.

## Tiga tempat yang bisa rusak

| Gejala | Yang diperiksa |
|--------|----------------|
| dokumennya tidak ada | isi data |
| dokumennya ada, tapi tidak terambil | pencarian dan pemotongan |
| sudah terambil, tapi jawabannya salah | prompt atau model |

## Coba sendiri

[Latihan: Boleh menjawab atau tidak?](/exercises/ai06_04_boleh_menjawab)
