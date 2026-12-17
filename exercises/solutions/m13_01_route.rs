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
    Router::new()
        .route("/products", get(index))
        .route("/products/{id}", get(show))
}
