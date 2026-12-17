include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m06_01_bagi.rs"
));

#[test]
fn pembagian_biasa() {
    assert_eq!(bagi(10, 2), Ok(5));
    assert_eq!(bagi(-9, 3), Ok(-3));
}

#[test]
fn dibagi_nol_tidak_panik() {
    assert_eq!(bagi(1, 0), Err(String::from("tidak bisa dibagi nol")));
}
