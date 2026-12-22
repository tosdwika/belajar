# Perjalanan sebuah bug

**Intinya:** bug punya status yang berubah dari ditemukan sampai ditutup. QA membukanya, dan QA pula yang memastikan ia benar-benar selesai.

**Analogi:** seperti paket. Ada status dikemas, dikirim, dan diterima. Semua orang bisa melihat paketnya sedang ada di mana.

## Status yang umum

| Status | Artinya | Giliran siapa |
|--------|---------|---------------|
| New / Open | baru dilaporkan | ketua tim memeriksa |
| Assigned / In Progress | sedang diperbaiki | programmer |
| Fixed / Ready to Test | sudah diperbaiki, menunggu dicek | QA |
| Closed | sudah dicek dan benar-benar hilang | selesai |
| Reopened | dicek, ternyata masih ada | programmer lagi |

## Bug yang tidak diperbaiki

- **Duplicate**: sudah pernah dilaporkan.
- **Not a Bug**: memang dirancang begitu.
- **Cannot Reproduce**: programmer tidak berhasil memunculkannya.
- **Deferred**: benar bug, tapi diperbaiki nanti.

Kalau bug-mu ditandai Cannot Reproduce, jangan tersinggung. Biasanya ada langkah atau data yang belum kamu tulis. Lengkapi, lalu kirim lagi.

## Tugasmu saat statusnya Fixed

1. **Retest**: ulangi langkah di laporan. Bug-nya harus hilang.
2. **Regression**: cek fitur di sekitarnya.
3. Kalau aman, ubah ke Closed. Kalau masih ada, ubah ke Reopened dan tulis buktinya.

## Coba sendiri

[Latihan: Status apa sekarang?](/exercises/qa06_03_status_bug)
