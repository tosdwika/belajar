# Menulis laporan bug

**Intinya:** laporan bug yang baik membuat programmer bisa melihat masalah yang sama di komputernya, tanpa bertanya lagi.

**Analogi:** ke dokter lalu hanya bilang "saya sakit" tidak banyak membantu. "Perut kanan bawah sakit sejak semalam, makin sakit kalau berjalan" langsung bisa diperiksa.

## Isi laporan bug

| Bagian | Isinya |
|--------|--------|
| Judul | apa yang rusak, di mana, kapan terjadinya |
| Lingkungan | browser, HP atau laptop, versi aplikasi |
| Langkah | cara memunculkan bug, dari awal |
| Expected result | yang seharusnya terjadi |
| Actual result | yang benar-benar terjadi |
| Bukti | screenshot, video, atau pesan error |

## Contoh

```text
Judul: Total keranjang tidak berubah saat jumlah barang ditambah
Lingkungan: Chrome di Windows 11, situs test versi 1.4.2
Langkah:
1. Login sebagai pelanggan
2. Tambahkan Teh Melati (Rp15.000) ke keranjang
3. Buka keranjang, ubah jumlah dari 1 menjadi 3
Expected: Total menjadi Rp45.000
Actual: Total tetap Rp15.000
Bukti: video-keranjang.mp4
```

## Judul buruk dan baik

| Buruk | Baik |
|-------|------|
| Keranjang error | Total keranjang tidak berubah saat jumlah barang ditambah |
| TOLONG CEPAT!!! | Tombol Bayar tidak merespons di Safari iPhone |

## Kebiasaan baik

- Satu laporan untuk satu bug.
- Ulangi langkahnya sekali lagi sebelum mengirim. Kalau hanya kadang muncul, tulis seberapa sering, misalnya "3 dari 10 kali".
- Cari dulu, mungkin sudah ada yang melaporkan.
- Tulis fakta, jangan menyalahkan orang. "Total tetap Rp15.000" lebih berguna daripada "programmernya kurang teliti".
- Tutupi password dan data pribadi di screenshot.

## Coba sendiri

[Latihan: Tulis laporan bug](/exercises/qa06_01_laporan_bug)
