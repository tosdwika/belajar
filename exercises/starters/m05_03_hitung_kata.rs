// # Hitung kata
//
// `hitung_kata` harus menghitung berapa kali setiap kata muncul.
//
// Contoh: `"aku suka rust aku suka kopi"` menjadi `aku: 2, suka: 2, rust: 1, kopi: 1`.
//
// Kode di bawah selalu mengisi `1`, karena `insert` menimpa nilai lama. Ganti dengan pola `entry(...).or_insert(0)`.

use std::collections::HashMap;

fn hitung_kata(teks: &str) -> HashMap<String, u32> {
    let mut jumlah = HashMap::new();
    for kata in teks.split_whitespace() {
        jumlah.insert(kata.to_string(), 1);
    }
    jumlah
}
