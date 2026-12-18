use axum::{
    Router,
    routing::{get, post},
};

use crate::app::controllers::{
    auth_controller, course_controller, exercise_controller, home_controller, lesson_controller,
};
use crate::app::state::AppState;
use tower_http::services::ServeFile;

pub fn routes(public: bool, login: bool) -> Router<AppState> {
    let mut router = Router::new()
        .route("/", get(home_controller::index))
        .route("/exercises/{id}", get(exercise_controller::show))
        .route(
            "/lessons/{module}/{lesson}",
            get(lesson_controller::redirect_old_url),
        )
        // File di akar public/ harus didaftarkan di sini, karena /{course} menangkap semua alamat satu bagian.
        .route_service("/favicon.svg", ServeFile::new("public/favicon.svg"))
        .route_service("/favicon.ico", ServeFile::new("public/favicon.ico"))
        // Materi memakai URL pendek: /rust, /sql/01-select/01-select-kolom.
        .route("/{course}", get(course_controller::show))
        .route("/{course}/{module}/{lesson}", get(lesson_controller::show));

    if login {
        router = router
            .route(
                "/login",
                get(auth_controller::create).post(auth_controller::store),
            )
            .route("/logout", post(auth_controller::destroy));
    }

    // Mode public tidak menjalankan kode, jadi route cek dan reset tidak didaftarkan sama sekali.
    if public {
        return router;
    }

    router
        // GET ke URL form (refresh dari address bar, buka ulang tab) dikembalikan ke halaman latihan.
        .route(
            "/exercises/{id}/check",
            post(exercise_controller::check).get(exercise_controller::back_to_show),
        )
        .route(
            "/exercises/{id}/reset",
            post(exercise_controller::reset).get(exercise_controller::back_to_show),
        )
}
