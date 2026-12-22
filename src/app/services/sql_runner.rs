use std::time::{Duration, Instant};

use anyhow::Context;
use futures_util::TryStreamExt;
use sqlx::sqlite::{SqliteConnection, SqliteRow};
use sqlx::{AssertSqlSafe, Column, Connection, Either, Row, TypeInfo, ValueRef};
use tokio::sync::Mutex;

use super::exercise_runner::{Outcome, RunResult, find_hints};
use crate::app::models::exercise::{EXERCISES_DIR, Exercise};

const DATASET_FILE: &str = "exercises/sql/data/toko.sql";
const HINTS_FILE: &str = "lang/id/sql_errors.json";
/// Baris di kunci jawaban yang memisahkan jawaban dari query pengecek (untuk latihan INSERT/UPDATE/DELETE).
const CHECK_MARKER: &str = "-- @cek";
const TIME_LIMIT: Duration = Duration::from_secs(3);
/// Data contoh kecil, jadi hasil yang benar tidak pernah sebanyak ini. Lebih dari ini hampir pasti
/// JOIN tanpa ON atau perulangan yang tidak berhenti.
const MAX_ROWS: usize = 500;
/// Batas memori SQLite untuk seluruh proses (termasuk database progres, yang kecil).
const HEAP_LIMIT_BYTES: u64 = 256 * 1024 * 1024;
/// Ukuran maksimal database latihan: 5000 halaman x 4 KB = 20 MB. Data contoh hanya beberapa KB.
const MAX_PAGES: u32 = 5_000;

/// Perintah yang bisa membaca/menulis file di server atau mengubah pengaturan SQLite.
const FORBIDDEN: [&str; 5] = ["ATTACH", "DETACH", "VACUUM", "PRAGMA", "LOAD_EXTENSION"];

/// Satu pengecekan SQL berjalan pada satu waktu, supaya CPU server tidak habis.
static SQL_LOCK: Mutex<()> = Mutex::const_new(());

/// Hasil satu query: nama kolom dan isi setiap baris dalam bentuk teks.
#[derive(Debug, Clone, PartialEq)]
pub struct SqlTable {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Perbandingan hasil kode siswa dengan hasil kunci jawaban, untuk ditampilkan di halaman latihan.
pub struct SqlComparison {
    /// `None` kalau kode siswa error.
    pub actual: Option<SqlTable>,
    pub expected: SqlTable,
    /// Penjelasan bahasa sederhana: kenapa hasilnya belum sama, atau pesan error.
    pub reason: Option<String>,
}

#[derive(Debug)]
struct SqlError {
    message: String,
    timed_out: bool,
}

/// Simpan `code` sebagai jawaban, jalankan di database contoh yang baru, lalu bandingkan hasilnya
/// dengan hasil kunci jawaban.
pub async fn run(exercise: &Exercise, code: &str) -> anyhow::Result<RunResult> {
    let _lock = SQL_LOCK.lock().await;
    exercise.save(code).await?;

    let dataset = tokio::fs::read_to_string(DATASET_FILE)
        .await
        .context(format!("membaca {DATASET_FILE}"))?;
    let test_file = format!("{EXERCISES_DIR}/sql/tests/{}.sql", exercise.id);
    let reference = tokio::fs::read_to_string(&test_file)
        .await
        .context(format!("membaca {test_file}"))?;
    let (answer, check) = split_check(&reference);

    let expected = execute(&dataset, answer, check).await.map_err(|error| {
        anyhow::anyhow!("kunci jawaban {} error: {}", exercise.id, error.message)
    })?;
    let ordered = has_order_by(check.unwrap_or(answer));

    let (outcome, comparison, output) = match execute(&dataset, code, check).await {
        Ok(actual) => {
            let reason = compare(&actual, &expected, ordered);
            let outcome = if reason.is_none() {
                Outcome::Passed
            } else {
                Outcome::Failed
            };
            let comparison = SqlComparison {
                actual: Some(actual),
                expected,
                reason,
            };
            (outcome, comparison, String::new())
        }
        Err(error) => {
            let outcome = if error.timed_out {
                Outcome::TimedOut
            } else {
                Outcome::Failed
            };
            let comparison = SqlComparison {
                actual: None,
                expected,
                reason: Some(error.message.clone()),
            };
            (outcome, comparison, error.message)
        }
    };

    Ok(RunResult {
        outcome,
        hints: find_hints(HINTS_FILE, &output).await?,
        output,
        failures: Vec::new(),
        sql: Some(comparison),
        qa: Vec::new(),
    })
}

/// Kunci jawaban boleh punya bagian `-- @cek`: query yang dijalankan sesudah jawaban,
/// dan hasilnya yang dibandingkan (misalnya isi tabel setelah INSERT).
fn split_check(reference: &str) -> (&str, Option<&str>) {
    match reference.split_once(CHECK_MARKER) {
        Some((answer, check)) => (answer, Some(check)),
        None => (reference, None),
    }
}

async fn execute(dataset: &str, code: &str, check: Option<&str>) -> Result<SqlTable, SqlError> {
    if let Some(word) = forbidden_keyword(code) {
        return Err(SqlError {
            message: format!("Perintah {word} tidak boleh dipakai di latihan ini."),
            timed_out: false,
        });
    }

    let mut conn = SqliteConnection::connect("sqlite::memory:")
        .await
        .map_err(internal)?;
    let deadline = Instant::now() + TIME_LIMIT;
    conn.lock_handle()
        .await
        .map_err(internal)?
        .set_progress_handler(1_000, move || Instant::now() < deadline);

    sqlx::raw_sql(AssertSqlSafe(format!(
        "PRAGMA hard_heap_limit = {HEAP_LIMIT_BYTES};\n\
         PRAGMA main.max_page_count = {MAX_PAGES};\n\
         PRAGMA temp.max_page_count = {MAX_PAGES};\n{dataset}"
    )))
    .execute(&mut conn)
    .await
    .map_err(internal)?;

    let mut table = last_result(&mut conn, code).await?;
    if let Some(check) = check {
        table = last_result(&mut conn, check).await?;
    }
    Ok(table)
}

/// Menjalankan semua pernyataan di `sql` dan mengambil hasil pernyataan terakhir.
async fn last_result(conn: &mut SqliteConnection, sql: &str) -> Result<SqlTable, SqlError> {
    let mut stream = sqlx::raw_sql(AssertSqlSafe(sql.to_string())).fetch_many(&mut *conn);
    let mut current = SqlTable {
        columns: Vec::new(),
        rows: Vec::new(),
    };
    let mut last = current.clone();

    while let Some(item) = stream.try_next().await.map_err(sql_error)? {
        match item {
            // Satu pernyataan selesai: hasilnya disimpan, pernyataan berikutnya mulai dari kosong.
            Either::Left(_) => last = std::mem::replace(&mut current, last_empty()),
            Either::Right(row) => {
                if current.rows.len() >= MAX_ROWS {
                    return Err(SqlError {
                        message: format!(
                            "Hasilnya lebih dari {MAX_ROWS} baris. Mungkin ada JOIN tanpa ON, \
                             jadi setiap baris dipasangkan dengan semua baris tabel lain."
                        ),
                        timed_out: false,
                    });
                }
                if current.columns.is_empty() {
                    current.columns = row.columns().iter().map(|c| c.name().to_string()).collect();
                }
                current.rows.push(row_values(&row));
            }
        }
    }
    // Pernyataan terakhir tanpa titik koma tetap menghasilkan Left, tapi jaga-jaga kalau tidak.
    if !current.rows.is_empty() {
        last = current;
    }
    Ok(last)
}

fn last_empty() -> SqlTable {
    SqlTable {
        columns: Vec::new(),
        rows: Vec::new(),
    }
}

fn row_values(row: &SqliteRow) -> Vec<String> {
    (0..row.len())
        .map(|i| {
            let Ok(raw) = row.try_get_raw(i) else {
                return String::from("?");
            };
            if raw.is_null() {
                return String::from("NULL");
            }
            match raw.type_info().name() {
                "INTEGER" => row.try_get::<i64, _>(i).map(|v| v.to_string()),
                "REAL" => row.try_get::<f64, _>(i).map(|v| v.to_string()),
                "BLOB" => row
                    .try_get::<Vec<u8>, _>(i)
                    .map(|v| format!("[data biner {} byte]", v.len())),
                _ => row.try_get::<String, _>(i),
            }
            .unwrap_or_else(|_| String::from("?"))
        })
        .collect()
}

fn sql_error(error: sqlx::Error) -> SqlError {
    let message = match &error {
        sqlx::Error::Database(db) => db.message().to_string(),
        other => other.to_string(),
    };
    SqlError {
        timed_out: message.contains("interrupted"),
        message: if message.contains("interrupted") {
            format!(
                "Query dihentikan karena berjalan lebih dari {} detik.",
                TIME_LIMIT.as_secs()
            )
        } else {
            message
        },
    }
}

fn internal(error: sqlx::Error) -> SqlError {
    SqlError {
        message: format!("database contoh gagal disiapkan: {error}"),
        timed_out: false,
    }
}

/// `None` kalau sama. Kalau berbeda: penjelasan untuk siswa.
fn compare(actual: &SqlTable, expected: &SqlTable, ordered: bool) -> Option<String> {
    let (got, want) = (actual.rows.len(), expected.rows.len());
    if got != want {
        return Some(format!(
            "Jumlah baris berbeda: kodemu menghasilkan {got} baris, yang diharapkan {want} baris."
        ));
    }
    let (got_cols, want_cols) = (row_width(actual), row_width(expected));
    if got > 0 && got_cols != want_cols {
        return Some(format!(
            "Jumlah kolom berbeda: kodemu menampilkan {got_cols} kolom, yang diharapkan {want_cols} kolom."
        ));
    }

    let same_order = actual.rows == expected.rows;
    let same_content = same_order || sorted(&actual.rows) == sorted(&expected.rows);
    if !same_content {
        let row = actual
            .rows
            .iter()
            .zip(&expected.rows)
            .position(|(a, b)| a != b)
            .map_or(1, |i| i + 1);
        return Some(if ordered {
            format!("Isinya belum sama. Baris pertama yang berbeda: baris ke-{row}.")
        } else {
            String::from("Isinya belum sama dengan yang diharapkan.")
        });
    }
    if ordered && !same_order {
        return Some(String::from(
            "Isinya sudah benar, tapi urutannya berbeda. Periksa ORDER BY.",
        ));
    }

    if got > 0 && normalized(&actual.columns) != normalized(&expected.columns) {
        return Some(format!(
            "Isinya sudah benar, tapi nama kolomnya berbeda. Yang diharapkan: {}. Pakai AS untuk memberi nama kolom.",
            expected.columns.join(", ")
        ));
    }
    None
}

fn row_width(table: &SqlTable) -> usize {
    table.rows.first().map_or(0, Vec::len)
}

fn sorted(rows: &[Vec<String>]) -> Vec<Vec<String>> {
    let mut rows = rows.to_vec();
    rows.sort();
    rows
}

fn normalized(columns: &[String]) -> Vec<String> {
    columns
        .iter()
        .map(|c| c.to_lowercase().replace(char::is_whitespace, ""))
        .collect()
}

/// Kata di luar teks ('...'), nama berkutip ("...", `...`, [...]) dan komentar, dalam huruf besar.
/// Kata kunci SQL hanya berlaku kalau ditulis polos, jadi pemeriksaan ini tidak bisa diakali
/// dengan menaruh kata kunci di dalam kutip.
fn bare_words(sql: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut chars = sql.chars().peekable();

    while let Some(c) = chars.next() {
        if c.is_alphanumeric() || c == '_' || c == '$' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            words.push(std::mem::take(&mut word).to_uppercase());
        }
        let closing = match c {
            '\'' => Some('\''),
            '"' => Some('"'),
            '`' => Some('`'),
            '[' => Some(']'),
            '-' if chars.peek() == Some(&'-') => Some('\n'),
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut previous = ' ';
                for c in chars.by_ref() {
                    if previous == '*' && c == '/' {
                        break;
                    }
                    previous = c;
                }
                None
            }
            _ => None,
        };
        if let Some(closing) = closing {
            // Tanda kutip ganda ('it''s') cukup dianggap dua teks berurutan.
            for c in chars.by_ref() {
                if c == closing {
                    break;
                }
            }
        }
    }
    if !word.is_empty() {
        words.push(word.to_uppercase());
    }
    words
}

fn forbidden_keyword(sql: &str) -> Option<&'static str> {
    let words = bare_words(sql);
    FORBIDDEN
        .into_iter()
        .find(|keyword| words.iter().any(|word| word == keyword))
}

fn has_order_by(sql: &str) -> bool {
    bare_words(sql)
        .windows(2)
        .any(|pair| pair[0] == "ORDER" && pair[1] == "BY")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(columns: &[&str], rows: &[&[&str]]) -> SqlTable {
        SqlTable {
            columns: columns.iter().map(|c| c.to_string()).collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|v| v.to_string()).collect())
                .collect(),
        }
    }

    #[test]
    fn keywords_inside_text_or_comments_are_ignored() {
        assert_eq!(
            forbidden_keyword("ATTACH DATABASE 'x.db' AS x"),
            Some("ATTACH")
        );
        assert_eq!(
            forbidden_keyword("pragma table_info(produk)"),
            Some("PRAGMA")
        );
        assert_eq!(forbidden_keyword("vacuum into 'x'"), Some("VACUUM"));
        assert_eq!(
            forbidden_keyword("SELECT 'attach' AS \"pragma\" -- vacuum\n/* detach */"),
            None
        );
        assert_eq!(forbidden_keyword("SELECT nama FROM produk"), None);
    }

    #[test]
    fn finds_order_by_outside_text() {
        assert!(has_order_by("SELECT * FROM produk\nORDER  BY harga"));
        assert!(!has_order_by("SELECT 'order by' FROM produk"));
    }

    #[test]
    fn explains_differences() {
        let want = table(&["nama"], &[&["A"], &["B"]]);
        assert_eq!(compare(&want, &want, true), None);

        let fewer = table(&["nama"], &[&["A"]]);
        assert!(compare(&fewer, &want, false).unwrap().contains("1 baris"));

        let reversed = table(&["nama"], &[&["B"], &["A"]]);
        assert_eq!(compare(&reversed, &want, false), None);
        assert!(
            compare(&reversed, &want, true)
                .unwrap()
                .contains("urutannya")
        );

        let renamed = table(&["NAMA_produk"], &[&["A"], &["B"]]);
        assert!(
            compare(&renamed, &want, true)
                .unwrap()
                .contains("nama kolom")
        );
        let same_name = table(&["NAMA"], &[&["A"], &["B"]]);
        assert_eq!(compare(&same_name, &want, true), None);

        let wider = table(&["nama", "harga"], &[&["A", "1"], &["B", "2"]]);
        assert!(compare(&wider, &want, true).unwrap().contains("2 kolom"));
    }

    /// Setiap latihan SQL: kunci jawaban jalan dan menghasilkan data, kode awal belum lulus.
    #[tokio::test]
    async fn every_exercise_has_working_answer_and_unsolved_starter() {
        let dataset = std::fs::read_to_string(DATASET_FILE).unwrap();
        let exercises: Vec<Exercise> = Exercise::all()
            .await
            .unwrap()
            .into_iter()
            .filter(Exercise::is_sql)
            .collect();
        assert!(!exercises.is_empty());

        for exercise in exercises {
            let reference =
                std::fs::read_to_string(format!("{EXERCISES_DIR}/sql/tests/{}.sql", exercise.id))
                    .unwrap_or_else(|_| panic!("kunci jawaban {} tidak ada", exercise.id));
            let (answer, check) = split_check(&reference);
            let expected = execute(&dataset, answer, check)
                .await
                .unwrap_or_else(|e| panic!("kunci jawaban {} error: {}", exercise.id, e.message));
            assert!(
                !expected.rows.is_empty(),
                "{} menghasilkan 0 baris",
                exercise.id
            );

            let ordered = has_order_by(check.unwrap_or(answer));
            if let Ok(starter) = execute(&dataset, &exercise.starter, check).await {
                assert!(
                    compare(&starter, &expected, ordered).is_some(),
                    "kode awal {} sudah lulus tanpa diubah",
                    exercise.id
                );
            }
        }
    }

    #[tokio::test]
    async fn runs_on_fresh_dataset_and_keeps_last_result() {
        let dataset = "CREATE TABLE t (n INTEGER); INSERT INTO t VALUES (1), (2);";
        let result = execute(
            dataset,
            "INSERT INTO t VALUES (3);\nSELECT n FROM t ORDER BY n",
            None,
        )
        .await
        .unwrap();
        assert_eq!(result, table(&["n"], &[&["1"], &["2"], &["3"]]));

        let checked = execute(
            dataset,
            "DELETE FROM t WHERE n = 1;",
            Some("SELECT COUNT(*) AS jumlah FROM t"),
        )
        .await
        .unwrap();
        assert_eq!(checked, table(&["jumlah"], &[&["1"]]));

        let error = execute(dataset, "SELECT nama FROM t", None)
            .await
            .unwrap_err();
        assert!(error.message.contains("no such column"));
    }

    #[tokio::test]
    async fn stops_endless_queries_and_huge_results() {
        let endless = "WITH RECURSIVE x(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM x) \
                       SELECT COUNT(*) FROM x";
        let error = execute("", endless, None).await.unwrap_err();
        assert!(error.timed_out, "{error:?}");

        let huge =
            "WITH RECURSIVE x(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM x) SELECT n FROM x";
        let error = execute("", huge, None).await.unwrap_err();
        assert!(error.message.contains("lebih dari"), "{error:?}");

        let filler = "CREATE TABLE big (t TEXT);\n\
                      INSERT INTO big WITH RECURSIVE x(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM x LIMIT 100000) \
                      SELECT printf('%.500c', 'x') FROM x;";
        let error = execute("", filler, None).await.unwrap_err();
        assert!(error.message.contains("full"), "{error:?}");
    }
}
