use askama::Template;
use axum::Form;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};

use crate::app::error::AppError;
use crate::app::middleware::authenticate::{expired_cookie, session_cookie, session_token};
use crate::app::models::session::Session;
use crate::app::models::user::User;
use crate::app::requests::login_request::LoginRequest;
use crate::app::state::AppState;

#[derive(Template)]
#[template(path = "auth/login.html")]
struct LoginView {
    username: String,
    error: Option<String>,
}

/// GET /login. Yang sudah login langsung diarahkan ke beranda.
pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(token) = session_token(&headers)
        && Session::user_id(&state.db, &token).await?.is_some()
    {
        return Ok(Redirect::to("/").into_response());
    }
    render(StatusCode::OK, String::new(), None)
}

/// POST /login.
pub async fn store(
    State(state): State<AppState>,
    Form(request): Form<LoginRequest>,
) -> Result<Response, AppError> {
    if let Err(message) = request.validate() {
        return render(
            StatusCode::UNPROCESSABLE_ENTITY,
            request.username,
            Some(message),
        );
    }

    let username = request.username.trim();
    let Some(user_id) = User::attempt(&state.db, username, &request.password).await? else {
        tracing::warn!("login gagal untuk nama pengguna {username:?}");
        return render(
            StatusCode::UNAUTHORIZED,
            request.username,
            Some("Nama pengguna atau password salah.".into()),
        );
    };

    let token = Session::create(&state.db, user_id).await?;
    Ok((
        [(
            header::SET_COOKIE,
            session_cookie(&token, state.secure_cookie),
        )],
        Redirect::to("/"),
    )
        .into_response())
}

/// POST /logout.
pub async fn destroy(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(token) = session_token(&headers) {
        Session::delete(&state.db, &token).await?;
    }
    Ok((
        [(header::SET_COOKIE, expired_cookie(state.secure_cookie))],
        Redirect::to("/login"),
    )
        .into_response())
}

fn render(
    status: StatusCode,
    username: String,
    error: Option<String>,
) -> Result<Response, AppError> {
    let view = LoginView { username, error };
    Ok((status, Html(view.render()?)).into_response())
}
