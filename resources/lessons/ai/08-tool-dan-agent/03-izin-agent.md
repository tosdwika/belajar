# Memberi izin seperlunya

**Intinya:** beri agent hak akses sekecil mungkin. Untuk tindakan yang berbahaya, minta persetujuan manusia.

**Analogi:** karyawan baru. Hari pertama ia boleh melihat stok, tapi belum memegang kunci brankas.

## Tiga tingkat tindakan

| Tingkat | Contoh | Aturan |
|---------|--------|--------|
| Aman | membaca status pesanan | langsung jalan |
| Perlu hati-hati | mengembalikan uang | minta persetujuan kalau jumlahnya besar |
| Terlalu bahaya | menghapus semua data pelanggan | jangan sediakan alatnya |

## Penjaganya harus di kode

Menulis "jangan mengembalikan uang lebih dari Rp100.000" di prompt **tidak cukup**, karena model bisa salah atau ditipu. Batasnya harus diperiksa oleh kode sebelum alat dijalankan.

## Kebiasaan baik

- Alat memakai hak akses pelanggan yang sedang bertanya, bukan hak admin.
- Catat setiap tindakan: siapa, kapan, alat apa, dan hasilnya.
- Buat tindakan yang bisa dibatalkan kalau memungkinkan.
- Saat meminta persetujuan, tampilkan rinciannya. "Kembalikan Rp250.000 ke Budi?" lebih baik daripada "Lanjutkan?"

## Coba sendiri

[Latihan: Penjaga izin](/exercises/ai08_03_penjaga_izin)
