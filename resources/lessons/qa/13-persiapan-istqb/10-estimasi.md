# Memperkirakan waktu testing

**Intinya:** estimasi adalah tebakan yang punya dasar. Selalu sebutkan asumsinya, dan pecah pekerjaan besar menjadi kecil.

**Analogi:** ditanya "berapa lama ke bandara?", kamu mengingat perjalanan sebelumnya, lalu menyebut waktu lancar, waktu biasa, dan waktu macet.

## 1. Rasio dari proyek lama

Proyek lama: waktu membuat kode dan waktu testing berbanding 5 : 2. Proyek baru butuh 100 hari membuat kode. Jadi testing = 100 x 2 / 5 = **40 hari**.

## 2. Ekstrapolasi

Pakai data dari proyek yang sedang berjalan. Tiga sprint terakhir butuh 10, 12, dan 14 jam testing. Perkiraan sprint berikutnya = rata-ratanya = **12 jam**.

## 3. Wideband Delphi

Beberapa ahli menebak **sendiri-sendiri**, membandingkan hasilnya, membahas yang jauh berbeda, lalu menebak lagi sampai sepakat. **Planning Poker** adalah versinya yang memakai kartu angka.

## 4. Tiga titik (three-point)

Siapkan tiga tebakan:

- `a`: kalau semuanya lancar
- `m`: yang paling mungkin
- `b`: kalau semuanya bermasalah

```text
Perkiraan (E)  = (a + 4 x m + b) / 6
Simpangan (SD) = (b - a) / 6
```

Contoh: a = 2, m = 5, b = 8 jam. E = (2 + 20 + 8) / 6 = **5 jam**, dan SD = (8 - 2) / 6 = **1 jam**. Jadi perkiraannya antara 4 dan 6 jam.

Rasio dan ekstrapolasi memakai **data**. Wideband Delphi dan tiga titik memakai **pendapat ahli**.

## Coba sendiri

[Latihan: Hitung estimasi](/exercises/qa13_10_estimasi)
