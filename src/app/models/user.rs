use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use sqlx::SqlitePool;

/// Tabel `users`: akun yang boleh masuk lewat halaman login.
pub struct User;

/// Hash cadangan untuk nama pengguna yang tidak ada, supaya waktu jawabnya sama
/// dengan password salah dan orang luar tidak bisa menebak nama pengguna yang terdaftar.
static UNKNOWN_USER_HASH: LazyLock<String> =
    LazyLock::new(|| hash("tidak dipakai").expect("hash password cadangan"));

impl User {
    /// Buat akun baru, atau ganti password kalau namanya sudah ada.
    /// Mengganti password juga mengeluarkan semua login lama akun itu.
    /// Hasilnya `true` kalau akunnya baru dibuat.
    pub async fn save(db: &SqlitePool, username: &str, password: &str) -> anyhow::Result<bool> {
        let password = password.to_string();
        let password_hash = tokio::task::spawn_blocking(move || hash(&password)).await??;

        let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(db)
            .await?;
        match existing {
            Some(id) => {
                sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
                    .bind(&password_hash)
                    .bind(id)
                    .execute(db)
                    .await?;
                sqlx::query("DELETE FROM sessions WHERE user_id = ?")
                    .bind(id)
                    .execute(db)
                    .await?;
                Ok(false)
            }
            None => {
                sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
                    .bind(username)
                    .bind(&password_hash)
                    .execute(db)
                    .await?;
                Ok(true)
            }
        }
    }

    /// Seperti `Auth::attempt` di Laravel: id pengguna kalau nama dan password cocok.
    pub async fn attempt(
        db: &SqlitePool,
        username: &str,
        password: &str,
    ) -> anyhow::Result<Option<i64>> {
        let row: Option<(i64, String)> =
            sqlx::query_as("SELECT id, password_hash FROM users WHERE username = ?")
                .bind(username)
                .fetch_optional(db)
                .await?;

        let (id, stored_hash) = match row {
            Some((id, stored_hash)) => (Some(id), stored_hash),
            None => (None, UNKNOWN_USER_HASH.clone()),
        };
        let password = password.to_string();
        // Argon2 sengaja lambat (puluhan milidetik), jadi dijalankan di luar thread async.
        let matches = tokio::task::spawn_blocking(move || verify(&password, &stored_hash)).await?;
        Ok(id.filter(|_| matches))
    }
}

fn hash(password: &str) -> anyhow::Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| anyhow::anyhow!("membuat hash password: {error}"))
}

fn verify(password: &str, stored_hash: &str) -> bool {
    PasswordHash::new(stored_hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn checks_password_and_changes_it() {
        let db = crate::app::models::test_database().await;
        assert!(User::save(&db, "dwika", "rahasia-lama").await.unwrap());

        let id = User::attempt(&db, "dwika", "rahasia-lama").await.unwrap();
        assert!(id.is_some());
        // Nama pengguna tidak membedakan huruf besar dan kecil.
        assert_eq!(
            User::attempt(&db, "DWIKA", "rahasia-lama").await.unwrap(),
            id
        );
        assert_eq!(User::attempt(&db, "dwika", "salah").await.unwrap(), None);
        assert_eq!(
            User::attempt(&db, "orang", "rahasia-lama").await.unwrap(),
            None
        );

        assert!(!User::save(&db, "dwika", "rahasia-baru").await.unwrap());
        assert_eq!(
            User::attempt(&db, "dwika", "rahasia-lama").await.unwrap(),
            None
        );
        assert_eq!(
            User::attempt(&db, "dwika", "rahasia-baru").await.unwrap(),
            id
        );
    }
}
