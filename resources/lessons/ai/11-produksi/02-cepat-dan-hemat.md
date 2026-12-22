# Lebih cepat dan lebih hemat

**Intinya:** cari dulu bagian yang paling lambat atau paling mahal, baru perbaiki bagian itu.

**Analogi:** jalan macet karena satu persimpangan. Melebarkan jalan di tempat lain tidak membantu.

## Tiga jenis cache

| Jenis | Cara kerjanya | Hati-hati |
|-------|---------------|-----------|
| Persis sama | pertanyaan yang sama persis langsung dijawab | jarang ada yang sama persis |
| Mirip maknanya (semantic cache) | "ongkir ke Medan" dan "biaya kirim Medan" dianggap sama | bisa salah menganggap sama |
| Prompt caching | bagian awal prompt tidak diproses dari nol lagi | bagian awalnya harus sama persis |

Jangan menyimpan jawaban pribadi di cache bersama. "Pesananmu sampai besok" milik Budi tidak boleh muncul ke Siti.

## Ukuran waktu

Rata-rata bisa menipu. Pakai **p95**: 95% permintaan selesai dalam waktu ini atau lebih cepat.

Contoh: rata-rata 2 detik, p95 12 detik. Artinya sekitar 1 dari 20 permintaan menunggu lebih dari 12 detik.

## Cara mempercepat

- Kerjakan hal yang tidak saling menunggu secara bersamaan.
- Perpendek jawaban, karena jawaban dibuat token demi token.
- Pakai model lebih kecil untuk langkah yang mudah.
- Tampilkan dengan streaming.

## Coba sendiri

[Latihan: Cari yang lambat](/exercises/ai11_02_cepat_dan_hemat)
