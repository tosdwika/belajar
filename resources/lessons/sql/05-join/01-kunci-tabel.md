# Primary key dan foreign key

**Intinya:** **primary key** adalah nomor unik setiap baris. **Foreign key** adalah kolom yang menyimpan primary key milik tabel lain, sebagai penunjuk.

**Analogi:** nomor antrean di bank. Setiap nasabah punya nomor unik (primary key). Di catatan teller hanya ditulis "melayani nomor 17" (foreign key). Kalau mau tahu siapa nomor 17, lihat daftar antrean.

Di Toko Sinau:

- `pelanggan.id` adalah primary key tabel pelanggan.
- `pesanan.pelanggan_id` adalah foreign key yang menunjuk ke `pelanggan.id`.

**pelanggan**

| id | nama |
|----|------|
| 1 | Budi Santoso |
| 2 | Siti Aminah |

**pesanan**

| id | pelanggan_id | tanggal |
|----|--------------|---------|
| 1 | 1 | 2025-07-01 |
| 2 | 2 | 2025-07-03 |
| 3 | 1 | 2025-07-10 |

`pelanggan_id` di pesanan nomor 1 dan 3 sama-sama `1`, jadi keduanya milik Budi.

## Kenapa datanya dipisah?

Bayangkan nama pelanggan ditulis ulang di setiap pesanan. Budi belanja 3 kali, jadi namanya tertulis 3 kali. Kalau Budi ganti nama, ketiganya harus diubah. Kalau ada yang terlewat, datanya jadi tidak cocok.

Dengan dipisah, nama Budi hanya tertulis sekali. Pesanan cukup menyimpan nomornya. Cara menyusun tabel seperti ini disebut **normalisasi**.

## Foreign key juga menjaga data

Database menolak pesanan dengan `pelanggan_id = 99` kalau pelanggan nomor 99 tidak ada. Database juga menolak menghapus pelanggan yang masih punya pesanan. Data jadi tidak mudah rusak.

Lalu bagaimana menampilkan pesanan bersama nama pelanggannya? Itu tugas `JOIN`, di pelajaran berikutnya.
