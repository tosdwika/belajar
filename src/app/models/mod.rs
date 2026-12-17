pub mod exercise;
pub mod exercise_progress;
pub mod lesson;
pub mod session;
pub mod user;

/// Database kosong di memori dengan semua migration, untuk test model.
#[cfg(test)]
pub async fn test_database() -> sqlx::SqlitePool {
    // Satu koneksi saja: setiap koneksi :memory: punya database sendiri.
    let db = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./database/migrations")
        .run(&db)
        .await
        .unwrap();
    db
}
