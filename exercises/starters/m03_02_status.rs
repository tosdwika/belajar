// # Status pesanan
//
// Enum `StatusPesanan` punya varian `Batal` yang membawa alasan, tapi `match` di fungsi `keterangan` belum menanganinya.
//
// Tambahkan cabang untuk `Batal`. Hasilnya harus seperti `"Dibatalkan: stok habis"`.

enum StatusPesanan {
    Baru,
    Dikirim { kurir: String },
    Selesai,
    Batal(String),
}

fn keterangan(status: &StatusPesanan) -> String {
    match status {
        StatusPesanan::Baru => String::from("Menunggu diproses"),
        StatusPesanan::Dikirim { kurir } => format!("Dalam perjalanan bersama {kurir}"),
        StatusPesanan::Selesai => String::from("Sudah diterima"),
    }
}
