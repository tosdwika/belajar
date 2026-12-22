# Apa itu QA dan bug

**Intinya:** QA (Quality Assurance) adalah pekerjaan menjaga mutu aplikasi, supaya masalah ketahuan oleh tim sebelum ketahuan oleh pengguna.

**Analogi:** bayangkan dapur restoran. Sebelum makanan diantar, ada orang yang mencicipi. Kalau keasinan, makanan kembali ke dapur, dan pelanggan tidak pernah tahu.

## Apa itu bug

Bug adalah bagian aplikasi yang bekerja tidak sesuai harapan. Contoh di Toko Sinau: harga kopi Rp50.000, kamu membeli 2, tapi totalnya tertulis Rp50.000. Seharusnya Rp100.000.

Jadi untuk menemukan bug, kamu selalu butuh dua hal:

| Nama | Artinya | Contoh |
|------|---------|--------|
| Expected result | hasil yang seharusnya | total Rp100.000 |
| Actual result | hasil yang benar-benar muncul | total Rp50.000 |

Kalau keduanya berbeda, kamu mungkin menemukan bug.

## Error, defect, failure

Tiga kata ini sering tertukar. Urutannya seperti ini:

1. **Error**: orang melakukan kesalahan. Programmer lupa mengalikan harga dengan jumlah.
2. **Defect** (nama lain dari bug): kesalahan itu tersimpan di dalam kode.
3. **Failure**: kode itu dijalankan, dan pengguna melihat total yang salah.

Defect bisa bersembunyi lama. Selama tidak ada yang membeli lebih dari 1 barang, failure-nya tidak pernah muncul.

## QA, QC, dan testing

- **QA** menjaga cara kerjanya, supaya masalah tidak terjadi. Contoh: membuat aturan bahwa setiap kode harus diperiksa teman sebelum dipakai.
- **QC** (Quality Control) memeriksa hasil jadinya. Contoh: mencoba fitur keranjang sebelum dirilis.
- **Testing** adalah kegiatan mencoba aplikasi untuk mencari masalah. Testing termasuk bagian dari QC.

Di lowongan kerja, "QA" biasanya dipakai untuk semuanya, terutama testing.

## Coba sendiri

[Latihan: Error, defect, atau failure?](/exercises/qa00_01_kenali_bug)
