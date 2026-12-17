// # FizzBuzz
//
// Aturan permainan FizzBuzz:
//
// - kelipatan 3 dan 5 → `"FizzBuzz"`
// - kelipatan 3 saja → `"Fizz"`
// - kelipatan 5 saja → `"Buzz"`
// - selain itu → angkanya sendiri, misalnya `"7"`
//
// Kode di bawah sudah hampir benar, tapi angka 15 malah jadi `"Fizz"`. Perbaiki urutan pengecekannya.

fn fizzbuzz(n: u32) -> String {
    if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}
