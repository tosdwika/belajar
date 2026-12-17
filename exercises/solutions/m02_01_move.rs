fn sapa(nama: String) -> String {
    format!("Halo, {nama}!")
}

fn dua_sapaan() -> (String, String) {
    let nama = String::from("Budi");
    let pertama = sapa(nama.clone());
    let kedua = sapa(nama);
    (pertama, kedua)
}
