use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::Context;

use crate::app::support::files::{file_stem, has_extension, sorted_entries};
use crate::app::support::markdown;

/// Struktur folder:
/// resources/lessons/<materi>/README.md                    judul (# ...) + deskripsi materi
/// resources/lessons/<materi>/<nn-modul>/README.md         judul (# ...) + deskripsi modul
/// resources/lessons/<materi>/<nn-modul>/<nn-pelajaran>.md
/// Urutan mengikuti nama file, jadi pakai awalan angka dua digit (00, 01, ...).
const LESSONS_DIR: &str = "resources/lessons";
const README: &str = "README.md";

/// Satu materi, misalnya Rust atau SQL. Slug-nya nama folder dan dipakai di URL (`/rust`).
pub struct Course {
    pub slug: String,
    pub title: String,
    description: String,
    pub modules: Vec<Module>,
}

pub struct Module {
    pub slug: String,
    pub title: String,
    description: String,
    pub lessons: Vec<Lesson>,
}

pub struct Lesson {
    pub course_slug: String,
    pub module_slug: String,
    pub slug: String,
    pub title: String,
    body: String,
    exercise_ids: Vec<String>,
}

impl Course {
    /// Dibaca ulang dari disk setiap request, jadi edit file pelajaran langsung terlihat tanpa restart.
    pub async fn all() -> anyhow::Result<Vec<Course>> {
        let mut courses = Vec::new();
        for dir in subdirs(Path::new(LESSONS_DIR)).await? {
            let slug = file_stem(&dir);
            let readme = read_readme(&dir).await?;
            let (title, description) = markdown::split_title(&readme);
            courses.push(Course {
                title: title.unwrap_or(&slug).to_string(),
                description: description.to_string(),
                modules: Module::all_in(&dir, &slug).await?,
                slug,
            });
        }
        Ok(courses)
    }

    /// Slug dicocokkan ke daftar yang ada, tidak pernah dipakai sebagai path file.
    pub async fn find(slug: &str) -> anyhow::Result<Option<Course>> {
        Ok(Self::all()
            .await?
            .into_iter()
            .find(|course| course.slug == slug))
    }

    pub fn url(&self) -> String {
        format!("/{}", self.slug)
    }

    pub fn description_html(&self) -> String {
        markdown::to_html(&self.description)
    }

    pub fn exercise_count(&self) -> usize {
        self.modules.iter().map(Module::exercise_count).sum()
    }

    pub fn passed_count(&self, passed: &HashSet<String>) -> usize {
        self.modules
            .iter()
            .map(|module| module.passed_count(passed))
            .sum()
    }
}

/// Materi dan pelajaran yang menautkan latihan ini: untuk label materi dan link "kembali ke pelajaran".
pub fn find_exercise<'a>(
    courses: &'a [Course],
    exercise_id: &str,
) -> Option<(&'a Course, &'a Lesson)> {
    courses.iter().find_map(|course| {
        lesson_for_exercise(&course.modules, exercise_id).map(|lesson| (course, lesson))
    })
}

async fn subdirs(dir: &Path) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let mut dirs = Vec::new();
    for path in sorted_entries(dir).await? {
        if tokio::fs::metadata(&path).await?.is_dir() {
            dirs.push(path);
        }
    }
    Ok(dirs)
}

async fn read_readme(dir: &Path) -> anyhow::Result<String> {
    match tokio::fs::read_to_string(dir.join(README)).await {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).context(format!("membaca README di {}", dir.display())),
    }
}

impl Module {
    async fn all_in(course_dir: &Path, course_slug: &str) -> anyhow::Result<Vec<Module>> {
        let mut modules = Vec::new();

        for dir in subdirs(course_dir).await? {
            let slug = file_stem(&dir);
            let readme = read_readme(&dir).await?;
            let (title, description) = markdown::split_title(&readme);

            let mut lessons = Vec::new();
            for file in sorted_entries(&dir).await? {
                if !has_extension(&file, "md")
                    || file.file_name().is_some_and(|name| name == README)
                {
                    continue;
                }
                let text = tokio::fs::read_to_string(&file)
                    .await
                    .with_context(|| format!("membaca {}", file.display()))?;
                let lesson_slug = file_stem(&file);
                let (lesson_title, body) = markdown::split_title(&text);

                lessons.push(Lesson {
                    course_slug: course_slug.to_string(),
                    module_slug: slug.clone(),
                    title: lesson_title.unwrap_or(&lesson_slug).to_string(),
                    slug: lesson_slug,
                    body: body.to_string(),
                    exercise_ids: markdown::exercise_links(body),
                });
            }

            modules.push(Module {
                title: title.unwrap_or(&slug).to_string(),
                description: description.to_string(),
                slug,
                lessons,
            });
        }

        Ok(modules)
    }

    pub fn description_html(&self) -> String {
        markdown::to_html(&self.description)
    }

    /// Nomor modul dari awalan nama folder: "01-konsep-dasar" menjadi 1.
    pub fn number(&self) -> Option<u32> {
        self.slug.split('-').next()?.parse().ok()
    }

    pub fn exercise_count(&self) -> usize {
        self.lessons
            .iter()
            .map(|lesson| lesson.exercise_ids().len())
            .sum()
    }

    pub fn passed_count(&self, passed: &HashSet<String>) -> usize {
        self.lessons
            .iter()
            .map(|lesson| lesson.passed_count(passed))
            .sum()
    }
}

impl Lesson {
    pub fn url(&self) -> String {
        format!("/{}/{}/{}", self.course_slug, self.module_slug, self.slug)
    }

    pub fn body_html(&self) -> String {
        markdown::to_html(&self.body)
    }

    /// Latihan milik pelajaran ini = link `/exercises/<id>` yang ditulis di isi pelajaran.
    pub fn exercise_ids(&self) -> &[String] {
        &self.exercise_ids
    }

    /// Punya latihan, dan masih ada yang belum lulus.
    pub fn is_unfinished(&self, passed: &HashSet<String>) -> bool {
        let total = self.exercise_ids().len();
        total > 0 && self.passed_count(passed) < total
    }

    pub fn passed_count(&self, passed: &HashSet<String>) -> usize {
        self.exercise_ids()
            .iter()
            .filter(|id| passed.contains(*id))
            .count()
    }
}

/// Pelajaran dari semua modul dalam satu urutan, untuk tombol sebelumnya/berikutnya.
pub fn in_order(modules: &[Module]) -> Vec<(&Module, &Lesson)> {
    modules
        .iter()
        .flat_map(|module| module.lessons.iter().map(move |lesson| (module, lesson)))
        .collect()
}

/// Pelajaran yang menautkan latihan ini, untuk link "kembali ke pelajaran".
pub fn lesson_for_exercise<'a>(modules: &'a [Module], exercise_id: &str) -> Option<&'a Lesson> {
    in_order(modules)
        .into_iter()
        .map(|(_, lesson)| lesson)
        .find(|lesson| lesson.exercise_ids().iter().any(|id| id == exercise_id))
}

/// Pelajaran pertama (sesuai urutan) yang latihannya belum lulus semua: tujuan tombol "Lanjutkan".
pub fn next_unfinished<'a>(modules: &'a [Module], passed: &HashSet<String>) -> Option<&'a Lesson> {
    in_order(modules)
        .into_iter()
        .map(|(_, lesson)| lesson)
        .find(|lesson| lesson.is_unfinished(passed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lesson(slug: &str, body: &str) -> Lesson {
        Lesson {
            course_slug: String::from("rust"),
            module_slug: String::from("01-dasar"),
            slug: slug.to_string(),
            title: slug.to_string(),
            body: body.to_string(),
            exercise_ids: markdown::exercise_links(body),
        }
    }

    #[test]
    fn next_unfinished_skips_done_and_exerciseless_lessons() {
        let modules = vec![Module {
            slug: String::from("01-dasar"),
            title: String::from("Dasar"),
            description: String::new(),
            lessons: vec![
                lesson("a", "[x](/exercises/m01_a)"),
                lesson("b", "tanpa latihan"),
                lesson("c", "[x](/exercises/m01_c) [y](/exercises/m01_d)"),
            ],
        }];
        let mut passed = HashSet::from([String::from("m01_a"), String::from("m01_c")]);

        assert_eq!(modules[0].number(), Some(1));
        assert_eq!(
            next_unfinished(&modules, &passed).map(|l| l.slug.as_str()),
            Some("c")
        );

        passed.insert(String::from("m01_d"));
        assert!(next_unfinished(&modules, &passed).is_none());

        assert_eq!(
            lesson_for_exercise(&modules, "m01_d").map(|l| l.slug.as_str()),
            Some("c")
        );
        assert!(lesson_for_exercise(&modules, "m99_x").is_none());
    }
}
