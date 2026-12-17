// # Teks terpanjang
//
// `terpanjang` mengembalikan teks yang lebih panjang. Kalau panjangnya sama, kembalikan yang pertama.
//
// Rust belum tahu hasilnya meminjam dari `a` atau dari `b`. Tambahkan lifetime `'a` sesuai saran compiler.

fn terpanjang(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
