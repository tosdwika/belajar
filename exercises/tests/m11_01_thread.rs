include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m11_01_thread.rs"
));

#[test]
fn dijumlah_di_thread_lain() {
    assert_eq!(jumlah_di_thread(vec![1, 2, 3, 4]), 10);
    assert_eq!(jumlah_di_thread(Vec::new()), 0);
}
