include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m01_05_total_belanja.rs"
));

#[test]
fn tanpa_potongan() {
    assert_eq!(total_belanja([10_000, 20_000, 30_000, 5_000]), 65_000);
}

#[test]
fn dapat_potongan() {
    assert_eq!(total_belanja([50_000, 30_000, 15_000, 5_000]), 90_000);
    assert_eq!(total_belanja([100_000, 50_000, 0, 0]), 140_000);
}
