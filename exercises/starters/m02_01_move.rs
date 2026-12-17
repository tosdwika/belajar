// # Nama yang sudah pindah
//
// `dua_sapaan` memanggil `sapa` dua kali dengan nama yang sama, tapi kodenya belum bisa di-compile.
//
// Perbaiki supaya hasilnya `("Halo, Budi!", "Halo, Budi!")`.
//
// `format!` sama seperti `println!`, bedanya hasilnya disimpan sebagai `String`, tidak dicetak.

fn sapa(nama: String) -> String {
    format!("Halo, {nama}!")
}

fn dua_sapaan() -> (String, String) {
    let nama = String::from("Budi");
    let pertama = sapa(nama);
    let kedua = sapa(nama);
    (pertama, kedua)
}
