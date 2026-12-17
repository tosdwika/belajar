// # Terima semua jenis teks
//
// Test memanggil `sapa` dengan dua cara: `sapa(&String::from("Ani"))` dan `sapa("Budi")`.
//
// Cara kedua masih ditolak compiler. Ubah tipe parameter `sapa` supaya dua-duanya diterima.

fn sapa(nama: &String) -> String {
    format!("Halo, {nama}")
}
