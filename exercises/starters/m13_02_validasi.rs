// # Validasi produk baru
//
// `POST /products` selalu berhasil (201), bahkan kalau nama kosong atau harga 0.
//
// Isi method `validate` dengan dua aturan. Pesannya harus persis seperti ini:
//
// - nama kosong atau hanya spasi → `"nama wajib diisi"`
// - harga 0 → `"harga harus lebih dari 0"`
//
// Handler `store` sudah mengubah `Err` menjadi status 422.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct ProdukBaru {
    nama: String,
    harga: u32,
}

impl ProdukBaru {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Serialize)]
struct Produk {
    id: u32,
    nama: String,
    harga: u32,
}

async fn store(Json(input): Json<ProdukBaru>) -> Response {
    if let Err(pesan) = input.validate() {
        return (StatusCode::UNPROCESSABLE_ENTITY, pesan).into_response();
    }
    let produk = Produk {
        id: 1,
        nama: input.nama.trim().to_string(),
        harga: input.harga,
    };
    (StatusCode::CREATED, Json(produk)).into_response()
}

fn routes() -> Router {
    Router::new().route("/products", post(store))
}
