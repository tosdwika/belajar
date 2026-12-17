include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m06_02_baca_umur.rs"
));

#[test]
fn angka_yang_benar() {
    assert_eq!(baca_umur("25"), Ok(25));
    assert_eq!(baca_umur(" 7 "), Ok(7));
}

#[test]
fn bukan_angka_atau_kebesaran() {
    assert!(baca_umur("dua puluh").is_err());
    assert!(baca_umur("300").is_err());
    assert!(baca_umur("").is_err());
}
