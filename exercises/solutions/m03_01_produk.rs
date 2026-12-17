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
        self.harga - self.harga * persen / 100
    }
}
