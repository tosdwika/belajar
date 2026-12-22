# Mengurutkan test

**Intinya:** kalau waktu habis di tengah jalan, test yang paling penting harus sudah selesai.

**Analogi:** saat ujian, kerjakan soal yang nilainya besar lebih dulu.

## Tiga cara mengurutkan

| Cara | Yang didahulukan |
|------|------------------|
| Berdasarkan risiko | test untuk risiko terbesar |
| Berdasarkan cakupan | test yang mencakup paling banyak |
| Berdasarkan kebutuhan | test untuk kebutuhan terpenting |

## Cakupan tambahan

Ada versi yang lebih cerdik, yaitu *additional coverage*. Setelah test pertama, pilih test yang menambah paling banyak **hal baru**.

| Test | Kebutuhan yang dicakup |
|------|------------------------|
| T1 | A, B, C |
| T2 | A, B |
| T3 | D |

T2 mencakup dua kebutuhan, tapi keduanya sudah dicakup T1. T3 hanya mencakup satu, tapi baru. Jadi urutannya T1, T3, T2.

## Ketergantungan mengalahkan prioritas

Kalau test "bayar pesanan" (prioritas 1) baru bisa dijalankan setelah "buat pesanan" (prioritas 3), maka "buat pesanan" **harus dijalankan dulu**.

Perhatikan juga ketersediaan alat, tempat test, dan orang. Kalau server test bank hanya menyala hari Selasa, test pembayaran dijadwalkan hari Selasa.

## Coba sendiri

[Latihan: Susun urutan test](/exercises/qa13_11_prioritas)
