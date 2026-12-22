# Laporan hasil test

**Intinya:** laporan test membantu tim memutuskan: rilis sekarang, atau tunggu?

**Analogi:** laporan cuaca untuk pilot. Isinya singkat, jujur, dan dipakai untuk mengambil keputusan.

## Contoh laporan singkat

```text
Laporan test: Toko Sinau versi 1.5
Rencana: 50 test
Dijalankan: 45 (40 Pass, 5 Fail), Blocked: 5
Bug terbuka: 1 parah (kupon bisa dipakai dua kali), 3 ringan
Belum dites: pembayaran lewat QRIS, karena server test bank mati
Saran: jangan rilis sebelum bug kupon diperbaiki
```

## Menghitung persentase

- **Kemajuan** = dijalankan dibagi rencana = 45 / 50 = 90%
- **Pass rate** = Pass dibagi dijalankan = 40 / 45 = sekitar 89%

Selalu sebutkan dibagi dengan apa. "89% lulus" bisa terdengar bagus, padahal yang gagal justru pembayaran.

## Bug yang lolos

Bug yang baru ditemukan pengguna setelah rilis disebut *escaped defect* atau *defect leakage*. Kalau ada, jangan mencari siapa yang salah. Tanyakan: test apa yang bisa menangkapnya, lalu tambahkan test itu.

## Angka yang menyesatkan

Jangan menilai QA dari banyaknya bug yang dilaporkan. Orang akan melaporkan banyak hal kecil demi angka, dan hal penting malah terlewat.

QA memberi informasi dan saran. Keputusan rilis biasanya diambil bersama oleh tim atau product owner.

## Coba sendiri

[Latihan: Baca laporan test](/exercises/qa11_02_laporan_test)
