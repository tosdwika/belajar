include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m06_03_stok_error.rs"
));

#[test]
fn stok_cukup() {
    assert_eq!(ambil(10, 3), Ok(7));
    assert_eq!(ambil(4, 4), Ok(0));
}

#[test]
fn stok_kurang_tidak_panik() {
    let error = ambil(2, 5).unwrap_err();
    assert_eq!(error, StokError::StokKurang { sisa: 2 });
    assert_eq!(error.to_string(), "stok kurang: sisa 2");
}

#[test]
fn jumlah_nol() {
    assert_eq!(ambil(5, 0), Err(StokError::JumlahNol));
}
