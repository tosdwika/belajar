include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m09_01_pengali.rs"
));

#[test]
fn pengali_tiga_dan_sepuluh() {
    let kali_tiga = buat_pengali(3);
    let kali_sepuluh = buat_pengali(10);
    assert_eq!(kali_tiga(5), 15);
    assert_eq!(kali_sepuluh(5), 50);
    assert_eq!(kali_tiga(-2), -6);
}
