# Extractor, JSON, dan validasi

**Intinya:** *extractor* mengambil data dari request: `Path`, `Query`, `Json`, `Form`, `State`. Setelah itu, data dari luar wajib divalidasi sebelum dipakai.

**Analogi:** extractor itu petugas yang membuka paket kiriman dan memilah isinya. Validasi itu pemeriksa kualitas: barang cacat dikembalikan dengan catatan alasannya.

```rust
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Filter {
    cari: Option<String>, // ?cari=kopi, boleh tidak ada
}

#[derive(Deserialize)]
struct ProdukBaru {
    nama: String,
    harga: u32,
}

#[derive(Serialize)]
struct Produk {
    id: u32,
    nama: String,
    harga: u32,
}

#[derive(Clone)]
struct AppState {
    nama_toko: String,
}

async fn index(State(state): State<AppState>, Query(filter): Query<Filter>) -> String {
    format!("{}: mencari {:?}", state.nama_toko, filter.cari)
}

async fn store(Json(input): Json<ProdukBaru>) -> (StatusCode, Json<Produk>) {
    let produk = Produk { id: 1, nama: input.nama, harga: input.harga };
    (StatusCode::CREATED, Json(produk))
}

fn routes() -> Router {
    Router::new()
        .route("/products", get(index).post(store))
        .with_state(AppState { nama_toko: String::from("Toko Rust") })
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, routes()).await.unwrap();
}
```

- `Json<ProdukBaru>` membaca body JSON. Kalau kolomnya kurang atau tipenya salah, Axum langsung menolak dengan status 422, sebelum handler-mu jalan.
- `State` membagikan data bersama (misalnya pool database) ke semua handler, seperti service container di Laravel.
- `Form<T>` sama seperti `Json<T>`, tapi untuk form HTML biasa.

## Validasi di folder requests/

Axum hanya memastikan bentuk datanya benar. Aturan bisnis (nama tidak boleh kosong, harga harus lebih dari 0) tetap harus kamu tulis. Supaya controller tetap tipis, taruh aturannya di method `validate()` milik struct request:

```rust
impl ProdukBaru {
    fn validate(&self) -> Result<(), String> {
        if self.nama.trim().is_empty() {
            return Err(String::from("nama wajib diisi"));
        }
        Ok(())
    }
}
```

Aplikasi Sinau memakai pola yang sama di `src/app/requests/check_exercise_request.rs`.

## Di Laravel ini seperti...

| Laravel | Axum |
|---|---|
| `$request->query('cari')` | `Query<Filter>` |
| `$request->json()->all()` | `Json<T>` |
| Form Request `rules()` | method `validate()` di struct request |
| `response()->json($p, 201)` | `(StatusCode::CREATED, Json(p))` |

## Coba sendiri

[Latihan: Validasi produk baru](/exercises/m13_02_validasi)
