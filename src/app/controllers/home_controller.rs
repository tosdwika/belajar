use std::collections::HashSet;

use askama::Template;
use axum::extract::State;
use axum::response::Html;

use crate::app::error::AppError;
use crate::app::models::exercise_progress::ExerciseProgress;
use crate::app::models::lesson::Course;
use crate::app::state::AppState;

#[derive(Template)]
#[template(path = "home/index.html")]
struct IndexView<'a> {
    courses: &'a [Course],
    passed: &'a HashSet<String>,
    /// Mode public: progres tidak ditampilkan karena latihan tidak bisa dicek di server.
    public: bool,
}

/// Halaman depan: daftar materi (Rust, SQL, ...).
pub async fn index(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let courses = Course::all().await?;
    let passed = ExerciseProgress::passed_ids(&state.db).await?;
    let view = IndexView {
        courses: &courses,
        passed: &passed,
        public: state.public,
    };
    Ok(Html(view.render()?))
}
