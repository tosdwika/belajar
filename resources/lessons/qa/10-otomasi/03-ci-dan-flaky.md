# CI dan test yang plin-plan

**Intinya:** CI (Continuous Integration) menjalankan semua test otomatis setiap kali ada kode baru. Kalau ada yang merah, kode itu ditahan.

**Analogi:** pemeriksaan tiket di pintu stasiun. Setiap orang diperiksa, tanpa perlu ada yang mengingatkan.

## Urutan yang umum

1. Programmer mengirim kode.
2. CI menjalankan unit test, lalu test API, lalu beberapa test layar.
3. Semua hijau: kode boleh digabung.
4. Ada yang merah: diperbaiki dulu.

Yang cepat dijalankan duluan, supaya kesalahan ketahuan lebih awal. Contoh alatnya GitHub Actions, GitLab CI, dan Jenkins.

## Flaky test

Test yang kadang lulus kadang gagal, padahal kodenya tidak berubah, disebut **flaky**. Ini berbahaya. Kalau alarm rumah sering bunyi tanpa sebab, lama-lama tidak ada yang peduli saat ada maling sungguhan.

| Penyebab | Perbaikan |
|----------|-----------|
| menunggu dengan waktu tetap, misalnya 3 detik | tunggu sampai elemennya muncul |
| test bergantung pada test lain | setiap test menyiapkan datanya sendiri |
| memakai data bersama yang berubah-ubah | buat data baru untuk setiap test |
| bergantung pada tanggal hari ini | tentukan tanggalnya di dalam test |

Mengulang test sampai hijau hanya menyembunyikan masalah. Cari penyebabnya.

## Coba sendiri

[Latihan: Kenapa test-nya plin-plan?](/exercises/qa10_03_flaky)
