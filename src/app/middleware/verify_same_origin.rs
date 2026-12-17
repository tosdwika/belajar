use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Pengganti CSRF token Laravel. App ini menjalankan kode dari form, jadi:
/// - Host harus 127.0.0.1/localhost atau domain di APP_URL (menolak DNS rebinding dari domain lain).
/// - Request POST harus datang dari halaman app ini sendiri (header Origin),
///   supaya situs lain yang kamu buka tidak bisa mengirim kode ke server ini.
pub async fn handle(
    State(allowed): State<Arc<AllowedOrigins>>,
    request: Request,
    next: Next,
) -> Response {
    // Dihitung di blok sendiri: pinjaman ke `request` tidak boleh terbawa melewati `.await`.
    let ok = {
        let header_value = |name| {
            request
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
        };
        allowed.is_allowed(
            request.method(),
            header_value(header::HOST),
            header_value(header::ORIGIN),
        )
    };

    if ok {
        next.run(request).await
    } else {
        (
            StatusCode::FORBIDDEN,
            "Permintaan ditolak: hanya boleh dari halaman aplikasi Sinau sendiri.",
        )
            .into_response()
    }
}

/// Daftar Host dan Origin yang boleh, disusun sekali saat start.
pub struct AllowedOrigins {
    hosts: Vec<String>,
    origins: Vec<String>,
}

impl AllowedOrigins {
    /// `app_url` contohnya `https://belajar.dwika.tech` (tanpa garis miring di akhir).
    pub fn new(port: u16, app_url: Option<&str>) -> Self {
        // Di port 80 browser mengirim Host tanpa nomor port.
        let mut hosts: Vec<String> = ["127.0.0.1", "localhost"]
            .iter()
            .map(|name| {
                if port == 80 {
                    name.to_string()
                } else {
                    format!("{name}:{port}")
                }
            })
            .collect();
        let mut origins: Vec<String> = hosts.iter().map(|host| format!("http://{host}")).collect();

        if let Some(url) = app_url {
            if let Some((_, host)) = url.split_once("://") {
                hosts.push(host.to_string());
            }
            origins.push(url.to_string());
        }

        Self { hosts, origins }
    }

    fn is_allowed(&self, method: &Method, host: Option<&str>, origin: Option<&str>) -> bool {
        let host_ok = host.is_some_and(|host| self.hosts.iter().any(|allowed| allowed == host));
        let is_read_only = matches!(*method, Method::GET | Method::HEAD);
        let origin_ok = is_read_only
            || origin.is_some_and(|origin| self.origins.iter().any(|allowed| allowed == origin));

        host_ok && origin_ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_allowed(method: &Method, host: Option<&str>, origin: Option<&str>, port: u16) -> bool {
        AllowedOrigins::new(port, None).is_allowed(method, host, origin)
    }

    #[test]
    fn get_needs_local_host_only() {
        assert!(is_allowed(&Method::GET, Some("127.0.0.1:8000"), None, 8000));
        assert!(is_allowed(&Method::GET, Some("localhost:8000"), None, 8000));
        assert!(!is_allowed(
            &Method::GET,
            Some("evil.test:8000"),
            None,
            8000
        ));
        assert!(!is_allowed(&Method::GET, None, None, 8000));
    }

    #[test]
    fn post_needs_same_origin() {
        let host = Some("127.0.0.1:8000");
        assert!(is_allowed(
            &Method::POST,
            host,
            Some("http://127.0.0.1:8000"),
            8000
        ));
        assert!(is_allowed(
            &Method::POST,
            host,
            Some("http://localhost:8000"),
            8000
        ));
        assert!(!is_allowed(&Method::POST, host, None, 8000));
        assert!(!is_allowed(
            &Method::POST,
            host,
            Some("https://evil.test"),
            8000
        ));
        assert!(!is_allowed(
            &Method::POST,
            host,
            Some("http://127.0.0.1:9000"),
            8000
        ));
        assert!(!is_allowed(&Method::POST, host, Some("null"), 8000));
    }

    #[test]
    fn port_80_has_no_port_in_host() {
        assert!(is_allowed(
            &Method::POST,
            Some("localhost"),
            Some("http://localhost"),
            80
        ));
        assert!(!is_allowed(&Method::GET, Some("localhost:80"), None, 80));
    }

    #[test]
    fn app_url_allows_its_domain() {
        let allowed = AllowedOrigins::new(8000, Some("https://belajar.dwika.tech"));
        let host = Some("belajar.dwika.tech");
        assert!(allowed.is_allowed(&Method::POST, host, Some("https://belajar.dwika.tech")));
        assert!(!allowed.is_allowed(&Method::POST, host, Some("http://belajar.dwika.tech")));
        assert!(!allowed.is_allowed(&Method::POST, host, Some("https://evil.test")));
        assert!(!allowed.is_allowed(&Method::GET, Some("evil.test"), None));
        assert!(allowed.is_allowed(&Method::GET, Some("127.0.0.1:8000"), None));
    }
}
