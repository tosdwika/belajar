include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m11_02_arc_mutex.rs"
));

#[test]
fn satu_sampai_seribu() {
    assert_eq!(total_paralel((1..=1000).collect()), 500_500);
}

#[test]
fn daftar_pendek_dan_kosong() {
    assert_eq!(total_paralel(vec![5, 7]), 12);
    assert_eq!(total_paralel(Vec::new()), 0);
}
