include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m03_03_option.rs"
));

#[test]
fn menu_ada() {
    assert_eq!(total_bayar("kopi", 2), 36_000);
    assert_eq!(total_bayar("roti", 1), 12_000);
}

#[test]
fn menu_tidak_ada() {
    assert_eq!(total_bayar("susu", 3), 0);
}
