# Data Toko Sinau

**Intinya:** semua latihan SQL memakai data toko kecil bernama Toko Sinau. Kenali isinya dulu, supaya soal latihan mudah dibayangkan.

**Analogi:** sebelum disuruh merekap penjualan, karyawan baru diajak keliling toko dulu: ini daftar pelanggan, ini daftar barang, ini buku pesanan.

## Lima tabel

**pelanggan**: orang yang belanja di toko.

| Kolom | Isinya |
|-------|--------|
| `id` | nomor pelanggan |
| `nama` | nama pelanggan |
| `kota` | kota tempat tinggal |
| `email` | alamat email, boleh kosong |
| `tanggal_daftar` | tanggal mendaftar, misalnya `2025-01-05` |

**produk**: barang yang dijual.

| Kolom | Isinya |
|-------|--------|
| `id` | nomor produk |
| `nama` | nama produk |
| `kategori` | Minuman, Camilan, Bahan, atau Perlengkapan |
| `harga` | harga dalam rupiah |
| `stok` | jumlah barang di gudang |

**pesanan**: satu kali belanja.

| Kolom | Isinya |
|-------|--------|
| `id` | nomor pesanan |
| `pelanggan_id` | nomor pelanggan yang memesan |
| `tanggal` | tanggal pesanan |
| `status` | `baru`, `dikirim`, `selesai`, atau `batal` |

**detail_pesanan**: barang apa saja di dalam satu pesanan. Satu pesanan bisa berisi beberapa barang.

| Kolom | Isinya |
|-------|--------|
| `pesanan_id` | nomor pesanan |
| `produk_id` | nomor produk |
| `jumlah` | berapa buah yang dibeli |
| `harga_satuan` | harga satu buah saat dibeli |

**karyawan**: orang yang bekerja di toko.

| Kolom | Isinya |
|-------|--------|
| `id` | nomor karyawan |
| `nama` | nama karyawan |
| `jabatan` | jabatan |
| `atasan_id` | nomor karyawan yang menjadi atasannya, kosong untuk pemilik |
| `gaji` | gaji per bulan |

## Kenapa pesanan tidak menulis nama pelanggan?

Tabel `pesanan` hanya menyimpan `pelanggan_id`, misalnya `1`. Nama pelanggan nomor 1 ada di tabel `pelanggan`. Dengan begitu, kalau nama pelanggan berubah, cukup diubah di satu tempat. Cara menggabungkan keduanya dipelajari di modul JOIN.

## Cara latihan dicek

1. Tulis query di kotak kode, lalu tekan **Cek jawaban**.
2. Sinau membuat salinan baru Toko Sinau, lalu menjalankan query-mu di salinan itu.
3. Hasilnya dibandingkan dengan hasil kunci jawaban. Kalau sama, kamu lulus.

Karena selalu memakai salinan baru, perintah yang mengubah data (misalnya menghapus) tidak merusak latihan lain. Kalau query-mu lebih dari satu kalimat, yang dibandingkan adalah hasil kalimat terakhir.

## Coba sendiri

[Latihan: Lihat semua produk](/exercises/sql00_02_lihat_produk)
