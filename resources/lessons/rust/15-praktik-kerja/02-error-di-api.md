# Error di API dan test API

**Intinya:** handler sebaiknya mengembalikan `Result`. Error diubah menjadi status HTTP yang tepat (404, 422, 500), bukan membuat server panik.

**Analogi:** pelayan yang tidak menemukan menu di dapur berkata "maaf, menunya tidak ada" (404). Dia tidak menjatuhkan nampan lalu pergi.

```rust
use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;

#[derive(Serialize, Clone)]
struct Produk {
    id: u32,
    nama: &'static str,
}

fn cari(id: u32) -> Option<Produk> {
    if id == 1 { Some(Produk { id: 1, nama: "Kopi" }) } else { None }
}

async fn show(Path(id): Path<u32>) -> Result<Json<Produk>, StatusCode> {
    let produk = cari(id).ok_or(StatusCode::NOT_FOUND)?; // None jadi 404
    Ok(Json(produk))
}
```

- `.ok_or(...)` mengubah `Option` menjadi `Result`: `Some(x)` jadi `Ok(x)`, `None` jadi `Err(...)`.
- Setelah itu, `?` langsung mengembalikan 404 kalau datanya tidak ada.

## Error buatan sendiri yang jadi response

Untuk aplikasi besar, buat satu tipe error yang tahu cara menjadi response:

```rust
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

enum ApiError {
    TidakDitemukan,
    Database(sqlx::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::TidakDitemukan => {
                (StatusCode::NOT_FOUND, "data tidak ditemukan").into_response()
            }
            ApiError::Database(error) => {
                tracing::error!("database error: {error}"); // detail hanya di log
                (StatusCode::INTERNAL_SERVER_ERROR, "terjadi kesalahan").into_response()
            }
        }
    }
}
```

Detail error database hanya dicatat di log, tidak dikirim ke pengguna, supaya informasi internal tidak bocor. `src/app/error.rs` di aplikasi ini memakai pola yang sama.

## Test API tanpa menyalakan server

Router Axum bisa dipanggil langsung di test dengan `tower::ServiceExt::oneshot`:

```rust
use tower::ServiceExt;

#[tokio::test]
async fn produk_tidak_ada_404() {
    let request = axum::http::Request::get("/products/99")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = routes().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
```

Cara ini cepat dan tidak butuh port. Latihan modul 13 dan pelajaran ini dites dengan cara yang sama.

## Di Laravel ini seperti...

`.ok_or(StatusCode::NOT_FOUND)?` mirip `Produk::findOrFail($id)`. `impl IntoResponse for ApiError` mirip method `render()` di exception Laravel. Test dengan `oneshot` mirip `$this->getJson('/products/99')->assertNotFound()`.

## Coba sendiri

[Latihan: 404 untuk produk yang tidak ada](/exercises/m15_02_not_found)
