include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m04_01_pub.rs"
));

#[test]
fn ongkir_per_kilo() {
    assert_eq!(ongkir(3), 27_000);
    assert_eq!(ongkir(1), 9_000);
}
