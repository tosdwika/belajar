include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m05_02_inisial.rs"
));

#[test]
fn dua_kata_dan_satu_kata() {
    assert_eq!(inisial("Budi Santoso"), "BS");
    assert_eq!(inisial("Ani"), "A");
}

#[test]
fn huruf_bukan_inggris_tetap_utuh() {
    assert_eq!(inisial("Élodie Ñoño"), "ÉÑ");
}

#[test]
fn teks_kosong() {
    assert_eq!(inisial("   "), "");
}
