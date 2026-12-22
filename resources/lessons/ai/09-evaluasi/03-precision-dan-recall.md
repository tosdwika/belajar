# Precision dan recall

**Intinya:** precision bertanya "yang diambil, berapa yang benar?". Recall bertanya "dari semua yang benar, berapa yang terambil?".

**Analogi:** menjaring ikan. Precision tinggi berarti isi jaringmu hampir semuanya ikan, sedikit sampah. Recall tinggi berarti hampir semua ikan di kolam tertangkap.

## Contoh di RAG

Untuk satu pertanyaan, ada **8** potongan yang sebenarnya cocok. Pencarianmu mengambil **5**, dan **4** di antaranya cocok.

```text
Precision = 4 dari 5 yang diambil  = 80%
Recall    = 4 dari 8 yang cocok    = 50%
```

Artinya hasilnya bersih, tapi separuh bahan yang berguna terlewat.

## Mana yang lebih penting

| Kasus | Yang diutamakan |
|-------|-----------------|
| Menandai pesan darurat | recall, jangan sampai ada yang terlewat |
| Memblokir akun otomatis | precision, jangan salah blokir |

Biasanya menaikkan satu akan menurunkan yang lain.

## Untuk jawaban RAG

- **Faithfulness**: apakah jawabannya sesuai dengan sumber yang diberikan?
- **Relevance**: apakah jawabannya menjawab pertanyaannya?

Jawaban bisa sesuai sumber tapi tidak menjawab pertanyaan. Jadi periksa keduanya.

## Coba sendiri

[Latihan: Hitung precision dan recall](/exercises/ai09_03_precision_recall)
