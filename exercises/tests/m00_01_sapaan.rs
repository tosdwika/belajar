include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m00_01_sapaan.rs"
));

#[test]
fn sapaan_dalam_bahasa_indonesia() {
    assert_eq!(sapaan(), "Halo, dunia!");
}
