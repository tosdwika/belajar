mod app;
mod config;
mod routes;

use anyhow::Context;
use std::sync::Arc;

use app::middleware::verify_same_origin::AllowedOrigins;
use app::state::AppState;
use axum::handler::HandlerWithoutStateExt;
use axum::http::{HeaderValue, header};
use config::app::AppConfig;
use sqlx::SqlitePool;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // File .env boleh tidak ada (pakai nilai bawaan), tapi kalau ada dan isinya rusak, berhenti.
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err(error.into());
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config = AppConfig::from_env()?;

    let db = SqlitePool::connect(&config.database_url)
        .await
        .with_context(|| format!("membuka database {}", config.database_url))?;
    // Migration jalan otomatis saat start (di Laravel: `php artisan migrate`).
    sqlx::migrate!("./database/migrations").run(&db).await?;

    // Ada argumen = perintah terminal (seperti `php artisan`), bukan menjalankan server.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        return app::console::run(&db, &args).await;
    }

    config::app::LOGIN_ENABLED
        .set(config.login)
        .expect("LOGIN_ENABLED hanya diisi sekali");
    let state = AppState {
        db: db.clone(),
        public: config.public,
        secure_cookie: config.secure_cookie(),
    };
    let mut app = routes::web::routes(config.public, config.login)
        .with_state(state)
        // URL yang tidak ada di routes dicari sebagai file di public/ (seperti Laravel).
        // Path relatif: jalankan `cargo run` dari folder proyek.
        .fallback_service(
            ServeDir::new("public").not_found_service(app::error::not_found.into_service()),
        )
        // Halaman, CSS, dan font boleh disimpan browser/Cloudflare, tapi wajib dicek ulang
        // (dijawab 304 kalau tidak berubah), supaya tampilan baru langsung terlihat setelah deploy.
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ));
    // Dipasang sebelum pemeriksaan Host/Origin, jadi berjalan sesudahnya (layer terakhir = paling luar).
    if config.login {
        app = app.layer(axum::middleware::from_fn_with_state(
            db,
            app::middleware::authenticate::handle,
        ));
    }
    // Mode public dibuka lewat domain (nginx) dan tidak punya route POST, jadi pemeriksaan
    // Host/Origin khusus localhost hanya dipakai di mode local.
    if !config.public {
        let allowed = AllowedOrigins::new(config.port, config.url.as_deref());
        app = app.layer(axum::middleware::from_fn_with_state(
            Arc::new(allowed),
            app::middleware::verify_same_origin::handle,
        ));
    }

    let listener = tokio::net::TcpListener::bind(config.addr()).await?;
    tracing::info!(
        "listening on http://{} (mode {}, login {})",
        config.addr(),
        if config.public { "public" } else { "local" },
        if config.login { "wajib" } else { "mati" }
    );
    axum::serve(listener, app).await?;

    Ok(())
}
