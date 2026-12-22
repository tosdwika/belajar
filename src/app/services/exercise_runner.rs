use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Output, Stdio};
use std::time::Duration;

use anyhow::Context;
use tokio::process::Command;
use tokio::sync::Mutex;
use tokio::time::timeout;

use super::qa_runner::{self, QaCheck};
use super::sql_runner::{self, SqlComparison};
use crate::app::models::exercise::{EXERCISES_DIR, Exercise, Kind};
use crate::app::support::markdown;
use crate::app::support::test_failures::{self, TestFailure};

const HINTS_FILE: &str = "lang/id/errors.json";
// Compile pertama ikut meng-compile semua library latihan (tokio, axum, sqlx): ±1 menit di laptop biasa.
const COMPILE_TIMEOUT: Duration = Duration::from_secs(300);
const RUN_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT_CHARS: usize = 20_000;

/// Semua latihan berbagi folder exercises/target, jadi cargo dijalankan satu per satu.
static RUN_LOCK: Mutex<()> = Mutex::const_new(());

#[derive(PartialEq)]
pub enum Outcome {
    Passed,
    Failed,
    TimedOut,
}

pub struct Hint {
    pub pattern: String,
    text: String,
}

impl Hint {
    pub fn text_html(&self) -> String {
        markdown::to_html(&self.text)
    }
}

pub struct RunResult {
    pub outcome: Outcome,
    pub output: String,
    pub hints: Vec<Hint>,
    /// Test yang gagal, sudah dibaca dari output untuk ditampilkan dengan bahasa sederhana.
    pub failures: Vec<TestFailure>,
    /// Latihan SQL: tabel hasil kodemu dan tabel yang diharapkan.
    pub sql: Option<SqlComparison>,
    /// Latihan QA: setiap hal yang diperiksa, benar atau belum.
    pub qa: Vec<QaCheck>,
}

impl RunResult {
    pub fn passed(&self) -> bool {
        self.outcome == Outcome::Passed
    }

    pub fn timed_out(&self) -> bool {
        self.outcome == Outcome::TimedOut
    }
}

/// Simpan `code` sebagai jawaban, lalu compile dan jalankan test latihannya.
/// Simpan ikut di dalam lock supaya dua tab yang mengecek bersamaan tidak saling menimpa jawaban.
///
/// Compile dan run dipisah: test dijalankan langsung (bukan lewat cargo) supaya saat waktu
/// habis, proses test yang macet benar-benar dihentikan, termasuk di Windows.
pub async fn run(exercise: &Exercise, code: &str) -> anyhow::Result<RunResult> {
    match exercise.kind {
        Kind::Sql => return sql_runner::run(exercise, code).await,
        Kind::Qa => return qa_runner::run(exercise, code).await,
        Kind::Rust => {}
    }
    let _lock = RUN_LOCK.lock().await;
    exercise.save(code).await?;
    let id = exercise.id.as_str();

    let mut compile = Command::new("cargo");
    compile
        .args(["test", "--test", id, "--no-run", "--message-format=json"])
        .args(["--color", "never"])
        .current_dir(EXERCISES_DIR)
        .env("JAWABAN_DIR", "work")
        .stdin(Stdio::null())
        .kill_on_drop(true);

    let Ok(compiled) = timeout(COMPILE_TIMEOUT, compile.output()).await else {
        return finish(id, Outcome::TimedOut, String::new()).await;
    };
    let compiled = compiled.context("menjalankan cargo (apakah Rust sudah terpasang?)")?;
    let (mut output, executable) = read_build_messages(&compiled, id);

    let Some(executable) = executable.filter(|_| compiled.status.success()) else {
        output.push_str(&String::from_utf8_lossy(&compiled.stderr));
        return finish(id, Outcome::Failed, output).await;
    };

    let mut test = Command::new(executable);
    test.args(["--color", "never"])
        .current_dir(EXERCISES_DIR)
        .stdin(Stdio::null())
        .kill_on_drop(true);

    let Ok(tested) = timeout(RUN_TIMEOUT, test.output()).await else {
        return finish(id, Outcome::TimedOut, output).await;
    };
    let tested = tested.context("menjalankan test latihan")?;
    output.push_str(&String::from_utf8_lossy(&tested.stdout));
    output.push_str(&String::from_utf8_lossy(&tested.stderr));

    let outcome = if tested.status.success() {
        Outcome::Passed
    } else {
        Outcome::Failed
    };
    finish(id, outcome, output).await
}

/// Kembalikan kode awal. Ikut mengantre supaya tidak menghapus jawaban yang sedang di-compile.
pub async fn reset(exercise: &Exercise) -> anyhow::Result<()> {
    // Jawaban SQL dan QA dicek dari teks di memori, jadi tidak perlu menunggu compile Rust.
    if exercise.kind != Kind::Rust {
        return exercise.reset().await;
    }
    let _lock = RUN_LOCK.lock().await;
    exercise.reset().await
}

/// Mengambil pesan compiler (warning/error) dan lokasi file test dari output JSON cargo.
fn read_build_messages(compiled: &Output, id: &str) -> (String, Option<PathBuf>) {
    let mut messages = String::new();
    let mut executable = None;

    for line in String::from_utf8_lossy(&compiled.stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        match message["reason"].as_str() {
            Some("compiler-message") => {
                if let Some(rendered) = message["message"]["rendered"].as_str() {
                    messages.push_str(rendered);
                }
            }
            Some("compiler-artifact") if message["target"]["name"].as_str() == Some(id) => {
                executable = message["executable"].as_str().map(PathBuf::from);
            }
            _ => {}
        }
    }

    (messages, executable)
}

async fn finish(id: &str, outcome: Outcome, output: String) -> anyhow::Result<RunResult> {
    let hints = find_hints(HINTS_FILE, &output).await?;
    let failures = find_failures(id, &output).await;
    Ok(RunResult {
        outcome,
        output: truncate(output),
        hints,
        failures,
        sql: None,
        qa: Vec::new(),
    })
}

/// Test yang gagal, lengkap dengan kode test yang mengecek dan baris jawaban tempat program berhenti.
async fn find_failures(id: &str, output: &str) -> Vec<TestFailure> {
    let mut failures = test_failures::parse(output);
    let test_file = format!("tests/{id}.rs");
    let answer_file = format!("work/{id}.rs");
    // File yang gagal dibaca cukup dilewati: output asli tetap tampil di bawahnya.
    let test_source = tokio::fs::read_to_string(format!("{EXERCISES_DIR}/{test_file}")).await;
    let answer_source = tokio::fs::read_to_string(format!("{EXERCISES_DIR}/{answer_file}")).await;

    for failure in &mut failures {
        if failure.file_ends_with(&test_file)
            && let Ok(source) = &test_source
        {
            failure.checked_code = test_failures::statement_at(source, failure.line);
        } else if failure.file_ends_with(&answer_file)
            && let Ok(source) = &answer_source
        {
            failure.answer_line = source
                .lines()
                .nth(failure.line.saturating_sub(1))
                .map(|text| text.trim().to_string());
        }
    }
    failures
}

/// Petunjuk bahasa bayi untuk setiap pola di file petunjuk (lang/id/*.json) yang muncul di output.
pub async fn find_hints(file: &str, output: &str) -> anyhow::Result<Vec<Hint>> {
    let json = tokio::fs::read_to_string(file)
        .await
        .context(format!("membaca {file}"))?;
    let hints: BTreeMap<String, String> =
        serde_json::from_str(&json).context(format!("format {file} salah"))?;

    Ok(hints
        .into_iter()
        .filter(|(pattern, _)| output.contains(pattern.as_str()))
        .map(|(pattern, text)| Hint { pattern, text })
        .collect())
}

fn truncate(mut output: String) -> String {
    if let Some((cut, _)) = output.char_indices().nth(MAX_OUTPUT_CHARS) {
        output.truncate(cut);
        output.push_str("\n\n[output dipotong karena terlalu panjang]");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_keeps_short_output() {
        assert_eq!(truncate("pendek".into()), "pendek");
    }

    #[test]
    fn truncate_cuts_on_char_boundary() {
        let long = "é".repeat(MAX_OUTPUT_CHARS + 5);
        let result = truncate(long);
        assert!(result.starts_with(&"é".repeat(MAX_OUTPUT_CHARS)));
        assert!(result.ends_with("[output dipotong karena terlalu panjang]"));
    }
}
