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
        StatusPesanan::Batal(alasan) => format!("Dibatalkan: {alasan}"),
    }
}
