include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m08_02_should_panic.rs"
));

#[test]
fn dibagi_rata() {
    assert_eq!(bagi_rata(10_000, 4), 2_500);
}

#[test]
#[should_panic(expected = "jumlah orang tidak boleh 0")]
fn nol_orang_panik_dengan_pesan_jelas() {
    bagi_rata(10_000, 0);
}
