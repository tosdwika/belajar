// # Buka akses fungsi
//
// Fungsi `ongkir` memanggil `hitung_ongkir` yang ada di dalam modul `toko`, tapi ditolak compiler.
//
// Buka aksesnya supaya `ongkir(3)` menghasilkan `27000`.

mod toko {
    fn hitung_ongkir(berat_kg: u32) -> u32 {
        berat_kg * 9_000
    }
}

fn ongkir(berat_kg: u32) -> u32 {
    toko::hitung_ongkir(berat_kg)
}
