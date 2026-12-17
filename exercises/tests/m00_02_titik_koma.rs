include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m00_02_titik_koma.rs"
));

#[test]
fn jumlah_dua_tambah_tiga() {
    assert_eq!(jumlah(), 5);
}
