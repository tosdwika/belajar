// # Baca umur
//
// `baca_umur` mengubah teks menjadi angka umur (`u8`, 0 sampai 255).
//
// Sekarang fungsi ini panik kalau teksnya bukan angka. Ganti `.unwrap()` dengan `?`, supaya error-nya dikembalikan sebagai `Err`.

use std::num::ParseIntError;

fn baca_umur(teks: &str) -> Result<u8, ParseIntError> {
    let umur: u8 = teks.trim().parse().unwrap();
    Ok(umur)
}
