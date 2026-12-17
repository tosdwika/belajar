include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m12_01_join.rs"
));

#[tokio::test]
async fn tiga_data_diambil_bersamaan() {
    let mulai = std::time::Instant::now();
    let hasil = ambil_semua().await;
    let waktu = mulai.elapsed();

    assert_eq!(
        hasil,
        (
            String::from("profil"),
            String::from("pesanan"),
            String::from("saldo")
        )
    );
    assert!(
        waktu < std::time::Duration::from_millis(600),
        "masih diambil satu per satu: butuh {waktu:?}, seharusnya di bawah 600ms"
    );
}
