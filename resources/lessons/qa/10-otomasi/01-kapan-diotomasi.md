# Kapan test perlu diotomasi

**Intinya:** test otomatis adalah program yang mencoba aplikasi untukmu. Cocok untuk yang sering diulang, tidak cocok untuk semuanya.

**Analogi:** mesin cuci bagus untuk baju harian. Tapi untuk menilai apakah baju itu cocok dipakai ke pesta, kamu tetap butuh mata manusia.

## Cocok dan tidak cocok

| Cocok diotomasi | Lebih baik manual |
|-----------------|-------------------|
| regression yang diulang tiap rilis | fitur yang masih berubah setiap hari |
| hitungan dengan banyak data | menilai apakah tampilannya enak dilihat |
| smoke test setiap versi baru | exploratory testing |
| jalur penting: login, bayar | dicoba sekali lalu tidak dipakai lagi |

## Hitung dulu untungnya

Mengetes manual butuh 10 menit. Membuat versi otomatisnya butuh 200 menit. Baru impas setelah 20 kali diulang, itu pun belum menghitung waktu merawatnya.

## Piramida test

| Lapisan | Jumlah | Kecepatan |
|---------|--------|-----------|
| Atas: test lewat layar (UI, end-to-end) | sedikit | lambat, mudah rusak |
| Tengah: test API dan integrasi | sedang | cukup cepat |
| Bawah: unit test | paling banyak | sangat cepat |

Kalau sebuah aturan bisa dites di lapisan bawah, tes di sana. Simpan test layar untuk beberapa jalur yang paling penting.

## Coba sendiri

[Latihan: Otomasi atau manual?](/exercises/qa10_01_otomasi_atau_manual)
