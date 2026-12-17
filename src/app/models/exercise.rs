use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::app::support::files::{file_stem, has_extension, sorted_entries};
use crate::app::support::markdown;

/// Satu latihan = tiga file dengan nama sama:
/// exercises/starters/<id>.rs   kode awal; komentar `//` di paling atas = judul + petunjuk (Markdown)
/// exercises/tests/<id>.rs      test yang meng-include jawaban
/// exercises/solutions/<id>.rs  kunci jawaban
/// Kode pengguna disimpan di exercises/work/<id>.rs (tidak masuk git).
pub const EXERCISES_DIR: &str = "exercises";

pub struct Exercise {
    pub id: String,
    pub title: String,
    instructions: String,
    starter: String,
}

impl Exercise {
    pub async fn all() -> anyhow::Result<Vec<Exercise>> {
        let mut exercises = Vec::new();

        for file in sorted_entries(&Path::new(EXERCISES_DIR).join("starters")).await? {
            if !has_extension(&file, "rs") {
                continue;
            }
            let starter = tokio::fs::read_to_string(&file)
                .await
                .with_context(|| format!("membaca {}", file.display()))?;
            let id = file_stem(&file);
            let (header, code) = split_header(&starter);
            let (title, instructions) = markdown::split_title(&header);

            exercises.push(Exercise {
                title: title.unwrap_or(&id).to_string(),
                instructions: instructions.to_string(),
                starter: code.to_string(),
                id,
            });
        }

        Ok(exercises)
    }

    /// Id dicocokkan ke daftar latihan yang ada, tidak pernah dipakai langsung sebagai path.
    pub async fn find(id: &str) -> anyhow::Result<Option<Exercise>> {
        Ok(Self::all()
            .await?
            .into_iter()
            .find(|exercise| exercise.id == id))
    }

    pub fn url(&self) -> String {
        format!("/exercises/{}", self.id)
    }

    pub fn instructions_html(&self) -> String {
        markdown::to_html(&self.instructions)
    }

    /// Kode terakhir yang disimpan pengguna, atau kode awal kalau belum pernah dicek.
    pub async fn code(&self) -> anyhow::Result<String> {
        match tokio::fs::read_to_string(self.work_path()).await {
            Ok(code) => Ok(code),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(self.starter.clone()),
            Err(error) => Err(error).context(format!("membaca jawaban {}", self.id)),
        }
    }

    pub async fn save(&self, code: &str) -> anyhow::Result<()> {
        let path = self.work_path();
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        tokio::fs::write(&path, code)
            .await
            .with_context(|| format!("menyimpan {}", path.display()))
    }

    pub async fn reset(&self) -> anyhow::Result<()> {
        match tokio::fs::remove_file(self.work_path()).await {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(error).context(format!("menghapus jawaban {}", self.id))
            }
            _ => Ok(()),
        }
    }

    fn work_path(&self) -> PathBuf {
        Path::new(EXERCISES_DIR)
            .join("work")
            .join(format!("{}.rs", self.id))
    }
}

/// Memisahkan komentar `//` di paling atas file (jadi Markdown petunjuk, tanpa tanda komentar)
/// dari kode di bawahnya. Kode itulah yang ditampilkan di kotak kode.
fn split_header(source: &str) -> (String, &str) {
    let mut header = Vec::new();
    let mut rest = source;

    while let Some(comment) = rest.strip_prefix("//") {
        let (line, after) = comment.split_once('\n').unwrap_or((comment, ""));
        let line = line.trim_end_matches('\r');
        header.push(line.strip_prefix(' ').unwrap_or(line));
        rest = after;
    }

    (header.join("\n"), rest.trim_start())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_stops_at_first_non_comment_line() {
        let source = "// # Judul\n//\n// Petunjuk `kode`.\n\nfn main() {}\n// bukan header\n";
        assert_eq!(
            split_header(source),
            (
                "# Judul\n\nPetunjuk `kode`.".to_string(),
                "fn main() {}\n// bukan header\n"
            )
        );
    }

    #[test]
    fn handles_crlf_and_missing_header() {
        assert_eq!(
            split_header("// # Judul\r\n\r\nfn a() {}\r\n"),
            ("# Judul".to_string(), "fn a() {}\r\n")
        );
        assert_eq!(
            split_header("fn main() {}"),
            (String::new(), "fn main() {}")
        );
        assert_eq!(
            split_header("// hanya komentar"),
            ("hanya komentar".to_string(), "")
        );
    }
}
