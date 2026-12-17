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
        sqlx::query_as("SELECT id, nama, harga FROM products WHERE id = ?")
            .bind(id)
            .fetch_optional(db)
            .await
    }

    async fn delete(db: &SqlitePool, id: i64) -> sqlx::Result<bool> {
        let hasil = sqlx::query("DELETE FROM products WHERE id = ?")
            .bind(id)
            .execute(db)
            .await?;
        Ok(hasil.rows_affected() > 0)
    }
}
