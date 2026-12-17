include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m15_01_config.rs"
));

#[test]
fn tidak_diisi_pakai_bawaan() {
    assert_eq!(port_dari(None), Ok(8000));
}

#[test]
fn angka_yang_benar() {
    assert_eq!(port_dari(Some("9000")), Ok(9000));
}

#[test]
fn isi_salah_jadi_pesan_jelas() {
    assert_eq!(
        port_dari(Some("abc")),
        Err(String::from("APP_PORT harus angka 1-65535, isinya: abc"))
    );
    assert_eq!(
        port_dari(Some("70000")),
        Err(String::from("APP_PORT harus angka 1-65535, isinya: 70000"))
    );
}
