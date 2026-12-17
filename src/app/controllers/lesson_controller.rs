use askama::Template;
use axum::extract::Path;
use axum::response::{Html, IntoResponse, Response};

use crate::app::error::{self, AppError};
use crate::app::models::lesson::{self, Lesson, Module};

#[derive(Template)]
#[template(path = "lessons/show.html")]
struct ShowView<'a> {
    module: &'a Module,
    lesson: &'a Lesson,
    previous: Option<&'a Lesson>,
    next: Option<&'a Lesson>,
}

pub async fn show(
    Path((module_slug, lesson_slug)): Path<(String, String)>,
) -> Result<Response, AppError> {
    let modules = Module::all().await?;
    let lessons = lesson::in_order(&modules);

    // Slug dicocokkan ke daftar yang ada, tidak pernah dipakai sebagai path file.
    let Some(index) = lessons
        .iter()
        .position(|(module, lesson)| module.slug == module_slug && lesson.slug == lesson_slug)
    else {
        return Ok(error::not_found().await);
    };

    let (module, lesson) = lessons[index];
    let view = ShowView {
        module,
        lesson,
        previous: index.checked_sub(1).map(|i| lessons[i].1),
        next: lessons.get(index + 1).map(|(_, next)| *next),
    };

    Ok(Html(view.render()?).into_response())
}
