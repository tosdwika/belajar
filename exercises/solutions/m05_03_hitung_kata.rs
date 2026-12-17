use std::collections::HashMap;

fn hitung_kata(teks: &str) -> HashMap<String, u32> {
    let mut jumlah = HashMap::new();
    for kata in teks.split_whitespace() {
        *jumlah.entry(kata.to_string()).or_insert(0) += 1;
    }
    jumlah
}
