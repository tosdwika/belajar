use anyhow::Context;
use serde::Deserialize;
use sqlx::sqlite::SqliteConnection;
use sqlx::{AssertSqlSafe, Connection};

use super::exercise_runner::{Outcome, RunResult};
use crate::app::models::exercise::{EXERCISES_DIR, Exercise};

/// Cukup untuk latihan mana pun, dan membatasi jumlah query per pengecekan.
const MAX_ROWS: usize = 40;
/// Cara siswa menulis isian yang sengaja dikosongkan.
const EMPTY_CELL: &str = "(kosong)";

/// Aturan pengecekan satu latihan QA, dibaca dari exercises/qa/tests/<id>.json.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Spec {
    /// Siswa menulis daftar test, lalu daftar itu dijalankan ke versi benar dan versi yang punya bug.
    Tabel(TableSpec),
    /// Siswa mengisi baris `kunci: jawaban`.
    Isian(Vec<FieldSpec>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TableSpec {
    kolom: Vec<ColumnSpec>,
    /// Pilihan untuk kolom terakhir, yaitu hasil yang diharapkan.
    hasil: Vec<String>,
    maks_baris: Option<usize>,
    /// Ekspresi SQL yang menghitung hasil benar dari nilai kolom.
    aturan: String,
    bug: Vec<BugSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColumnSpec {
    nama: String,
    #[serde(default)]
    angka: bool,
    /// Nilai yang boleh ditulis. Kosong artinya bebas.
    #[serde(default)]
    pilihan: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BugSpec {
    nama: String,
    aturan: String,
    /// Petunjuk kalau bug ini lolos.
    saran: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FieldSpec {
    kunci: String,
    /// Jawaban yang diterima, untuk isian pendek.
    #[serde(default)]
    jawaban: Vec<String>,
    #[serde(default)]
    min_kata: usize,
    #[serde(default)]
    min_baris: usize,
    /// Setiap kelompok harus terwakili minimal satu kata.
    #[serde(default)]
    mengandung: Vec<Vec<String>>,
    saran: String,
}

pub struct QaCheck {
    pub ok: bool,
    pub label: String,
    pub detail: String,
}

impl QaCheck {
    fn new(ok: bool, label: impl Into<String>, detail: impl Into<String>) -> Self {
        QaCheck {
            ok,
            label: label.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Clone)]
enum Cell {
    Number(i64),
    Text(String),
}

struct TestRow {
    line: usize,
    cells: Vec<Cell>,
    expected: String,
}

/// Simpan jawaban, lalu cocokkan dengan aturan latihan. Jawaban siswa tidak pernah dijalankan sebagai kode.
pub async fn run(exercise: &Exercise, answer: &str) -> anyhow::Result<RunResult> {
    exercise.save(answer).await?;
    let checks = check(&exercise.id, answer).await?;
    Ok(RunResult {
        outcome: if checks.iter().all(|check| check.ok) {
            Outcome::Passed
        } else {
            Outcome::Failed
        },
        output: String::new(),
        hints: Vec::new(),
        failures: Vec::new(),
        sql: None,
        qa: checks,
    })
}

async fn check(id: &str, answer: &str) -> anyhow::Result<Vec<QaCheck>> {
    let file = format!("{EXERCISES_DIR}/qa/tests/{id}.json");
    let json = tokio::fs::read_to_string(&file)
        .await
        .context(format!("membaca {file}"))?;
    match serde_json::from_str(&json).context(format!("format {file} salah"))? {
        Spec::Tabel(spec) => check_table(&spec, answer).await,
        Spec::Isian(fields) => Ok(check_fields(&fields, answer)),
    }
}

async fn check_table(spec: &TableSpec, answer: &str) -> anyhow::Result<Vec<QaCheck>> {
    let rows = match parse_rows(spec, answer) {
        Ok(rows) => rows,
        Err(problems) => return Ok(problems),
    };
    let mut conn = SqliteConnection::connect("sqlite::memory:").await?;

    let mut wrong = Vec::new();
    for row in &rows {
        let correct = evaluate(&mut conn, spec, &spec.aturan, row).await?;
        if normalized(&correct) != row.expected {
            wrong.push(QaCheck::new(
                false,
                format!("Baris {}", row.line),
                format!(
                    "Kamu menulis hasil \"{}\", padahal menurut aturan hasilnya \"{correct}\".",
                    row.expected
                ),
            ));
        }
    }
    // Bug baru dicari setelah semua hasil yang diharapkan benar. Kalau tidak, bug bisa "tertangkap" oleh test yang salah.
    if !wrong.is_empty() {
        return Ok(wrong);
    }

    let mut checks = vec![QaCheck::new(
        true,
        "Hasil yang diharapkan",
        format!("Semua {} test cocok dengan aturan.", rows.len()),
    )];
    if let Some(max) = spec.maks_baris {
        checks.push(QaCheck::new(
            rows.len() <= max,
            "Jumlah test",
            format!("Kamu menulis {} test, batasnya {max}.", rows.len()),
        ));
    }
    for (index, bug) in spec.bug.iter().enumerate() {
        let mut caught_by = None;
        for row in &rows {
            if normalized(&evaluate(&mut conn, spec, &bug.aturan, row).await?) != row.expected {
                caught_by = Some(row.line);
                break;
            }
        }
        let number = index + 1;
        checks.push(match caught_by {
            Some(line) => QaCheck::new(
                true,
                format!("Bug {number} tertangkap"),
                format!("{} Ketahuan oleh baris {line}.", bug.nama),
            ),
            None => QaCheck::new(false, format!("Bug {number} lolos"), bug.saran.as_str()),
        });
    }
    Ok(checks)
}

fn parse_rows(spec: &TableSpec, answer: &str) -> Result<Vec<TestRow>, Vec<QaCheck>> {
    let mut rows = Vec::new();
    let mut problems = Vec::new();
    let width = spec.kolom.len() + 1;

    for (index, text) in answer.lines().enumerate() {
        let line = index + 1;
        let text = text.trim();
        if text.is_empty() || text.starts_with("//") {
            continue;
        }
        let cells: Vec<&str> = text.split('|').map(str::trim).collect();
        if normalized(cells[0]) == spec.kolom[0].nama
            && cells.last().is_some_and(|cell| normalized(cell) == "hasil")
        {
            continue;
        }
        match parse_row(spec, width, &cells) {
            Ok((cells, expected)) => rows.push(TestRow {
                line,
                cells,
                expected,
            }),
            Err(problem) => problems.push(QaCheck::new(false, format!("Baris {line}"), problem)),
        }
    }

    if problems.is_empty() && rows.is_empty() {
        problems.push(QaCheck::new(
            false,
            "Daftar test",
            "Belum ada test. Tulis satu test per baris di bawah judul kolom.",
        ));
    }
    if rows.len() > MAX_ROWS {
        problems.push(QaCheck::new(
            false,
            "Daftar test",
            format!("Terlalu banyak test. Maksimal {MAX_ROWS} baris."),
        ));
    }
    if problems.is_empty() {
        Ok(rows)
    } else {
        Err(problems)
    }
}

fn parse_row(
    spec: &TableSpec,
    width: usize,
    cells: &[&str],
) -> Result<(Vec<Cell>, String), String> {
    if cells.len() != width {
        return Err(format!(
            "Harus ada {width} bagian yang dipisah tanda |, tapi kamu menulis {}.",
            cells.len()
        ));
    }
    let mut values = Vec::new();
    for (column, cell) in spec.kolom.iter().zip(cells) {
        if cell.is_empty() {
            return Err(format!(
                "Kolom {} belum diisi. Untuk mengetes isian kosong, tulis {EMPTY_CELL}.",
                column.nama
            ));
        }
        values.push(if column.angka {
            Cell::Number(cell.parse().map_err(|_| {
                format!(
                    "Kolom {} harus angka tanpa titik atau koma, tapi kamu menulis \"{cell}\".",
                    column.nama
                )
            })?)
        } else if !column.pilihan.is_empty() {
            let choice = column
                .pilihan
                .iter()
                .find(|choice| normalized(choice) == normalized(cell))
                .ok_or_else(|| {
                    format!(
                        "Kolom {} harus salah satu dari: {}.",
                        column.nama,
                        column.pilihan.join(", ")
                    )
                })?;
            Cell::Text(choice.clone())
        } else if normalized(cell) == EMPTY_CELL {
            Cell::Text(String::new())
        } else {
            Cell::Text(cell.to_string())
        });
    }
    let expected = normalized(cells[width - 1]);
    if !spec
        .hasil
        .iter()
        .any(|choice| normalized(choice) == expected)
    {
        return Err(format!(
            "Kolom hasil harus salah satu dari: {}.",
            spec.hasil.join(", ")
        ));
    }
    Ok((values, expected))
}

/// `rule` berasal dari file latihan. Nilai dari siswa selalu lewat bind, tidak pernah disambung ke SQL.
async fn evaluate(
    conn: &mut SqliteConnection,
    spec: &TableSpec,
    rule: &str,
    row: &TestRow,
) -> anyhow::Result<String> {
    let columns: Vec<String> = spec
        .kolom
        .iter()
        .map(|column| format!("? AS {}", column.nama))
        .collect();
    let sql = format!("SELECT {rule} FROM (SELECT {})", columns.join(", "));
    let mut query = sqlx::query_scalar(AssertSqlSafe(sql));
    for cell in &row.cells {
        query = match cell {
            Cell::Number(number) => query.bind(*number),
            Cell::Text(text) => query.bind(text.clone()),
        };
    }
    query
        .fetch_one(conn)
        .await
        .context(format!("menghitung aturan {rule}"))
}

fn check_fields(fields: &[FieldSpec], answer: &str) -> Vec<QaCheck> {
    let values = parse_fields(fields, answer);
    fields
        .iter()
        .zip(values)
        .map(|(field, value)| {
            let value = value.trim();
            if value.is_empty() {
                return QaCheck::new(false, field.kunci.as_str(), "Belum diisi.");
            }
            if field.accepts(value) {
                return QaCheck::new(true, field.kunci.as_str(), "Sudah benar.");
            }
            QaCheck::new(false, field.kunci.as_str(), field.saran.as_str())
        })
        .collect()
}

impl FieldSpec {
    fn accepts(&self, value: &str) -> bool {
        let text = normalized(value);
        let lines = value.lines().filter(|line| !line.trim().is_empty()).count();
        (self.jawaban.is_empty() || self.jawaban.iter().any(|choice| normalized(choice) == text))
            && text.split(' ').count() >= self.min_kata
            && lines >= self.min_baris
            && self
                .mengandung
                .iter()
                .all(|group| group.iter().any(|word| text.contains(&normalized(word))))
    }
}

/// Isi setiap kunci. Baris tanpa kunci yang dikenal dianggap lanjutan isian di atasnya.
fn parse_fields(fields: &[FieldSpec], answer: &str) -> Vec<String> {
    let mut values = vec![String::new(); fields.len()];
    let mut current = None;
    for line in answer.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let start = line.split_once(':').and_then(|(key, rest)| {
            let index = fields
                .iter()
                .position(|field| normalized(&field.kunci) == normalized(key))?;
            Some((index, rest))
        });
        let text = match start {
            Some((index, rest)) => {
                current = Some(index);
                rest
            }
            None => line,
        };
        if let Some(index) = current {
            values[index].push_str(text);
            values[index].push('\n');
        }
    }
    values
}

/// Huruf kecil, spasi dirapikan, dan titik di akhir dibuang, supaya beda gaya tulis tidak dianggap salah.
fn normalized(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches('.')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> TableSpec {
        serde_json::from_str(
            r#"{"kolom": [{"nama": "umur", "angka": true}], "hasil": ["boleh", "ditolak"], "maks_baris": 2,
                "aturan": "CASE WHEN umur >= 17 THEN 'boleh' ELSE 'ditolak' END",
                "bug": [{"nama": "Umur 17 ditolak.", "saran": "Coba tepat di batas.",
                         "aturan": "CASE WHEN umur > 17 THEN 'boleh' ELSE 'ditolak' END"}]}"#,
        )
        .unwrap()
    }

    async fn failed(answer: &str) -> Vec<String> {
        let checks = check_table(&spec(), answer).await.unwrap();
        checks
            .into_iter()
            .filter(|check| !check.ok)
            .map(|check| format!("{}: {}", check.label, check.detail))
            .collect()
    }

    #[tokio::test]
    async fn table_passes_only_when_every_bug_is_caught() {
        assert!(
            failed("umur | hasil\n17 | Boleh\n16 | ditolak")
                .await
                .is_empty()
        );
        assert_eq!(
            failed("20 | boleh\n10 | ditolak").await,
            ["Bug 1 lolos: Coba tepat di batas."]
        );
        assert_eq!(failed("17|boleh\n18|boleh\n19|boleh").await.len(), 1);
    }

    #[tokio::test]
    async fn table_explains_wrong_rows() {
        assert!(failed("\n17 | ditolak").await[0].starts_with("Baris 2: Kamu menulis"));
        assert!(failed("17 tahun | boleh").await[0].contains("harus angka"));
        assert!(failed("17 | mungkin").await[0].contains("salah satu dari"));
        assert!(failed("17").await[0].contains("2 bagian"));
        assert!(failed("// belum ada").await[0].contains("Belum ada test"));
    }

    #[test]
    fn fields_accept_choices_and_multiline_text() {
        let fields: Vec<FieldSpec> = serde_json::from_str(
            r#"[{"kunci": "Jenis", "jawaban": ["smoke test"], "saran": "s"},
                {"kunci": "langkah", "min_baris": 2, "mengandung": [["klik", "tekan"]], "saran": "s"}]"#,
        )
        .unwrap();
        let passed =
            |answer| -> Vec<bool> { check_fields(&fields, answer).iter().map(|c| c.ok).collect() };
        assert_eq!(
            passed("jenis:  Smoke  Test.\nlangkah:\n1. Buka: halaman\n2. Tekan Bayar"),
            [true, true]
        );
        assert_eq!(passed("jenis: lain\nlangkah: Tekan Bayar"), [false, false]);
        assert_eq!(passed("jenis:"), [false, false]);
    }

    /// Setiap latihan QA: kunci jawaban lulus, kode awal belum lulus.
    #[tokio::test]
    async fn every_exercise_has_working_answer_and_unsolved_starter() {
        let exercises: Vec<Exercise> = Exercise::all()
            .await
            .unwrap()
            .into_iter()
            .filter(Exercise::is_qa)
            .collect();
        assert!(!exercises.is_empty());

        for exercise in exercises {
            let id = &exercise.id;
            let answer = std::fs::read_to_string(format!("{EXERCISES_DIR}/qa/solutions/{id}.txt"))
                .unwrap_or_else(|_| panic!("kunci jawaban {id} tidak ada"));
            for result in check(id, &answer).await.unwrap() {
                assert!(result.ok, "{id}: {}: {}", result.label, result.detail);
            }
            let starter = check(id, &exercise.starter).await.unwrap();
            assert!(starter.iter().any(|c| !c.ok), "kode awal {id} sudah lulus");
        }
    }
}
