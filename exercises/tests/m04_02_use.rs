include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m04_02_use.rs"
));

#[test]
fn beranda_menyebut_nama_toko() {
    assert_eq!(app::controllers::beranda(), "Selamat datang di Toko Rust");
}
