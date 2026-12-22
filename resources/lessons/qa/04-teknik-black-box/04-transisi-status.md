# Transisi status: urutan yang boleh dan tidak

**Intinya:** banyak benda di aplikasi punya status yang berubah. Tes perubahan yang boleh, dan pastikan yang tidak boleh ditolak.

**Analogi:** pintu. Pintu terbuka bisa ditutup. Pintu tertutup bisa dikunci. Tapi pintu yang masih terbuka tidak bisa dikunci.

## Contoh: akun pengguna

| Status sekarang | Aksi | Status baru |
|-----------------|------|-------------|
| belum aktif | verifikasi | aktif |
| aktif | blokir | terblokir |
| terblokir | buka blokir | aktif |

Tabel itu berisi semua yang **boleh**. Yang tidak tertulis berarti tidak boleh. Contohnya, akun yang belum aktif tidak bisa di-"buka blokir".

## Dua jenis test

1. **Jalur yang boleh**: coba setiap baris di tabel minimal sekali.
2. **Jalur terlarang**: ambil status, lalu coba aksi yang tidak seharusnya.

Yang kedua sering terlupa. Padahal bug seperti "pesanan yang sudah dikirim masih bisa dibatalkan" bisa membuat toko rugi barang dan uang.

## Coba sendiri

[Latihan: Status pesanan](/exercises/qa04_04_status_pesanan)
