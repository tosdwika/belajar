use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::OnceLock;

use anyhow::Context;

/// Seperti database/database.sqlite di Laravel. `mode=rwc`: file dibuat otomatis kalau belum ada.
const DEFAULT_DATABASE_URL: &str = "sqlite://database/database.sqlite?mode=rwc";

/// Materi yang sedang dipelajari, tampil di header dan judul tab.
/// Satu materi dulu; kalau nanti ada materi lain, pindahkan nama ini ke data per materi.
pub const COURSE_NAME: &str = "Rust";

/// Diisi sekali saat start dari `APP_LOGIN`, supaya layout bisa menampilkan tombol Keluar.
pub static LOGIN_ENABLED: OnceLock<bool> = OnceLock::new();

pub fn login_enabled() -> bool {
    LOGIN_ENABLED.get().copied().unwrap_or(false)
}

pub struct AppConfig {
    pub port: u16,
    /// Alamat yang didengar server. Bawaan 127.0.0.1: app menjalankan kode latihan,
    /// jadi jangan dibuka ke jaringan. 0.0.0.0 hanya untuk di dalam Docker, dengan port
    /// container yang dibuka ke 127.0.0.1 server saja.
    pub host: IpAddr,
    /// Alamat publik lewat nginx, misalnya https://belajar.dwika.tech. Ikut diizinkan
    /// oleh pemeriksaan Host/Origin. Kosong = hanya bisa dibuka dari 127.0.0.1/localhost.
    pub url: Option<String>,
    pub database_url: String,
    /// `APP_MODE=public`: versi online, hanya baca. Cek jawaban dimatikan karena
    /// app ini menjalankan kode apa pun yang dikirim, dan progres hanya untuk satu orang.
    pub public: bool,
    /// `APP_LOGIN=true`: semua halaman harus login dulu. Wajib kalau APP_HOST bukan 127.0.0.1,
    /// karena siapa pun yang bisa membuka app ini bisa menjalankan kode di server.
    pub login: bool,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let port = match std::env::var("APP_PORT") {
            Ok(value) => value.parse().with_context(|| {
                format!("APP_PORT harus angka 1-65535, isinya sekarang: {value}")
            })?,
            Err(_) => 8000,
        };
        let host = match std::env::var("APP_HOST") {
            Ok(value) => value
                .parse()
                .with_context(|| format!("APP_HOST harus alamat IP, isinya sekarang: {value}"))?,
            Err(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        let url = match std::env::var("APP_URL") {
            Ok(value) if value.is_empty() => None,
            Ok(value) if value.starts_with("http://") || value.starts_with("https://") => {
                Some(value.trim_end_matches('/').to_string())
            }
            Ok(value) => {
                anyhow::bail!(
                    "APP_URL harus diawali http:// atau https://, isinya sekarang: {value}"
                )
            }
            Err(_) => None,
        };
        let database_url =
            std::env::var("DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.into());

        let public = match std::env::var("APP_MODE").as_deref() {
            Ok("public") => true,
            Ok("local") | Err(_) => false,
            Ok(other) => {
                anyhow::bail!("APP_MODE harus local atau public, isinya sekarang: {other}")
            }
        };

        let login = match std::env::var("APP_LOGIN").as_deref() {
            Ok("true") => true,
            Ok("false") | Ok("") | Err(_) => false,
            Ok(other) => {
                anyhow::bail!("APP_LOGIN harus true atau false, isinya sekarang: {other}")
            }
        };
        if public && login {
            anyhow::bail!("APP_LOGIN=true tidak dipakai di APP_MODE=public. Pilih salah satu.");
        }
        if !public && !login && !host.is_loopback() {
            anyhow::bail!(
                "APP_HOST={host} membuka app ke jaringan, padahal app ini menjalankan kode. \
                 Pasang APP_LOGIN=true, atau pakai APP_HOST=127.0.0.1."
            );
        }

        Ok(Self {
            port,
            host,
            url,
            database_url,
            public,
            login,
        })
    }

    /// Cookie login hanya dikirim lewat HTTPS kalau alamat publiknya HTTPS.
    pub fn secure_cookie(&self) -> bool {
        self.url
            .as_deref()
            .is_some_and(|url| url.starts_with("https://"))
    }

    pub fn addr(&self) -> SocketAddr {
        SocketAddr::from((self.host, self.port))
    }
}
