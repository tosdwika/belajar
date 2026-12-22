# API dan kode status

**Intinya:** API adalah jalan bagi satu program untuk meminta sesuatu ke program lain. Kamu bisa mengetesnya langsung, tanpa layar.

**Analogi:** API seperti pelayan restoran. Kamu (aplikasi) menyebut pesanan, pelayan membawanya ke dapur (server), lalu kembali membawa makanan atau kabar "maaf, habis".

## Empat permintaan yang paling umum

| Method | Artinya | Contoh |
|--------|---------|--------|
| GET | mengambil data | `GET /produk` |
| POST | membuat data baru | `POST /pesanan` |
| PUT / PATCH | mengubah data | `PATCH /produk/7` |
| DELETE | menghapus data | `DELETE /keranjang/3` |

## Kode status: jawaban singkat server

| Kode | Artinya |
|------|---------|
| 200 | berhasil |
| 201 | berhasil, data baru dibuat |
| 400 | permintaanmu salah, misalnya isian tidak lengkap |
| 401 | kamu belum login |
| 403 | kamu sudah login, tapi tidak boleh |
| 404 | yang dicari tidak ada |
| 500 | server-nya rusak |

Cara mengingat angka depannya:

- **2xx**: berhasil.
- **4xx**: yang meminta salah.
- **5xx**: server yang salah.

Kalau kamu mengirim data salah dan server menjawab `500`, itu bug. Seharusnya server menolak dengan sopan memakai `400`.

## Kenapa API dites langsung

Test-nya cepat, dan bisa dilakukan sebelum layarnya jadi. Selain itu, orang jahat bisa mengirim permintaan langsung ke API tanpa lewat layarmu. Pemeriksaan yang hanya ada di layar tidak melindungi apa-apa.

## Coba sendiri

[Latihan: Kode status yang tepat](/exercises/qa08_01_kode_status)
