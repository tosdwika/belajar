use askama::Template;
use axum::extract::Path;
use axum::response::{Html, IntoResponse, Redirect, Response};

use crate::app::error::{self, AppError};
use crate::app::models::lesson::{self, Course, Lesson, Module};

#[derive(Template)]
#[template(path = "lessons/show.html")]
struct ShowView<'a> {
    course: &'a Course,
    module: &'a Module,
    lesson: &'a Lesson,
    previous: Option<&'a Lesson>,
    next: Option<&'a Lesson>,
}

pub async fn show(
    Path((course_slug, module_slug, lesson_slug)): Path<(String, String, String)>,
) -> Result<Response, AppError> {
    // Slug dicocokkan ke daftar yang ada, tidak pernah dipakai sebagai path file.
    let Some(course) = Course::find(&course_slug).await? else {
        return Ok(error::not_found().await);
    };
    let lessons = lesson::in_order(&course.modules);
    let Some(index) = lessons
        .iter()
        .position(|(module, lesson)| module.slug == module_slug && lesson.slug == lesson_slug)
    else {
        return Ok(error::not_found().await);
    };

    let (module, lesson) = lessons[index];
    let view = ShowView {
        course: &course,
        module,
        lesson,
        previous: index.checked_sub(1).map(|i| lessons[i].1),
        next: lessons.get(index + 1).map(|(_, next)| *next),
    };

    Ok(Html(view.render()?).into_response())
}

/// Alamat lama sebelum ada materi SQL (/lessons/...) selalu milik materi Rust.
pub async fn redirect_old_url(
    Path((module_slug, lesson_slug)): Path<(String, String)>,
) -> Redirect {
    Redirect::permanent(&format!("/rust/{module_slug}/{lesson_slug}"))
}
