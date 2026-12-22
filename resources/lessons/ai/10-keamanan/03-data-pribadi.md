# Menjaga data pribadi

**Intinya:** jangan mengirim data pribadi ke model kalau tidak perlu. Kalau terpaksa, sensor dulu.

**Analogi:** meminta tolong orang membaca surat. Tutup dulu nomor rekeningnya.

**Data pribadi** (PII) adalah data yang bisa menunjuk ke seseorang: nama lengkap, nomor HP, email, alamat, nomor KTP.

Di Indonesia, perlindungannya diatur di Undang-Undang Pelindungan Data Pribadi (UU Nomor 27 Tahun 2022). Untuk urusan hukum, tanyakan ke ahlinya.

## Pertanyaan sebelum mengirim data

1. Apakah model benar-benar butuh data ini?
2. Disimpan berapa lama oleh penyedia layanan?
3. Apakah dipakai untuk melatih model mereka?
4. Apakah pengguna tahu dan setuju?

## Menyensor

```text
Sebelum: Halo, saya Budi, nomor saya 081234567890.
Sesudah: Halo, saya [NAMA], nomor saya [TELEPON].
```

Sensor sederhana memakai pola: ada tanda `@` berarti mungkin email. Pola tidak sempurna, jadi harus dites. Terlalu longgar membuat data bocor. Terlalu ketat membuat "saya beli 2 kopi" ikut disensor.

## Jangan lupa log

Catatan aplikasi sering menyimpan seluruh isi obrolan. Sensor juga di sana, dan hapus setelah tidak diperlukan.

## Coba sendiri

[Latihan: Uji mesin sensor](/exercises/ai10_03_mesin_sensor)
