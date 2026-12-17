include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m01_03_suhu.rs"
));

#[test]
fn titik_beku_dan_titik_didih() {
    assert_eq!(celsius_ke_fahrenheit(0.0), 32.0);
    assert_eq!(celsius_ke_fahrenheit(100.0), 212.0);
}

#[test]
fn suhu_badan() {
    // Angka desimal dibandingkan dengan selisih kecil, karena hasil hitungannya bisa meleset sedikit.
    assert!((celsius_ke_fahrenheit(37.0) - 98.6).abs() < 0.000_001);
}
