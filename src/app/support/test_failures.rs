/// Satu test yang gagal, diambil dari output `cargo test`.
#[derive(Debug, PartialEq)]
pub struct TestFailure {
    pub test: String,
    /// File dan baris tempat test berhenti, misalnya `tests/m05_02_inisial.rs` baris 10.
    pub file: String,
    pub line: usize,
    pub message: String,
    /// Dari `assert_eq!`: `left` = hasil kode siswa, `right` = yang diharapkan.
    /// Semua test latihan menulis hasil kode siswa di kiri.
    pub left: Option<String>,
    pub right: Option<String>,
    /// Potongan kode test di baris itu, diisi runner.
    pub checked_code: Option<String>,
    /// Baris kode siswa tempat program berhenti (misalnya `todo!()`), diisi runner.
    pub answer_line: Option<String>,
}

const ASSERT_EQ_MESSAGE: &str = "assertion `left == right` failed";

impl TestFailure {
    pub fn comparison(&self) -> Option<(&str, &str)> {
        Some((self.left.as_deref()?, self.right.as_deref()?))
    }

    /// Pesan dari test, kecuali pesan bawaan `assert_eq!` yang sudah diganti tabel perbandingan.
    pub fn note(&self) -> Option<&str> {
        match self.message.strip_prefix(ASSERT_EQ_MESSAGE) {
            Some("") => None,
            Some(rest) => Some(rest.trim_start_matches(':').trim()),
            None => Some(self.message.as_str()),
        }
    }

    /// Path dengan garis miring biasa, supaya sama di Windows dan Linux.
    pub fn file_ends_with(&self, suffix: &str) -> bool {
        self.file.replace('\\', "/").ends_with(suffix)
    }
}

/// Membaca bagian `thread '...' panicked at file:baris:kolom:` beserta pesannya.
/// Urutan hasil mengikuti baris di file, karena cargo menjalankan test secara paralel.
pub fn parse(output: &str) -> Vec<TestFailure> {
    let mut failures: Vec<TestFailure> = Vec::new();
    let mut current: Option<TestFailure> = None;

    for line in output.lines() {
        if let Some(failure) = parse_panic_line(line) {
            failures.extend(current.replace(failure));
            continue;
        }
        let Some(failure) = current.as_mut() else {
            continue;
        };
        if line.is_empty() || line.starts_with("note:") || line.starts_with("---- ") {
            failures.extend(current.take());
        } else if let Some(value) = line.strip_prefix("  left: ") {
            failure.left = Some(value.to_string());
        } else if let Some(value) = line.strip_prefix(" right: ") {
            failure.right = Some(value.to_string());
        } else if failure.message.is_empty() {
            failure.message = line.to_string();
        } else {
            failure.message.push('\n');
            failure.message.push_str(line);
        }
    }
    failures.extend(current);

    failures.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    failures
}

/// `thread 'nama_test' (1234) panicked at tests/x.rs:10:5:` (angka dalam kurung bisa tidak ada).
fn parse_panic_line(line: &str) -> Option<TestFailure> {
    let rest = line.strip_prefix("thread '")?;
    let (test, rest) = rest.split_once('\'')?;
    let (_, location) = rest.split_once(" panicked at ")?;
    let mut parts = location.trim_end_matches(':').rsplitn(3, ':');
    let _column = parts.next()?;
    let line_number = parts.next()?.parse().ok()?;
    let file = parts.next()?;

    Some(TestFailure {
        test: test.to_string(),
        file: file.to_string(),
        line: line_number,
        message: String::new(),
        left: None,
        right: None,
        checked_code: None,
        answer_line: None,
    })
}

/// Satu pernyataan Rust yang dimulai di `line` (dihitung dari 1), sampai baris yang diakhiri `;`.
/// Indentasi bersama dibuang supaya enak dibaca.
pub fn statement_at(source: &str, line: usize) -> Option<String> {
    const MAX_LINES: usize = 12;
    let mut lines = Vec::new();
    for text in source.lines().skip(line.checked_sub(1)?).take(MAX_LINES) {
        lines.push(text);
        if text.trim_end().ends_with(';') {
            break;
        }
    }

    let indent = lines
        .iter()
        .filter(|text| !text.trim().is_empty())
        .map(|text| text.len() - text.trim_start().len())
        .min()?;
    Some(
        lines
            .iter()
            .map(|text| text.get(indent..).unwrap_or(text.trim_start()).trim_end())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Output asli cargo test di Windows (Rust 1.100), dengan urutan test acak.
    const OUTPUT: &str = "\
failures:

---- huruf_bukan_inggris_tetap_utuh stdout ----

thread 'huruf_bukan_inggris_tetap_utuh' (11240) panicked at tests\\m05_02_inisial.rs:16:5:
assertion `left == right` failed
  left: \"É\"
 right: \"ÉÑ\"

---- dua_kata_dan_satu_kata stdout ----

thread 'dua_kata_dan_satu_kata' (14084) panicked at tests\\m05_02_inisial.rs:10:5:
assertion `left == right` failed
  left: \"B\"
 right: \"BS\"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- teks_kosong stdout ----

thread 'teks_kosong' panicked at /app/exercises/work/m05_02_inisial.rs:2:5:
not yet implemented


failures:
    dua_kata_dan_satu_kata
";

    #[test]
    fn reads_failures_in_file_order() {
        let failures = parse(OUTPUT);
        assert_eq!(failures.len(), 3);

        let first = &failures[0];
        assert_eq!(first.test, "teks_kosong");
        assert!(first.file_ends_with("work/m05_02_inisial.rs"));
        assert_eq!(first.line, 2);
        assert_eq!(first.comparison(), None);
        assert_eq!(first.note(), Some("not yet implemented"));

        let second = &failures[1];
        assert_eq!(second.test, "dua_kata_dan_satu_kata");
        assert!(second.file_ends_with("tests/m05_02_inisial.rs"));
        assert_eq!(second.line, 10);
        assert_eq!(second.comparison(), Some(("\"B\"", "\"BS\"")));
        assert_eq!(second.note(), None);

        assert_eq!(failures[2].line, 16);
    }

    #[test]
    fn keeps_custom_assert_messages() {
        let output = "thread 't' panicked at tests/a.rs:3:5:\n\
                      assertion `left == right` failed: stok salah\n  left: 1\n right: 2\n";
        let failure = &parse(output)[0];
        assert_eq!(failure.note(), Some("stok salah"));
        assert_eq!(failure.comparison(), Some(("1", "2")));
    }

    #[test]
    fn statement_spans_until_semicolon() {
        let source = "fn t() {\n    assert_eq!(\n        f(),\n        2\n    );\n    x();\n}\n";
        assert_eq!(
            statement_at(source, 2).unwrap(),
            "assert_eq!(\n    f(),\n    2\n);"
        );
        assert_eq!(statement_at(source, 6).unwrap(), "x();");
        assert_eq!(statement_at(source, 0), None);
        assert_eq!(statement_at(source, 99), None);
    }
}
