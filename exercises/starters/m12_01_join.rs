// # Ambil data bersamaan
//
// Halaman profil butuh tiga data. Setiap data butuh 300 milidetik untuk diambil.
//
// Sekarang ketiganya diambil satu per satu, jadi totalnya 900 milidetik. Test meminta semuanya selesai di bawah 600 milidetik.
//
// Ambil ketiganya bersamaan dengan `tokio::join!`.

use std::time::Duration;
use tokio::time::sleep;

async fn ambil_profil() -> String {
    sleep(Duration::from_millis(300)).await;
    String::from("profil")
}

async fn ambil_pesanan() -> String {
    sleep(Duration::from_millis(300)).await;
    String::from("pesanan")
}

async fn ambil_saldo() -> String {
    sleep(Duration::from_millis(300)).await;
    String::from("saldo")
}

async fn ambil_semua() -> (String, String, String) {
    let profil = ambil_profil().await;
    let pesanan = ambil_pesanan().await;
    let saldo = ambil_saldo().await;
    (profil, pesanan, saldo)
}
