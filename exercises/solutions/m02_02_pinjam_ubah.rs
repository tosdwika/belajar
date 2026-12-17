fn tambah_salam(nama: &mut String) {
    nama.push_str(", selamat datang");
}

fn salam() -> String {
    let mut teks = String::from("Sari");
    tambah_salam(&mut teks);
    teks
}
