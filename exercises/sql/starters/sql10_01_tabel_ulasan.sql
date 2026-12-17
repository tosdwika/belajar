-- # Buat tabel ulasan
--
-- Buat tabel `ulasan` untuk menyimpan ulasan pembeli, dengan kolom berurutan seperti ini:
--
-- | Kolom | Tipe | Aturan |
-- |-------|------|--------|
-- | `id` | INTEGER | primary key |
-- | `produk_id` | INTEGER | wajib diisi, menunjuk ke `produk (id)` |
-- | `bintang` | INTEGER | wajib diisi, hanya boleh 1 sampai 5 |
-- | `komentar` | TEXT | boleh kosong |
--
-- Pengecek akan memeriksa nama, tipe, dan aturan wajib diisi setiap kolom.

CREATE TABLE ulasan (
    id INTEGER PRIMARY KEY
);
