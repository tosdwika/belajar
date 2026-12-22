# Test scenario dan test case

**Intinya:** test scenario menjawab "apa yang mau dites". Test case menjawab "bagaimana cara mengetesnya, langkah demi langkah".

**Analogi:** scenario itu "coba resep nasi goreng". Test case itu resep lengkapnya: bahan, langkah, dan seperti apa hasil yang benar.

## Contoh

Scenario: *Pelanggan masuk ke akunnya.*

Dari satu scenario lahir beberapa test case:

| Test case | Jenis |
|-----------|-------|
| Masuk dengan email dan password benar | positif |
| Masuk dengan password salah | negatif |
| Masuk dengan email yang belum terdaftar | negatif |
| Masuk dengan password kosong | negatif |

- **Positif**: pengguna melakukan hal yang benar, aplikasi harus berhasil.
- **Negatif**: pengguna melakukan hal yang salah, aplikasi harus **menolak dengan baik**.

Pemula sering hanya menulis yang positif, padahal banyak bug bersembunyi di yang negatif.

## Hati-hati membaca hasil test negatif

Kalau password salah lalu aplikasi menolak, hasil test-nya **Pass** (lulus). Aplikasi bekerja sesuai harapan. Yang gagal adalah orang yang mencoba masuk, bukan test-nya.

## Coba sendiri

[Latihan: Positif, negatif, Pass, Fail](/exercises/qa03_01_positif_negatif)
