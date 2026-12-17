mod toko {
    pub fn hitung_ongkir(berat_kg: u32) -> u32 {
        berat_kg * 9_000
    }
}

fn ongkir(berat_kg: u32) -> u32 {
    toko::hitung_ongkir(berat_kg)
}
