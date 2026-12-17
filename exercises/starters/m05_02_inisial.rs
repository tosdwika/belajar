// # Inisial nama
//
// `inisial` mengambil huruf pertama dari setiap kata. Contoh: `"Budi Santoso"` menjadi `"BS"`.
//
// Kodenya ditolak compiler karena mengambil huruf dengan `kata[0]`. Ganti dengan `.chars().next()`.
//
// Petunjuk: `if let Some(huruf) = kata.chars().next() { ... }`

fn inisial(nama_lengkap: &str) -> String {
    let mut hasil = String::new();
    for kata in nama_lengkap.split_whitespace() {
        hasil.push(kata[0]);
    }
    hasil
}
