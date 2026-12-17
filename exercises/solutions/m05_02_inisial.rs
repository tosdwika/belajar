fn inisial(nama_lengkap: &str) -> String {
    let mut hasil = String::new();
    for kata in nama_lengkap.split_whitespace() {
        if let Some(huruf) = kata.chars().next() {
            hasil.push(huruf);
        }
    }
    hasil
}
