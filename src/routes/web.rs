use axum::{
    Router,
    routing::{get, post},
};

use crate::app::controllers::{exercise_controller, home_controller, lesson_controller};
use crate::app::state::AppState;

pub fn routes(public: bool) -> Router<AppState> {
    let router = Router::new()
        .route("/", get(home_controller::index))
        .route("/lessons/{module}/{lesson}", get(lesson_controller::show))
        .route("/exercises/{id}", get(exercise_controller::show));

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
