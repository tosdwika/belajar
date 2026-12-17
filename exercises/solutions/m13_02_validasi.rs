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
        if self.nama.trim().is_empty() {
            return Err(String::from("nama wajib diisi"));
        }
        if self.harga == 0 {
            return Err(String::from("harga harus lebih dari 0"));
        }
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
