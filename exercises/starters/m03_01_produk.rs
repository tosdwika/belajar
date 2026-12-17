// # Harga diskon
//
// Lengkapi method `harga_diskon`. Method ini menerima persen diskon dan mengembalikan harga setelah dipotong.
//
// Contoh: harga 200_000 dengan diskon 25 persen menjadi 150_000.
//
// Rumus: harga - harga × persen / 100. Harga aslinya tidak boleh berubah.

struct Produk {
    nama: String,
    harga: u32,
}

impl Produk {
    fn new(nama: &str, harga: u32) -> Self {
        Self {
            nama: String::from(nama),
            harga,
        }
    }

    fn harga_diskon(&self, persen: u32) -> u32 {
        todo!("hitung harga setelah diskon")
    }
}
