# Manajemen konfigurasi dan jenis laporan

**Intinya:** kamu harus selalu bisa menjawab "yang dites itu versi yang mana?"

**Analogi:** file bernama `laporan-final.docx`, `laporan-final2.docx`, dan `laporan-final-beneran.docx`. Tidak ada yang tahu mana yang benar.

## Manajemen konfigurasi

Setiap benda penting diberi nama unik, nomor versi, dan catatan perubahan. Benda itu disebut **configuration item**. Bukan hanya kode: test case, data test, script, dan tempat test juga termasuk.

**Baseline** adalah versi yang sudah disetujui. Setelah itu, perubahannya harus lewat proses resmi. Kalau perlu, kamu bisa kembali ke baseline lama untuk mengulang hasil test yang dulu.

Contoh gunanya: bug muncul di versi 1.4.2 dengan data test versi 7. Orang lain bisa menyiapkan keadaan yang sama persis.

## Dua jenis laporan test

| | Progress report | Completion report |
|---|---|---|
| Kapan | rutin, misalnya harian | sekali, saat selesai |
| Untuk apa | mengatur langkah berikutnya | merangkum dan mengambil pelajaran |
| Isinya | kemajuan, hambatan, rencana berikutnya | ringkasan, penilaian mutu, risiko yang tersisa |

## Monitoring dan control

- **Monitoring**: mengumpulkan informasi. "Kita baru selesai 40%."
- **Control**: bertindak berdasarkan informasi itu. "Dahulukan test pembayaran."

## Contoh metrik

| Jenis | Contoh |
|-------|--------|
| Kemajuan test | jumlah test yang sudah dijalankan |
| Mutu produk | waktu respons |
| Defect | jumlah bug yang ditemukan dan diperbaiki |
| Cakupan | persentase kebutuhan yang sudah dites |
| Risiko | risiko yang masih tersisa |
| Biaya | biaya testing |

## Coba sendiri

[Latihan: Versi dan laporan](/exercises/qa13_14_konfigurasi)
