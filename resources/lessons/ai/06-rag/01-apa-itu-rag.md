# Apa itu RAG

**Intinya:** RAG berarti mencari dokumen yang cocok dulu, lalu memberikannya ke model sebagai bahan menjawab.

**Analogi:** ujian buka buku. Kamu tidak harus hafal semuanya. Kamu mencari halaman yang tepat, lalu menulis jawaban dari situ.

RAG singkatan dari **Retrieval-Augmented Generation**:

| Huruf | Artinya | Kegiatannya |
|-------|---------|-------------|
| R, retrieval | mencari | mengambil potongan dokumen yang cocok |
| A, augmented | menambah | memasukkan potongan itu ke prompt |
| G, generation | membuat | model menulis jawabannya |

## Contoh

Pertanyaan: "Barangku sudah 5 hari, masih bisa retur?"

1. Aplikasi menemukan potongan: "Pengembalian paling lambat 7 hari setelah diterima."
2. Potongan itu dimasukkan ke prompt.
3. Model menjawab: "Masih bisa, batasnya 7 hari setelah barang diterima."

## Kenapa tidak dilatih ulang saja

Aturan toko bisa berubah besok. Dengan RAG kamu cukup mengganti dokumennya. Melatih ulang butuh waktu dan biaya, dan model tetap bisa salah mengingat.

RAG juga bisa menunjukkan sumbernya, jadi jawabannya bisa diperiksa.

## Kapan tidak perlu

Kalau dokumennya cuma dua halaman, masukkan saja semuanya ke prompt.

## Coba sendiri

[Latihan: Langkah RAG](/exercises/ai06_01_langkah_rag)
