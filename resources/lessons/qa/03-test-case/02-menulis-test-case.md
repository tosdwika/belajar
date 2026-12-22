# Menulis test case yang rapi

**Intinya:** test case yang baik bisa diikuti orang yang belum pernah melihat aplikasinya, dan hasilnya tetap sama.

**Analogi:** seperti petunjuk merakit lemari. Kalau petunjuknya hanya "pasang semua bagian", tiap orang akan membuat lemari yang berbeda.

## Isi test case

| Bagian | Isinya |
|--------|--------|
| ID | nomor unik, misalnya TC-LOGIN-01 |
| Judul | apa yang dites, dalam satu kalimat |
| Precondition | keadaan yang harus siap sebelum mulai |
| Langkah | dinomori, satu langkah satu tindakan |
| Data test | nilai yang diketik |
| Expected result | hasil yang seharusnya |
| Status | Pass, Fail, Blocked, atau Not Run |

`Blocked` artinya test belum bisa dijalankan karena terhalang masalah lain, misalnya halaman login-nya sedang mati.

## Contoh

```text
ID: TC-LOGIN-02
Judul: Masuk dengan password salah ditolak
Precondition: Akun budi@contoh.test sudah terdaftar
Langkah:
1. Buka halaman Masuk
2. Isi email dengan budi@contoh.test
3. Isi password dengan salah123
4. Klik tombol Masuk
Expected result: Muncul pesan "Email atau password salah", dan pengguna tetap di halaman Masuk
```

## Buruk dan baik

| Buruk | Baik |
|-------|------|
| Isi data yang benar | Isi email dengan budi@contoh.test |
| Hasilnya sesuai | Muncul pesan "Pesanan berhasil dibuat" |
| Isi form lalu klik Simpan lalu cek daftar | tiga langkah terpisah |

Expected result harus sesuatu yang **bisa dilihat**. "Berjalan lancar" tidak bisa dilihat.

## Coba sendiri

[Latihan: Tulis test case keranjang](/exercises/qa03_02_test_case_keranjang)
