include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m09_02_laporan.rs"
));

fn contoh() -> Vec<Transaksi> {
    vec![
        Transaksi {
            jenis: "masuk",
            jumlah: 500_000,
        },
        Transaksi {
            jenis: "keluar",
            jumlah: 150_000,
        },
        Transaksi {
            jenis: "keluar",
            jumlah: 20_000,
        },
        Transaksi {
            jenis: "masuk",
            jumlah: 75_000,
        },
        Transaksi {
            jenis: "keluar",
            jumlah: 100_000,
        },
    ]
}

#[test]
fn hanya_pemasukan_yang_dijumlah() {
    assert_eq!(total_pemasukan(&contoh()), 575_000);
    assert_eq!(total_pemasukan(&[]), 0);
}

#[test]
fn pengeluaran_seratus_ribu_ke_atas() {
    assert_eq!(pengeluaran_besar(&contoh()), vec![150_000, 100_000]);
}
