include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m01_04_fizzbuzz.rs"
));

#[test]
fn kelipatan_tiga_dan_lima() {
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(30), "FizzBuzz");
}

#[test]
fn kelipatan_tiga_saja_atau_lima_saja() {
    assert_eq!(fizzbuzz(3), "Fizz");
    assert_eq!(fizzbuzz(5), "Buzz");
}

#[test]
fn angka_biasa() {
    assert_eq!(fizzbuzz(7), "7");
}
