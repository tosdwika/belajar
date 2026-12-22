# Tiga cara menilai jawaban

**Intinya:** jawaban bisa dinilai oleh kode, oleh manusia, atau oleh model lain. Mulai dari kode, karena paling murah dan pasti.

**Analogi:** pilihan ganda dinilai mesin. Esai dinilai guru. Kalau esainya ribuan, guru dibantu asisten yang sudah dilatih.

| Penilai | Cocok untuk | Kelemahan |
|---------|-------------|-----------|
| Kode | JSON benar, angka cocok, ada kata wajib | tidak paham makna |
| Manusia | nada bicara, kasus sulit | lambat dan mahal |
| Model lain (**LLM as a judge**) | makna, dalam jumlah banyak | bisa berat sebelah |

## Kebiasaan buruk juri AI

- Lebih suka jawaban yang **panjang**.
- Terpengaruh **urutan**: yang dibaca pertama kadang lebih disukai.
- Bisa lebih menyukai gaya tulisannya sendiri.

## Membuat juri AI lebih adil

1. Beri aturan nilai yang jelas (**rubric**), misalnya "Benar kalau menyebut 7 hari".
2. Minta jawaban sederhana: benar atau salah. Nilai 1 sampai 10 sulit konsisten.
3. Tukar urutan dua jawaban, lalu nilai lagi.
4. Bandingkan dengan penilaian manusia untuk sebagian soal. Kalau sering berbeda, perbaiki aturannya.

## Coba sendiri

[Latihan: Pilih penilainya](/exercises/ai09_02_cara_menilai)
