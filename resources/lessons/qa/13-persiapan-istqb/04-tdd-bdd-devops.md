# TDD, ATDD, BDD, dan DevOps

**Intinya:** ada cara kerja yang menulis test **sebelum** kode. Test menjadi petunjuk tentang apa yang harus dibuat.

**Analogi:** membuat kunci jawaban sebelum mengajar. Kamu jadi tahu persis apa yang harus dikuasai murid.

| Nama | Dimulai dari | Ditulis dalam bentuk |
|------|--------------|----------------------|
| TDD | potongan kode kecil | unit test |
| ATDD | acceptance criteria | acceptance test yang disepakati tim |
| BDD | perilaku aplikasi | kalimat biasa, sering Given-When-Then |

Urutan TDD: tulis test (gagal dulu), tulis kode sampai lulus, rapikan kodenya (*refactor*), lalu ulangi.

Ketiganya adalah contoh **shift left**, karena test dibuat lebih awal.

## DevOps

DevOps menyatukan orang yang membuat aplikasi dan orang yang menjalankannya di server, supaya bekerja sebagai satu tim. Alatnya disebut *pipeline*: kode masuk, dites otomatis, lalu dirilis.

| Untung bagi testing | Tantangannya |
|---------------------|--------------|
| cepat tahu kalau ada yang rusak | pipeline harus dibangun dulu |
| regression berjalan otomatis | alatnya harus dirawat |
| tempat test lebih stabil | otomasi butuh orang dan waktu |

Test manual tetap dibutuhkan, terutama dari sudut pandang pengguna.

## Model berurutan dan bertahap

- **Berurutan** (waterfall, V-model): kode baru jadi di belakang, jadi aplikasi baru bisa dicoba belakangan. Di awal, tester memeriksa dokumen dan merancang test.
- **Bertahap** (iteratif, Agile): setiap putaran menghasilkan potongan yang bisa dites. Regression makin penting karena aplikasinya sering berubah.

## Coba sendiri

[Latihan: TDD, ATDD, atau BDD?](/exercises/qa13_04_test_dulu)
