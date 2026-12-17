use axum::extract::FromRef;
use sqlx::SqlitePool;

/// Data yang dibagikan ke semua controller.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    /// Mode public: hanya baca, tanpa cek jawaban dan tanpa progres.
    pub public: bool,
    /// Tambah tanda `Secure` di cookie login (alamat publiknya HTTPS).
    pub secure_cookie: bool,
}

/// Controller yang hanya butuh database cukup menulis `State<SqlitePool>`.
impl FromRef<AppState> for SqlitePool {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}
