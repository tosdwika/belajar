# Query dan model

**Intinya:** SQLx menjalankan SQL yang kamu tulis sendiri, lalu memetakan hasilnya ke struct. Struct dan fungsi query-nya dikumpulkan di folder `models/`.

**Analogi:** kamu menulis surat permintaan arsip (SQL) ke petugas. Petugas mengembalikan berkas yang sudah dimasukkan ke map berlabel (struct).

```rust
use sqlx::SqlitePool;

#[derive(Debug, sqlx::FromRow)]
struct Produk {
    id: i64,
    nama: String,
    harga: i64,
}

impl Produk {
    async fn create(db: &SqlitePool, nama: &str, harga: i64) -> sqlx::Result<i64> {
        let hasil = sqlx::query("INSERT INTO products (nama, harga) VALUES (?, ?)")
            .bind(nama)  // mengisi ? pertama
            .bind(harga) // mengisi ? kedua
            .execute(db)
            .await?;
        Ok(hasil.last_insert_rowid())
    }

    async fn all(db: &SqlitePool) -> sqlx::Result<Vec<Produk>> {
        sqlx::query_as("SELECT id, nama, harga FROM products ORDER BY id")
            .fetch_all(db)
            .await
    }
}
```

- `#[derive(sqlx::FromRow)]`: kolom hasil SELECT dipetakan ke field dengan nama yang sama.
- `.bind(...)` mengisi tanda `?` satu per satu. **Jangan pernah** menyusun SQL dengan `format!` dari input pengguna, karena itu membuka celah SQL injection. `bind` sudah aman.
- Cara mengambil hasil:
  - `fetch_all`: semua baris → `Vec<T>`
  - `fetch_one`: tepat satu baris, error kalau tidak ada
  - `fetch_optional`: nol atau satu baris → `Option<T>`
  - `execute`: tanpa hasil baris (INSERT/UPDATE/DELETE), ada `rows_affected()`

## query! yang dicek saat compile

SQLx juga punya macro `sqlx::query!("SELECT ... WHERE id = ?", id)`. Macro ini **menghubungi database saat compile** untuk mengecek nama tabel, nama kolom, dan tipenya. Salah ketik nama kolom langsung jadi error compile.

Syaratnya: `DATABASE_URL` harus bisa diakses saat `cargo build`. Untuk CI tanpa database, jalankan `cargo sqlx prepare` supaya hasil pengecekannya disimpan di folder `.sqlx/` (mode offline).

## Transaksi

Kalau beberapa query harus berhasil semua atau batal semua:

```rust
let mut tx = db.begin().await?;
sqlx::query("UPDATE products SET stok = stok - ? WHERE id = ?")
    .bind(jumlah)
    .bind(id)
    .execute(&mut *tx)
    .await?;
sqlx::query("INSERT INTO orders (product_id, jumlah) VALUES (?, ?)")
    .bind(id)
    .bind(jumlah)
    .execute(&mut *tx)
    .await?;
tx.commit().await?; // tanpa commit, semua perubahan dibatalkan
```

## Di Laravel ini seperti...

| Laravel | SQLx |
|---|---|
| `DB::select('... where id = ?', [$id])` | `sqlx::query_as("... WHERE id = ?").bind(id)` |
| `Produk::find($id)` | `fetch_optional` |
| `Produk::all()` | `fetch_all` |
| `DB::transaction(fn () => ...)` | `db.begin()` lalu `tx.commit()` |

SQLx bukan ORM. Kalau butuh yang mirip Eloquent, ada SeaORM atau Diesel, tapi banyak tim Rust memilih SQL langsung seperti ini.

## Coba sendiri

[Latihan: Model produk](/exercises/m14_01_model_produk)
