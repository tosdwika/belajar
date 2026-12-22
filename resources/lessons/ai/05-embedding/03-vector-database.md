# Vector database

**Intinya:** vector database menyimpan embedding dan bisa cepat mencari yang paling dekat.

**Analogi:** perpustakaan yang menyusun buku menurut isi, bukan judul. Kamu datang membawa pertanyaan, petugas langsung menuju rak yang benar.

## Dua tahap

**Tahap menyimpan (indexing)**, dilakukan sebelum ada pertanyaan:

1. Ambil dokumen.
2. Ubah jadi embedding.
3. Simpan bersama teks asli dan keterangannya.

**Tahap mencari (query)**, dilakukan saat ada pertanyaan:

1. Ubah pertanyaan jadi embedding dengan model yang **sama**.
2. Cari yang paling dekat, misalnya 5 teratas (**top 5**).

## Keterangan (metadata)

Simpan juga keterangan seperti tanggal, jenis dokumen, dan siapa yang boleh melihat. Nanti pencarian bisa disaring: "hanya aturan yang masih berlaku".

## Cepat tapi kira-kira

Kalau datanya jutaan, memeriksa satu per satu terlalu lama. Vector database biasanya memakai pencarian **kira-kira terdekat** (ANN). Sangat cepat, tapi sesekali ada yang terlewat.

## Harus pakai yang khusus?

Tidak selalu. PostgreSQL punya tambahan bernama **pgvector**. Kalau datamu sudah di PostgreSQL, itu sering cukup. Kalau datanya hanya ratusan, menghitung semuanya satu per satu juga masih cepat.

## Coba sendiri

[Latihan: Menyimpan atau mencari?](/exercises/ai05_03_vector_database)
