use axum::extract::{Request, State};
use axum::http::{HeaderMap, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use sqlx::SqlitePool;

use crate::app::error::AppError;
use crate::app::models::session::{LIFETIME_SECS, Session};

pub const COOKIE_NAME: &str = "sinau_session";

/// Seperti middleware `auth` di Laravel: tanpa login, semua halaman diarahkan ke /login.
/// Halaman login dan file CSS/font tetap terbuka supaya halaman login tampil rapi.
pub async fn handle(
    State(db): State<SqlitePool>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if is_open_path(request.uri().path()) {
        return Ok(next.run(request).await);
    }

    let logged_in = match session_token(request.headers()) {
        Some(token) => Session::user_id(&db, &token).await?.is_some(),
        None => false,
    };
    if logged_in {
        Ok(next.run(request).await)
    } else {
        Ok(Redirect::to("/login").into_response())
    }
}

fn is_open_path(path: &str) -> bool {
    let asset = path.starts_with("/css/") || path.starts_with("/fonts/");
    // Nama file aset tidak pernah memakai `..` atau `%`, jadi path seperti itu tetap harus login.
    let favicon = path == "/favicon.svg" || path == "/favicon.ico";
    path == "/login" || favicon || (asset && !path.contains("..") && !path.contains('%'))
}

pub fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(&format!("{COOKIE_NAME}=")))
        .filter(|token| !token.is_empty())
        .map(str::to_string)
}

/// HttpOnly: tidak bisa dibaca JavaScript. SameSite=Lax: tidak ikut terkirim dari form situs lain.
pub fn session_cookie(token: &str, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={LIFETIME_SECS}{secure}"
    )
}

pub fn expired_cookie(secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("{COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn reads_token_among_other_cookies() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("tema=terang; sinau_session=abc123; lain=1"),
        );
        assert_eq!(session_token(&headers).as_deref(), Some("abc123"));

        headers.insert(header::COOKIE, HeaderValue::from_static("sinau_session="));
        assert_eq!(session_token(&headers), None);
    }

    #[test]
    fn only_login_page_and_assets_are_open() {
        assert!(is_open_path("/login"));
        assert!(is_open_path("/css/app.css"));
        assert!(is_open_path("/favicon.svg"));
        assert!(!is_open_path("/favicon.svg/../exercises"));
        assert!(!is_open_path("/"));
        assert!(!is_open_path("/exercises/m00_01_sapaan/check"));
        assert!(!is_open_path("/login/../exercises"));
        assert!(!is_open_path("/css/../exercises/m00_01_sapaan"));
        assert!(!is_open_path("/css/%2e%2e/exercises"));
    }
}
