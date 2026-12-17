use askama::Template;
use axum::Form;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use sqlx::SqlitePool;

use crate::app::error::{self, AppError};
use crate::app::models::exercise::Exercise;
use crate::app::models::exercise_progress::ExerciseProgress;
use crate::app::models::lesson::{self, Course};
use crate::app::requests::check_exercise_request::CheckExerciseRequest;
use crate::app::services::exercise_runner::{self, RunResult};
use crate::app::state::AppState;

#[derive(Template)]
#[template(path = "exercises/show.html")]
struct ShowView {
    exercise: Exercise,
    code: String,
    result: Option<RunResult>,
    error: Option<String>,
    /// Sudah pernah lulus sebelumnya (tersimpan di database).
    passed_before: bool,
    /// Materi dan pelajaran asal latihan ini, kalau latihannya ditautkan dari sebuah pelajaran.
    location: Option<Location>,
    /// Mode public: kode awal ditampilkan tanpa form cek jawaban.
    public: bool,
}

pub async fn show(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    let Some(exercise) = Exercise::find(&id).await? else {
        return Ok(error::not_found().await);
    };
    let code = exercise.code().await?;
    let passed_before = ExerciseProgress::has_passed(&state.db, &exercise.id).await?;

    render(
        StatusCode::OK,
        ShowView {
            exercise,
            code,
            result: None,
            error: None,
            passed_before,
            location: location(&id).await?,
            public: state.public,
        },
    )
}

pub async fn check(
    State(db): State<SqlitePool>,
    Path(id): Path<String>,
    Form(request): Form<CheckExerciseRequest>,
) -> Result<Response, AppError> {
    let Some(exercise) = Exercise::find(&id).await? else {
        return Ok(error::not_found().await);
    };

    let passed_before = ExerciseProgress::has_passed(&db, &exercise.id).await?;

    if let Err(message) = request.validate() {
        return render(
            StatusCode::UNPROCESSABLE_ENTITY,
            ShowView {
                exercise,
                code: request.code,
                result: None,
                error: Some(message),
                passed_before,
                location: location(&id).await?,
                public: false,
            },
        );
    }

    let result = exercise_runner::run(&exercise, &request.code).await?;
    if result.passed() {
        ExerciseProgress::mark_passed(&db, &exercise.id).await?;
    }

    render(
        StatusCode::OK,
        ShowView {
            exercise,
            code: request.code,
            result: Some(result),
            error: None,
            passed_before,
            location: location(&id).await?,
            public: false,
        },
    )
}

pub async fn reset(Path(id): Path<String>) -> Result<Response, AppError> {
    let Some(exercise) = Exercise::find(&id).await? else {
        return Ok(error::not_found().await);
    };
    exercise_runner::reset(&exercise).await?;
    Ok(Redirect::to(&exercise.url()).into_response())
}

pub async fn back_to_show(Path(id): Path<String>) -> Result<Response, AppError> {
    let Some(exercise) = Exercise::find(&id).await? else {
        return Ok(error::not_found().await);
    };
    Ok(Redirect::to(&exercise.url()).into_response())
}

struct Location {
    course_title: String,
    course_url: String,
    lesson_title: String,
    lesson_url: String,
}

async fn location(exercise_id: &str) -> anyhow::Result<Option<Location>> {
    let courses = Course::all().await?;
    Ok(
        lesson::find_exercise(&courses, exercise_id).map(|(course, lesson)| Location {
            course_title: course.title.clone(),
            course_url: course.url(),
            lesson_title: lesson.title.clone(),
            lesson_url: lesson.url(),
        }),
    )
}

fn render(status: StatusCode, view: ShowView) -> Result<Response, AppError> {
    Ok((status, Html(view.render()?)).into_response())
}
