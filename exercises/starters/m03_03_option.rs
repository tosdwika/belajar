// # Total bayar
//
// `cari_harga` mengembalikan `Option<u32>`: `Some(harga)` kalau menunya ada, `None` kalau tidak ada.
//
// Perbaiki `total_bayar` dengan `let ... else`: kalau menunya tidak ada, hasilnya `0`.

const MENU: [(&str, u32); 3] = [("kopi", 18_000), ("teh", 8_000), ("roti", 12_000)];

fn cari_harga(nama: &str) -> Option<u32> {
    for (menu, harga) in MENU {
        if menu == nama {
            return Some(harga);
        }
    }
    None
}

fn total_bayar(nama: &str, jumlah: u32) -> u32 {
    let harga = cari_harga(nama);
    harga * jumlah
}
