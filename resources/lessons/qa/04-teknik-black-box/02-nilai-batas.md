# Nilai batas: bug suka di pinggir

**Intinya:** kesalahan paling sering terjadi tepat di batas aturan. Jadi tes angka di batas dan angka tetangganya.

**Analogi:** kalau mengecat dinding, bagian tengah hampir selalu rapi. Yang belepotan adalah pinggirnya.

## Kenapa batas rawan

Programmer mudah tertukar antara dua tanda ini:

| Tanda | Artinya | Apakah 17 boleh? |
|-------|---------|------------------|
| `umur >= 17` | 17 atau lebih | boleh |
| `umur > 17` | lebih dari 17 | tidak boleh |

Beda satu tanda saja. Kalau kamu mengetes umur 10 dan 30, kedua versi memberi hasil yang sama, dan bug-nya lolos. Hanya umur **17** yang membongkarnya.

## Cara memilih

Untuk aturan "jumlah 1 sampai 10", batasnya ada dua, yaitu 1 dan 10. Ambil batasnya dan tetangga di luarnya:

| Nilai | Hasil |
|-------|-------|
| 0 | ditolak |
| 1 | diterima |
| 10 | diterima |
| 11 | ditolak |

Empat test, dan kesalahan di kedua ujung ketahuan. Cara ini disebut *2-value boundary value analysis*. Ada juga versi 3-value yang menambah tetangga di dalam, yaitu 2 dan 9.

## Coba sendiri

[Latihan: Batas transfer](/exercises/qa04_02_batas_transfer)
