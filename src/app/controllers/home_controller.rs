use std::collections::HashSet;

use askama::Template;
use axum::extract::State;
use axum::response::Html;

use crate::app::error::AppError;
use crate::app::models::exercise_progress::ExerciseProgress;
use crate::app::models::lesson::{self, Lesson, Module};
use crate::app::state::AppState;

#[derive(Template)]
#[template(path = "home/index.html")]
struct IndexView<'a> {
    modules: &'a [Module],
    passed: &'a HashSet<String>,
    next_lesson: Option<&'a Lesson>,
    /// Mode public: progres tidak ditampilkan karena latihan tidak bisa dicek di server.
    public: bool,
}

pub async fn index(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let modules = Module::all().await?;
    let passed = ExerciseProgress::passed_ids(&state.db).await?;
    let view = IndexView {
        modules: &modules,
        passed: &passed,
        next_lesson: if state.public {
            None
        } else {
            lesson::next_unfinished(&modules, &passed)
        },
        public: state.public,
    };
    Ok(Html(view.render()?))
}
