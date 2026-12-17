include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m05_01_genap.rs"
));

#[test]
fn hanya_angka_genap() {
    assert_eq!(ambil_genap(&[1, 2, 3, 4, 6]), vec![2, 4, 6]);
}

#[test]
fn tidak_ada_yang_genap() {
    assert_eq!(ambil_genap(&[1, 3, 5]), Vec::<i32>::new());
    assert_eq!(ambil_genap(&[]), Vec::<i32>::new());
}
