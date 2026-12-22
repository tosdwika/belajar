# Membuat pencarian lebih baik

**Intinya:** kalau potongan yang diambil salah, jawabannya ikut salah. Jadi perbaiki pencariannya dulu, baru promptnya.

**Analogi:** murid pintar yang diberi buku yang salah tetap tidak bisa menjawab.

## Pencarian kata dan pencarian makna

| Cara | Kuat untuk | Lemah untuk |
|------|------------|-------------|
| Kata (keyword) | kode produk, nama, nomor | kata yang berbeda tapi artinya sama |
| Makna (semantic) | pertanyaan dengan bahasa bebas | kode seperti `KG-250` |

Menggabungkan keduanya disebut **hybrid search**.

## Reranking

1. Ambil banyak dulu dengan cepat, misalnya 50 potongan.
2. Nilai ulang dengan model yang lebih teliti.
3. Pakai 5 yang terbaik.

## Menulis ulang pertanyaan

Pelanggan bertanya "Kalau yang itu berapa?" Tanpa riwayat, pencarian bingung. Ubah dulu menjadi "Berapa harga Kopi Gayo 250 gram?", baru cari.

## Menyaring

Pakai metadata untuk membuang yang tidak boleh atau sudah tidak berlaku, **sebelum** potongan sampai ke model. Kalau pelanggan tidak boleh melihat dokumen karyawan, dokumen itu tidak boleh ikut terambil.

## Coba sendiri

[Latihan: Pilih cara mencari](/exercises/ai06_03_cara_mencari)
