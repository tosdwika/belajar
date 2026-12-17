// # Daftarkan route detail produk
//
// Handler `show` sudah ada, tapi belum didaftarkan di router. Akibatnya `GET /products/7` menghasilkan 404.
//
// Tambahkan route `/products/{id}` yang menuju `show`.

use axum::extract::Path;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Produk {
    id: u32,
    nama: String,
}

async fn index() -> &'static str {
    "daftar produk"
}

async fn show(Path(id): Path<u32>) -> Json<Produk> {
    Json(Produk {
        id,
        nama: format!("Produk {id}"),
    })
}

fn routes() -> Router {
    Router::new().route("/products", get(index))
}
