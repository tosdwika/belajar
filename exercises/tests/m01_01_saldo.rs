include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m01_01_saldo.rs"
));

#[test]
fn saldo_bertambah_lalu_berkurang() {
    assert_eq!(saldo_akhir(), 1300);
}
