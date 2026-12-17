use std::collections::HashSet;

use askama::Template;
use axum::extract::{Path, State};
use axum::response::{Html, IntoResponse, Response};

use crate::app::error::{self, AppError};
use crate::app::models::exercise_progress::ExerciseProgress;
use crate::app::models::lesson::{self, Course, Lesson};
use crate::app::state::AppState;

#[derive(Template)]
#[template(path = "courses/show.html")]
struct ShowView<'a> {
    course: &'a Course,
    passed: &'a HashSet<String>,
    next_lesson: Option<&'a Lesson>,
    /// Mode public: progres tidak ditampilkan karena latihan tidak bisa dicek di server.
    public: bool,
}

/// Daftar modul dan pelajaran satu materi.
pub async fn show(
    State(state): State<AppState>,
    Path(course_slug): Path<String>,
) -> Result<Response, AppError> {
    let Some(course) = Course::find(&course_slug).await? else {
        return Ok(error::not_found().await);
    };
    let passed = ExerciseProgress::passed_ids(&state.db).await?;
    let view = ShowView {
        course: &course,
        passed: &passed,
        next_lesson: if state.public {
            None
        } else {
            lesson::next_unfinished(&course.modules, &passed)
        },
        public: state.public,
    };
    Ok(Html(view.render()?).into_response())
}
