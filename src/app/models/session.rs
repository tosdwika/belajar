use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

/// Lama login bertahan sebelum harus masuk lagi: 30 hari.
pub const LIFETIME_SECS: i64 = 30 * 24 * 60 * 60;

/// Tabel `sessions`: login yang masih aktif. Browser memegang token acak,
/// database hanya menyimpan hash-nya.
pub struct Session;

impl Session {
    /// Buat login baru dan kembalikan tokennya untuk disimpan di cookie.
    /// Login yang sudah kedaluwarsa ikut dibersihkan di sini.
    pub async fn create(db: &SqlitePool, user_id: i64) -> anyhow::Result<String> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|error| anyhow::anyhow!("membuat token: {error}"))?;
        let token = to_hex(&bytes);

        sqlx::query("DELETE FROM sessions WHERE expires_at <= unixepoch()")
            .execute(db)
            .await?;
        sqlx::query(
            "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, unixepoch() + ?)",
        )
        .bind(hash(&token))
        .bind(user_id)
        .bind(LIFETIME_SECS)
        .execute(db)
        .await?;
        Ok(token)
    }

    /// Id pengguna pemilik token, kalau loginnya masih berlaku.
    pub async fn user_id(db: &SqlitePool, token: &str) -> sqlx::Result<Option<i64>> {
        sqlx::query_scalar(
            "SELECT user_id FROM sessions WHERE token_hash = ? AND expires_at > unixepoch()",
        )
        .bind(hash(token))
        .fetch_optional(db)
        .await
    }

    pub async fn delete(db: &SqlitePool, token: &str) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(hash(token))
            .execute(db)
            .await?;
        Ok(())
    }
}

fn hash(token: &str) -> String {
    to_hex(&Sha256::digest(token.as_bytes()))
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::models::user::User;

    #[tokio::test]
    async fn token_works_until_logout_or_password_change() {
        let db = crate::app::models::test_database().await;
        User::save(&db, "dwika", "rahasia-lama").await.unwrap();
        let id = User::attempt(&db, "dwika", "rahasia-lama")
            .await
            .unwrap()
            .unwrap();

        let token = Session::create(&db, id).await.unwrap();
        assert_eq!(token.len(), 64);
        assert_eq!(Session::user_id(&db, &token).await.unwrap(), Some(id));
        assert_eq!(Session::user_id(&db, "token-palsu").await.unwrap(), None);

        Session::delete(&db, &token).await.unwrap();
        assert_eq!(Session::user_id(&db, &token).await.unwrap(), None);

        let token = Session::create(&db, id).await.unwrap();
        User::save(&db, "dwika", "rahasia-baru").await.unwrap();
        assert_eq!(Session::user_id(&db, &token).await.unwrap(), None);
    }

    #[tokio::test]
    async fn expired_token_is_rejected() {
        let db = crate::app::models::test_database().await;
        User::save(&db, "dwika", "rahasia").await.unwrap();
        let token = Session::create(&db, 1).await.unwrap();
        sqlx::query("UPDATE sessions SET expires_at = unixepoch() - 1")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(Session::user_id(&db, &token).await.unwrap(), None);
    }
}
