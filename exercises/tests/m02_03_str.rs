include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m02_03_str.rs"
));

#[test]
fn menerima_string_dan_literal() {
    let dari_input = String::from("Ani");
    assert_eq!(sapa(&dari_input), "Halo, Ani");
    assert_eq!(sapa("Budi"), "Halo, Budi");
}
