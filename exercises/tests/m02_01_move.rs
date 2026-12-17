include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m02_01_move.rs"
));

#[test]
fn dua_kali_menyapa() {
    assert_eq!(
        dua_sapaan(),
        (String::from("Halo, Budi!"), String::from("Halo, Budi!"))
    );
}
