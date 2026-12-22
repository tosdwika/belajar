# Model yang melihat dan mendengar

**Intinya:** model **multimodal** bisa menerima lebih dari satu jenis masukan, misalnya teks dan gambar.

**Analogi:** menjelaskan barang rusak lewat telepon itu sulit. Mengirim fotonya jauh lebih mudah.

| Tugas | Masuk | Keluar | Contoh di Toko Sinau |
|-------|-------|--------|----------------------|
| Memahami gambar | gambar | teks | memeriksa foto barang rusak |
| Speech-to-text | suara | teks | mengubah pesan suara jadi tulisan |
| Text-to-speech | teks | suara | membacakan jawaban |
| Membuat gambar | teks | gambar | gambar latar untuk promosi |

## Menyusun asisten suara

1. Suara pelanggan menjadi teks.
2. Teks dijawab oleh LLM.
3. Jawaban menjadi suara.

Kalau langkah 1 salah dengar, langkah berikutnya ikut salah. Untuk nomor pesanan, ulangi ke pelanggan: "Nomor 1024, benar?"

## Hati-hati

- Gambar juga memakan token, jadi perkecil kalau tidak perlu tajam.
- Model bisa salah membaca tulisan kecil atau salah menghitung benda di foto.
- Foto bisa berisi data pribadi, seperti wajah dan alamat di paket.
- Perintah jahat bisa disembunyikan di dalam gambar.
- Jangan meniru wajah atau suara orang tanpa izin. Beri tahu kalau sebuah gambar dibuat oleh AI.
- Jangan menampilkan gambar buatan AI sebagai foto produk asli, karena pembeli bisa tertipu.

## Coba sendiri

[Latihan: Pilih jenis modelnya](/exercises/ai13_01_multimodal)
