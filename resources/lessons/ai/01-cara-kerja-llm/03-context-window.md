# Context window: meja kerja model

**Intinya:** context window adalah jumlah token maksimal yang bisa dilihat model dalam satu kali kerja.

**Analogi:** meja belajar. Semua kertas yang dipakai harus muat di meja. Kalau penuh, ada kertas yang harus disingkirkan.

Yang memakai tempat di meja:

| Isi | Contoh |
|-----|--------|
| Aturan dari pembuat aplikasi | "Kamu asisten Toko Sinau" |
| Riwayat obrolan | semua pesan sebelumnya |
| Dokumen | aturan pengembalian barang |
| Pertanyaan baru | "Bisa tukar ukuran?" |
| Jawaban model | juga butuh tempat |

## Contoh hitungan

Mejanya 8.000 token. Aturan 500, riwayat 2.000, dokumen 3.000, pertanyaan 100. Terpakai 5.600. Sisanya 2.400 untuk jawaban.

## Model tidak punya ingatan

Model tidak ingat obrolan kemarin, bahkan tidak ingat pesan sebelumnya. Aplikasimu yang **mengirim ulang** riwayatnya setiap kali. Karena itu obrolan panjang makin mahal.

## Meja besar belum tentu lebih baik

Kalau isinya terlalu banyak, model bisa melewatkan hal penting, terutama yang terselip di tengah. Kirim yang perlu saja.

## Coba sendiri

[Latihan: Muat atau tidak?](/exercises/ai01_03_context_window)
