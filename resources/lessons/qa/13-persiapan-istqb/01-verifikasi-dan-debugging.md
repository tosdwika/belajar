# Verifikasi, validasi, dan debugging

**Intinya:** verifikasi bertanya "apakah dibuat sesuai aturan?". Validasi bertanya "apakah ini yang dibutuhkan orang?".

**Analogi:** kamu memesan meja 100 cm. Tukang membuat tepat 100 cm, jadi verifikasinya lulus. Ternyata meja itu tidak muat di kamarmu, jadi validasinya gagal.

## Testing dan debugging itu berbeda

- **Testing** menemukan masalah.
- **Debugging** mencari penyebabnya di kode, lalu memperbaikinya. Ini pekerjaan programmer.

Urutan debugging: munculkan lagi masalahnya, cari penyebabnya, perbaiki. Setelah itu QA melakukan retest, lalu regression.

## Root cause: akar masalah

Root cause adalah alasan paling dasar kenapa masalah itu terjadi.

| Bagian | Contoh |
|--------|--------|
| Root cause | programmer baru tidak pernah dijelaskan aturan pajak |
| Error | ia salah memahami cara menghitung pajak |
| Defect | rumus pajak di kode salah |
| Failure | pelanggan ditagih terlalu mahal |

Memperbaiki rumus hanya menghilangkan satu bug. Menjelaskan aturan pajak ke semua programmer baru mencegah bug sejenis datang lagi.

## Coba sendiri

[Latihan: Verifikasi atau validasi?](/exercises/qa13_01_verifikasi_validasi)
