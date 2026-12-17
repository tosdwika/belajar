include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m05_03_hitung_kata.rs"
));

#[test]
fn kata_berulang_dihitung() {
    let hasil = hitung_kata("aku suka rust aku suka kopi");
    assert_eq!(hasil.len(), 4);
    assert_eq!(hasil["aku"], 2);
    assert_eq!(hasil["suka"], 2);
    assert_eq!(hasil["rust"], 1);
    assert_eq!(hasil["kopi"], 1);
}

#[test]
fn teks_kosong() {
    assert!(hitung_kata("").is_empty());
}
