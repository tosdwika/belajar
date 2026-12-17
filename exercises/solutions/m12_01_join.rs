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
    tokio::join!(ambil_profil(), ambil_pesanan(), ambil_saldo())
}
