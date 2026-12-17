include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m03_01_produk.rs"
));

#[test]
fn diskon_dua_puluh_lima_persen() {
    let sepatu = Produk::new("Sepatu", 200_000);
    assert_eq!(sepatu.harga_diskon(25), 150_000);
}

#[test]
fn tanpa_diskon_dan_harga_asli_tetap() {
    let tas = Produk::new("Tas", 80_000);
    assert_eq!(tas.harga_diskon(0), 80_000);
    assert_eq!(tas.harga_diskon(10), 72_000);
    assert_eq!(tas.harga, 80_000);
    assert_eq!(tas.nama, "Tas");
}
