# Susunan aplikasi AI

**Intinya:** model hanya satu bagian kecil. Di sekitarnya ada pagar, pencarian, cache, pencatat, dan rencana cadangan.

**Analogi:** mesin mobil penting, tapi tanpa rem, setir, dan spion, mobilnya tidak aman dipakai.

## Perjalanan satu pertanyaan

1. **Pagar masuk** memeriksa pesan.
2. **Cache** dilihat: apakah pertanyaan ini sudah pernah dijawab?
3. **Pencarian** mengambil dokumen yang cocok.
4. **Router** memilih model.
5. **Model** membuat jawaban.
6. **Pagar keluar** memeriksa jawaban.
7. Jawaban dikirim, dan semuanya **dicatat**.

## Bangun sedikit demi sedikit

Jangan membuat semuanya di hari pertama. Mulai dari pertanyaan, model, jawaban. Tambahkan bagian baru saat ada masalah nyata yang diselesaikannya.

## Model gateway

Kalau beberapa aplikasi memakai beberapa model, buat satu pintu bersama. Di pintu ini kamu mengatur kunci API, batas pemakaian, dan pindah ke model cadangan.

## LLMOps

**LLMOps** adalah kegiatan merawat aplikasi LLM setelah rilis: menyimpan versi prompt, menjalankan evaluasi, memantau, dan memperbaiki.

## Coba sendiri

[Latihan: Susun perjalanannya](/exercises/ai11_01_susunan_aplikasi)
