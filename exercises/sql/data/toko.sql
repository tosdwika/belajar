-- Data contoh Toko Sinau: dipakai semua latihan SQL.
-- Setiap kali jawaban dicek, database baru di memori dibuat dari file ini,
-- jadi perintah INSERT/UPDATE/DELETE di latihan tidak merusak latihan lain.

CREATE TABLE pelanggan (
    id INTEGER PRIMARY KEY,
    nama TEXT NOT NULL,
    kota TEXT NOT NULL,
    email TEXT UNIQUE,
    tanggal_daftar TEXT NOT NULL
);

CREATE TABLE produk (
    id INTEGER PRIMARY KEY,
    nama TEXT NOT NULL,
    kategori TEXT NOT NULL,
    harga INTEGER NOT NULL CHECK (harga > 0),
    stok INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE pesanan (
    id INTEGER PRIMARY KEY,
    pelanggan_id INTEGER NOT NULL REFERENCES pelanggan (id),
    tanggal TEXT NOT NULL,
    status TEXT NOT NULL
);

CREATE TABLE detail_pesanan (
    pesanan_id INTEGER NOT NULL REFERENCES pesanan (id),
    produk_id INTEGER NOT NULL REFERENCES produk (id),
    jumlah INTEGER NOT NULL CHECK (jumlah > 0),
    harga_satuan INTEGER NOT NULL,
    PRIMARY KEY (pesanan_id, produk_id)
);

CREATE TABLE karyawan (
    id INTEGER PRIMARY KEY,
    nama TEXT NOT NULL,
    jabatan TEXT NOT NULL,
    atasan_id INTEGER REFERENCES karyawan (id),
    gaji INTEGER NOT NULL
);

INSERT INTO pelanggan (id, nama, kota, email, tanggal_daftar) VALUES
    (1, 'Budi Santoso', 'Jakarta', 'budi@example.com', '2025-01-05'),
    (2, 'Siti Aminah', 'Bandung', 'siti@example.com', '2025-01-20'),
    (3, 'Agus Wijaya', 'Surabaya', NULL, '2025-02-11'),
    (4, 'Dewi Lestari', 'Jakarta', 'dewi@example.com', '2025-03-02'),
    (5, 'Rudi Hartono', 'Yogyakarta', 'rudi@example.com', '2025-03-15'),
    (6, 'Rina Marlina', 'Bandung', NULL, '2025-04-09'),
    (7, 'Joko Susilo', 'Semarang', 'joko@example.com', '2025-05-21'),
    (8, 'Maya Sari', 'Jakarta', 'maya@example.com', '2025-06-30');

INSERT INTO produk (id, nama, kategori, harga, stok) VALUES
    (1, 'Kopi Arabika 250g', 'Minuman', 85000, 20),
    (2, 'Kopi Robusta 250g', 'Minuman', 60000, 35),
    (3, 'Teh Melati', 'Minuman', 15000, 50),
    (4, 'Gula Aren 500g', 'Bahan', 30000, 0),
    (5, 'Susu UHT 1L', 'Minuman', 22000, 40),
    (6, 'Keripik Singkong', 'Camilan', 12000, 60),
    (7, 'Kacang Mete 200g', 'Camilan', 55000, 15),
    (8, 'Cokelat Batang', 'Camilan', 18000, 25),
    (9, 'Gelas Kopi Keramik', 'Perlengkapan', 45000, 10),
    (10, 'Saringan Kopi', 'Perlengkapan', 35000, 0);

INSERT INTO pesanan (id, pelanggan_id, tanggal, status) VALUES
    (1, 1, '2025-07-01', 'selesai'),
    (2, 2, '2025-07-03', 'selesai'),
    (3, 1, '2025-07-10', 'selesai'),
    (4, 3, '2025-07-12', 'batal'),
    (5, 4, '2025-07-15', 'selesai'),
    (6, 5, '2025-08-02', 'dikirim'),
    (7, 2, '2025-08-05', 'selesai'),
    (8, 6, '2025-08-09', 'selesai'),
    (9, 1, '2025-08-20', 'dikirim'),
    (10, 7, '2025-09-01', 'baru'),
    (11, 4, '2025-09-03', 'baru'),
    (12, 5, '2025-09-10', 'selesai');

INSERT INTO detail_pesanan (pesanan_id, produk_id, jumlah, harga_satuan) VALUES
    (1, 1, 2, 85000),
    (1, 6, 3, 12000),
    (2, 3, 4, 15000),
    (2, 8, 2, 18000),
    (3, 2, 1, 60000),
    (3, 9, 2, 45000),
    (4, 7, 1, 55000),
    (5, 1, 1, 85000),
    (5, 5, 2, 22000),
    (5, 6, 1, 12000),
    (6, 10, 1, 35000),
    (7, 2, 2, 60000),
    (8, 3, 2, 15000),
    (8, 8, 1, 18000),
    (9, 7, 2, 55000),
    (10, 1, 1, 85000),
    (11, 5, 3, 22000),
    (12, 6, 5, 12000),
    (12, 3, 1, 15000);

INSERT INTO karyawan (id, nama, jabatan, atasan_id, gaji) VALUES
    (1, 'Hendra', 'Pemilik', NULL, 15000000),
    (2, 'Lina', 'Manajer Toko', 1, 9000000),
    (3, 'Tono', 'Kasir', 2, 5000000),
    (4, 'Wati', 'Kasir', 2, 5000000),
    (5, 'Bayu', 'Kepala Gudang', 2, 6000000),
    (6, 'Nina', 'Staf Gudang', 5, 4500000);
