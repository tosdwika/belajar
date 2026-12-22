# Apa itu embedding

**Intinya:** embedding mengubah teks menjadi deretan angka. Teks yang artinya mirip mendapat angka yang berdekatan.

**Analogi:** peta kota. Setiap tempat punya koordinat. Dua warung yang bersebelahan koordinatnya mirip. Embedding adalah koordinat untuk **makna**.

Contoh yang disederhanakan menjadi dua angka:

| Teks | Embedding |
|------|-----------|
| kopi hitam | [0.9, 0.1] |
| espresso | [0.8, 0.2] |
| sepatu lari | [0.1, 0.9] |

"kopi hitam" dan "espresso" tidak punya kata yang sama, tapi angkanya berdekatan. Embedding sungguhan berisi ratusan sampai ribuan angka. Deretan angka ini disebut **vector**.

## Dipakai untuk apa

- **Pencarian makna** (semantic search): "minuman biar melek" menemukan kopi.
- **Rekomendasi**: mencari produk yang mirip.
- **Mengelompokkan** keluhan yang serupa.
- **Mencari yang aneh**, yaitu yang jauh dari semua kelompok.

## Aturan penting

Embedding dari model A tidak bisa dibandingkan dengan embedding dari model B, karena petanya berbeda. Kalau kamu mengganti model embedding, semua data harus dihitung ulang.

## Coba sendiri

[Latihan: Dekat atau jauh?](/exercises/ai05_01_embedding)
