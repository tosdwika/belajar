use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

/// Error dari controller mana pun: detailnya ke log terminal, pengguna melihat halaman 500.
pub struct AppError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("{:#}", self.0);
        render_error_page(StatusCode::INTERNAL_SERVER_ERROR, ServerErrorView.render())
    }
}

pub async fn not_found() -> Response {
    render_error_page(StatusCode::NOT_FOUND, NotFoundView.render())
}

#[derive(Template)]
#[template(path = "errors/404.html")]
struct NotFoundView;

#[derive(Template)]
#[template(path = "errors/500.html")]
struct ServerErrorView;

fn render_error_page(status: StatusCode, page: askama::Result<String>) -> Response {
    match page {
        Ok(html) => (status, Html(html)).into_response(),
        // Halaman error sendiri gagal dirender: kirim teks polos supaya tidak berputar-putar.
        Err(error) => {
            tracing::error!("gagal merender halaman error: {error}");
            (status, status.to_string()).into_response()
        }
    }
}
