include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m02_02_pinjam_ubah.rs"
));

#[test]
fn salam_lengkap() {
    assert_eq!(salam(), "Sari, selamat datang");
}
