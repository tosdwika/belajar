use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::app::support::files::{file_stem, has_extension, sorted_entries};
use crate::app::support::markdown;

/// Latihan Rust = tiga file dengan nama sama:
/// exercises/starters/<id>.rs   kode awal; komentar `//` di paling atas = judul + petunjuk (Markdown)
/// exercises/tests/<id>.rs      test yang meng-include jawaban
/// exercises/solutions/<id>.rs  kunci jawaban
///
/// Latihan SQL = dua file:
/// exercises/sql/starters/<id>.sql  kode awal; komentar `--` di paling atas = judul + petunjuk
/// exercises/sql/tests/<id>.sql     kunci jawaban; hasilnya dibandingkan dengan hasil kode siswa
///
/// Latihan QA dan AI = tiga file (id latihan AI diawali `ai`):
/// exercises/qa/starters/<id>.txt   format jawaban; komentar `//` di paling atas = judul + petunjuk
/// exercises/qa/tests/<id>.json     aturan pengecekan, lihat services/qa_runner.rs
/// exercises/qa/solutions/<id>.txt  kunci jawaban
///
/// Jawaban pengguna disimpan di exercises/work/<id>.rs, .sql, atau .txt (tidak masuk git).
pub const EXERCISES_DIR: &str = "exercises";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Rust,
    Sql,
    Qa,
}

impl Kind {
    fn starters_dir(self) -> PathBuf {
        match self {
            Kind::Rust => Path::new(EXERCISES_DIR).join("starters"),
            Kind::Sql => Path::new(EXERCISES_DIR).join("sql").join("starters"),
            Kind::Qa => Path::new(EXERCISES_DIR).join("qa").join("starters"),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Kind::Rust => "rs",
            Kind::Sql => "sql",
            Kind::Qa => "txt",
        }
    }

    fn comment(self) -> &'static str {
        match self {
            Kind::Rust | Kind::Qa => "//",
            Kind::Sql => "--",
        }
    }
}

pub struct Exercise {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    instructions: String,
    pub starter: String,
}

impl Exercise {
    pub async fn all() -> anyhow::Result<Vec<Exercise>> {
        let mut exercises = Vec::new();

        for kind in [Kind::Rust, Kind::Sql, Kind::Qa] {
            for file in sorted_entries(&kind.starters_dir()).await? {
                if !has_extension(&file, kind.extension()) {
                    continue;
                }
                let starter = tokio::fs::read_to_string(&file)
                    .await
                    .with_context(|| format!("membaca {}", file.display()))?;
                let id = file_stem(&file);
                let (header, code) = split_header(&starter, kind.comment());
                let (title, instructions) = markdown::split_title(&header);

                exercises.push(Exercise {
                    title: title.unwrap_or(&id).to_string(),
                    instructions: instructions.to_string(),
                    starter: code.to_string(),
                    kind,
                    id,
                });
            }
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

    pub fn is_sql(&self) -> bool {
        self.kind == Kind::Sql
    }

    pub fn is_qa(&self) -> bool {
        self.kind == Kind::Qa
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
            .join(format!("{}.{}", self.id, self.kind.extension()))
    }
}

/// Memisahkan komentar (`//` atau `--`) di paling atas file (jadi Markdown petunjuk, tanpa tanda
/// komentar) dari kode di bawahnya. Kode itulah yang ditampilkan di kotak kode.
fn split_header<'a>(source: &'a str, comment_mark: &str) -> (String, &'a str) {
    let mut header = Vec::new();
    let mut rest = source;

    while let Some(comment) = rest.strip_prefix(comment_mark) {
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
            split_header(source, "//"),
            (
                "# Judul\n\nPetunjuk `kode`.".to_string(),
                "fn main() {}\n// bukan header\n"
            )
        );
    }

    #[test]
    fn handles_crlf_and_missing_header() {
        assert_eq!(
            split_header("// # Judul\r\n\r\nfn a() {}\r\n", "//"),
            ("# Judul".to_string(), "fn a() {}\r\n")
        );
        assert_eq!(
            split_header("fn main() {}", "//"),
            (String::new(), "fn main() {}")
        );
        assert_eq!(
            split_header("// hanya komentar", "//"),
            ("hanya komentar".to_string(), "")
        );
        assert_eq!(
            split_header("-- # Judul SQL\n\nSELECT 1;\n", "--"),
            ("# Judul SQL".to_string(), "SELECT 1;\n")
        );
    }
}
