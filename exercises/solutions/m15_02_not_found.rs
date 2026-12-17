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
    let produk = cari(id).ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(produk))
}

fn routes() -> Router {
    Router::new().route("/products/{id}", get(show))
}
