use std::collections::HashSet;

use sqlx::SqlitePool;

/// Tabel `exercise_progress`: latihan yang sudah pernah lulus.
pub struct ExerciseProgress;

impl ExerciseProgress {
    /// Lulus lagi tidak mengubah apa-apa; waktu kelulusan pertama tetap disimpan.
    pub async fn mark_passed(db: &SqlitePool, exercise_id: &str) -> sqlx::Result<()> {
        sqlx::query("INSERT OR IGNORE INTO exercise_progress (exercise_id) VALUES (?)")
            .bind(exercise_id)
            .execute(db)
            .await?;
        Ok(())
    }

    pub async fn passed_ids(db: &SqlitePool) -> sqlx::Result<HashSet<String>> {
        let ids: Vec<String> = sqlx::query_scalar("SELECT exercise_id FROM exercise_progress")
            .fetch_all(db)
            .await?;
        Ok(ids.into_iter().collect())
    }

    pub async fn has_passed(db: &SqlitePool, exercise_id: &str) -> sqlx::Result<bool> {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM exercise_progress WHERE exercise_id = ?)")
            .bind(exercise_id)
            .fetch_one(db)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn marks_each_exercise_once() {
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

        assert!(!ExerciseProgress::has_passed(&db, "m00_01").await.unwrap());

        ExerciseProgress::mark_passed(&db, "m00_01").await.unwrap();
        ExerciseProgress::mark_passed(&db, "m00_01").await.unwrap();
        ExerciseProgress::mark_passed(&db, "m00_02").await.unwrap();

        assert!(ExerciseProgress::has_passed(&db, "m00_01").await.unwrap());
        let ids = ExerciseProgress::passed_ids(&db).await.unwrap();
        assert_eq!(ids.len(), 2);
        assert!(ids.contains("m00_02"));
    }
}
