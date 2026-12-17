// # 404 untuk produk yang tidak ada
//
// `GET /products/99` membuat handler panik karena `.unwrap()` bertemu `None`.
//
// Ubah supaya produk yang tidak ada menghasilkan status 404. Petunjuk: `.ok_or(StatusCode::NOT_FOUND)?`

use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Serialize, Clone)]
struct Produk {
    id: u32,
    nama: &'static str,
}

const PRODUK: [Produk; 2] = [
    Produk {
        id: 1,
        nama: "Kopi",
    },
    Produk { id: 2, nama: "Teh" },
];

fn cari(id: u32) -> Option<Produk> {
    PRODUK.iter().find(|p| p.id == id).cloned()
}

async fn show(Path(id): Path<u32>) -> Result<Json<Produk>, StatusCode> {
    let produk = cari(id).unwrap();
    Ok(Json(produk))
}

fn routes() -> Router {
    Router::new().route("/products/{id}", get(show))
}
