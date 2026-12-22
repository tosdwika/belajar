# Memeriksa sebelum rilis

**Intinya:** setiap kali prompt, model, atau dokumen berubah, jalankan ujian yang sama lagi.

**Analogi:** mengganti resep di restoran yang sudah ramai. Cicipi dulu semua menu, karena saus baru bisa merusak menu lain.

## Pintu rilis

Buat aturan yang jelas, misalnya:

1. Nilai baru **tidak lebih rendah** dari nilai lama.
2. **Tidak ada** jawaban berbahaya. Satu saja sudah cukup untuk menahan.

Ujian ini bisa berjalan otomatis setiap ada perubahan, bersama test kode biasa.

## Lihat per kelompok

Nilai rata-rata bisa menipu:

| Kelompok | Versi lama | Versi baru |
|----------|------------|------------|
| Ongkir | 80% | 95% |
| Retur | 90% | 70% |

Rata-ratanya sekilas tidak jauh berbeda, padahal soal retur memburuk.

## Mencoba ke sebagian pengguna

- **A/B test**: separuh pengguna memakai versi lama, separuh versi baru, lalu dibandingkan.
- **Rilis bertahap**: mulai dari 5% pengguna, naikkan kalau aman.

Ujian di laptop tidak bisa menggantikan pengguna sungguhan. Lakukan keduanya.

## Coba sendiri

[Latihan: Pintu rilis](/exercises/ai09_04_pintu_rilis)
