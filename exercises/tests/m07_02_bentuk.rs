include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m07_02_bentuk.rs"
));

fn hampir_sama(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.000_001
}

#[test]
fn luas_lingkaran() {
    assert!(hampir_sama(
        Lingkaran { jari_jari: 1.0 }.luas(),
        std::f64::consts::PI
    ));
    assert!(hampir_sama(
        Lingkaran { jari_jari: 2.0 }.luas(),
        4.0 * std::f64::consts::PI
    ));
}

#[test]
fn total_dua_bentuk_berbeda() {
    let total = total_luas(&Persegi { sisi: 2.0 }, &Lingkaran { jari_jari: 1.0 });
    assert!(hampir_sama(total, 4.0 + std::f64::consts::PI));
}
