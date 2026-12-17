// # Laporan transaksi
//
// Lengkapi dua fungsi berikut. Pakai iterator, tanpa `for`.
//
// 1. `total_pemasukan`: jumlahkan transaksi berjenis `"masuk"` saja. Kode sekarang masih ikut menjumlahkan pengeluaran. Tambahkan `.filter(...)`.
// 2. `pengeluaran_besar`: kumpulkan **jumlah** transaksi `"keluar"` yang nilainya 100_000 atau lebih, urutannya tetap.

struct Transaksi {
    jenis: &'static str,
    jumlah: u32,
}

fn total_pemasukan(daftar: &[Transaksi]) -> u32 {
    daftar.iter().map(|t| t.jumlah).sum()
}

fn pengeluaran_besar(daftar: &[Transaksi]) -> Vec<u32> {
    todo!("pakai filter, map, lalu collect")
}
