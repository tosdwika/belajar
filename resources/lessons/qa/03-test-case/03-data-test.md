# Memilih data test

**Intinya:** data yang kamu ketik menentukan bug yang kamu temukan. Pilih data yang benar dan data yang sengaja salah.

**Analogi:** mengetes payung hanya di hari cerah tidak membuktikan apa-apa. Kamu harus menyiramnya dengan air.

## Contoh

Aturan nama pengguna Toko Sinau: 5 sampai 12 karakter dan tidak boleh ada spasi.

| pengguna | hasil | Kenapa dipilih |
|----------|-------|----------------|
| budisantoso | diterima | data benar |
| budi | ditolak | terlalu pendek |
| budi santoso | ditolak | ada spasi |

Setiap data punya **satu alasan**. `b s` memang ditolak, tapi kamu tidak tahu ditolak karena pendek atau karena spasi. Kalau pemeriksaan spasinya rusak, test itu tidak akan memberi tahu.

## Jangan pakai data orang sungguhan

Pakai data karangan. Email yang aman untuk contoh berakhiran `example.com` atau `.test`, karena alamat itu tidak dimiliki siapa pun. Data pelanggan asli tidak boleh disalin ke tempat testing tanpa izin.

## Cara mengerjakan latihan berburu bug

Mulai sekarang ada latihan jenis baru. Kamu menulis daftar test, satu test per baris, dan setiap bagian dipisah tanda `|`:

```text
pengguna | hasil
budisantoso | diterima
```

Sinau lalu menjalankan daftarmu ke beberapa versi aplikasi yang **sengaja diberi bug**. Kamu lulus kalau semua bug tertangkap. Untuk mengetes isian kosong, tulis `(kosong)`.

## Coba sendiri

[Latihan: Berburu bug di nama pengguna](/exercises/qa03_03_nama_pengguna)
