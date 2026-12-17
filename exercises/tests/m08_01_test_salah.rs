include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m08_01_test_salah.rs"
));

#[test]
fn fungsi_pajak_tidak_diubah() {
    assert_eq!(harga_setelah_pajak(200_000), 222_000);
    assert_eq!(harga_setelah_pajak(0), 0);
}
