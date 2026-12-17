-- # Bersihkan pesanan batal
--
-- Hapus semua pesanan yang statusnya `batal`, **beserta** barang-barangnya di tabel `detail_pesanan`.
-- Pesanan lain tidak boleh ikut terhapus.
--
-- Query di bawah ditolak database dengan pesan FOREIGN KEY. Perbaiki urutannya.
--
-- Petunjuk: untuk menghapus detail dari pesanan yang batal, pakai subquery
-- `WHERE pesanan_id IN (SELECT id FROM pesanan WHERE status = 'batal')`.

DELETE FROM pesanan
WHERE status = 'batal';
