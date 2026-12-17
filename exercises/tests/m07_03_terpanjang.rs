include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m07_03_terpanjang.rs"
));

#[test]
fn memilih_yang_lebih_panjang() {
    assert_eq!(terpanjang("rambutan", "apel"), "rambutan");
    assert_eq!(terpanjang("apel", "rambutan"), "rambutan");
}

#[test]
fn sama_panjang_ambil_yang_pertama() {
    assert_eq!(terpanjang("kopi", "susu"), "kopi");
}
