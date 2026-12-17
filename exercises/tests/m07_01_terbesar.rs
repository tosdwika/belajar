include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m07_01_terbesar.rs"
));

#[test]
fn angka_bulat_dan_desimal() {
    assert_eq!(terbesar(&[3, 9, 2]), 9);
    assert_eq!(terbesar(&[-5, -2, -8]), -2);
    assert_eq!(terbesar(&[1.5, 0.5, 2.25]), 2.25);
}

#[test]
fn huruf() {
    assert_eq!(terbesar(&['r', 'u', 's', 't']), 'u');
}
