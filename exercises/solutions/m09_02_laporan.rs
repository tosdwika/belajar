struct Transaksi {
    jenis: &'static str,
    jumlah: u32,
}

fn total_pemasukan(daftar: &[Transaksi]) -> u32 {
    daftar
        .iter()
        .filter(|t| t.jenis == "masuk")
        .map(|t| t.jumlah)
        .sum()
}

fn pengeluaran_besar(daftar: &[Transaksi]) -> Vec<u32> {
    daftar
        .iter()
        .filter(|t| t.jenis == "keluar" && t.jumlah >= 100_000)
        .map(|t| t.jumlah)
        .collect()
}
