# Menyiapkan data

**Intinya:** data sedikit tapi bagus lebih berguna daripada data banyak tapi kotor.

**Analogi:** belajar memasak dari 20 resep yang benar lebih baik daripada dari 1.000 resep yang separuhnya salah.

## Bentuk datanya

Biasanya satu contoh per baris, dalam format JSONL:

```text
{"messages": [{"role": "user", "content": "Kopi habis?"}, {"role": "assistant", "content": "Masih ada, Kak. Mau pesan berapa?"}]}
{"messages": [{"role": "user", "content": "Bisa COD?"}, {"role": "assistant", "content": "Bisa, Kak, untuk area Jakarta."}]}
```

## Membersihkan

1. **Baca** sebagian datanya dengan mata sendiri.
2. **Hapus yang ganda.**
3. **Perbaiki atau buang** jawaban yang salah.
4. **Buang data pribadi.**
5. **Samakan** formatnya.
6. Pastikan kamu **boleh** memakai data itu.

## Bagi menjadi tiga

| Bagian | Gunanya | Contoh pembagian |
|--------|---------|------------------|
| Train | bahan belajar | 80% |
| Validation | memeriksa selama belajar | 10% |
| Test | ujian akhir | 10% |

Soal ujian tidak boleh ada di bahan belajar. Kalau bocor, nilainya bagus tapi palsu. Ini disebut **data leakage**.

## Terlalu hafal

**Overfitting** terjadi saat model menghafal contoh latihan, lalu gagal di soal baru. Tandanya: nilai latihan tinggi, nilai ujian rendah.

## Coba sendiri

[Latihan: Bersihkan dan bagi data](/exercises/ai12_02_menyiapkan_data)
