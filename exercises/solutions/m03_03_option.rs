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
    let Some(harga) = cari_harga(nama) else {
        return 0;
    };
    harga * jumlah
}
