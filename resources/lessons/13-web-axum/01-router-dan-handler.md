# Router dan handler

**Intinya:** router mencocokkan URL ke fungsi handler. Handler adalah fungsi `async` yang menerima request dan mengembalikan response. Ini sama persis dengan route dan controller di Laravel.

**Analogi:** router itu papan petunjuk di mal. "Toko sepatu: lantai 2". Setiap pengunjung (request) dibaca tujuannya, lalu diantar ke toko (handler) yang tepat.

```text
cargo add axum
cargo add tokio --features full
cargo add serde --features derive
```

```rust
use axum::extract::Path;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Produk {
    id: u32,
    nama: String,
}

// Handler = method controller
async fn index() -> &'static str {
    "daftar produk"
}

async fn show(Path(id): Path<u32>) -> Json<Produk> {
    Json(Produk { id, nama: format!("Produk {id}") })
}

// Route = routes/web.php
fn routes() -> Router {
    Router::new()
        .route("/products", get(index))
        .route("/products/{id}", get(show))
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, routes()).await.unwrap();
}
```

Buka `http://127.0.0.1:3000/products/7`, hasilnya JSON `{"id":7,"nama":"Produk 7"}`.

- `{id}` di URL adalah bagian yang berubah-ubah. Nilainya diambil dengan `Path(id): Path<u32>`.
- Kalau `id` bukan angka (misalnya `/products/abc`), Axum otomatis menolak dengan status 400.
- Handler boleh mengembalikan apa saja yang bisa jadi response: teks, `Json(...)`, `StatusCode`, atau `(StatusCode, Json(...))`.
- `get(...)`, `post(...)`, `put(...)`, `delete(...)` menentukan method HTTP-nya.

## Di Laravel ini seperti...

```php
Route::get('/products', [ProductController::class, 'index']);
Route::get('/products/{id}', [ProductController::class, 'show']);
```

Bedanya, di Axum handler tidak harus berada di class. Aplikasi Sinau tetap mengelompokkannya per file controller: lihat `src/routes/web.rs` dan `src/app/controllers/`.

## Coba sendiri

[Latihan: Daftarkan route detail produk](/exercises/m13_01_route)
