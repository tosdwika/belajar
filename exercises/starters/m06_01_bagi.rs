// # Pembagian yang aman
//
// `bagi` masih panik kalau pembaginya nol. Ubah supaya mengembalikan `Err` dengan pesan `"tidak bisa dibagi nol"`.
//
// Contoh: `bagi(10, 2)` menjadi `Ok(5)`, dan `bagi(1, 0)` menjadi `Err("tidak bisa dibagi nol")`.

fn bagi(a: i32, b: i32) -> Result<i32, String> {
    Ok(a / b)
}
