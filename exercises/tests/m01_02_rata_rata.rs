include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m01_02_rata_rata.rs"
));

#[test]
fn rata_rata_tiga_nilai() {
    assert_eq!(rata_rata([80.0, 90.0, 70.0]), 80.0);
    assert_eq!(rata_rata([100.0, 100.0, 100.0]), 100.0);
    assert_eq!(rata_rata([0.0, 0.0, 6.0]), 2.0);
}
