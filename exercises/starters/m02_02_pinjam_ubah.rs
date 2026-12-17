// # Pinjam untuk mengubah
//
// `tambah_salam` harus menambahkan teks `", selamat datang"` ke nama yang dipinjamkan.
//
// Hasil `salam()` harus `"Sari, selamat datang"`. Perbaiki error-nya satu per satu. Setelah satu error beres, cek lagi.

fn tambah_salam(nama: &String) {
    nama.push_str(", selamat datang");
}

fn salam() -> String {
    let teks = String::from("Sari");
    tambah_salam(&teks);
    teks
}
