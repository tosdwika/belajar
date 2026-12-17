// # Model produk
//
// `Produk::create` dan `Produk::all` sudah jadi. Lengkapi dua method lagi:
//
// 1. `find`: ambil satu produk berdasarkan `id`. Pakai `sqlx::query_as`, `.bind(id)`, lalu `.fetch_optional(db)`. Hasilnya `None` kalau tidak ada.
// 2. `delete`: hapus produk berdasarkan `id`. Kembalikan `true` kalau ada baris yang terhapus. Petunjuk: hasil `execute` punya method `rows_affected()`.
//
// Tabel `products` (kolom `id`, `nama`, `harga`) sudah dibuat oleh test.

use sqlx::SqlitePool;

#[derive(Debug, PartialEq, sqlx::FromRow)]
struct Produk {
    id: i64,
    nama: String,
    harga: i64,
}

impl Produk {
    async fn create(db: &SqlitePool, nama: &str, harga: i64) -> sqlx::Result<i64> {
        let hasil = sqlx::query("INSERT INTO products (nama, harga) VALUES (?, ?)")
            .bind(nama)
            .bind(harga)
            .execute(db)
            .await?;
        Ok(hasil.last_insert_rowid())
    }

    async fn all(db: &SqlitePool) -> sqlx::Result<Vec<Produk>> {
        sqlx::query_as("SELECT id, nama, harga FROM products ORDER BY id")
            .fetch_all(db)
            .await
    }

    async fn find(db: &SqlitePool, id: i64) -> sqlx::Result<Option<Produk>> {
        todo!("SELECT ... WHERE id = ?")
    }

    async fn delete(db: &SqlitePool, id: i64) -> sqlx::Result<bool> {
        todo!("DELETE ... WHERE id = ?")
    }
}
