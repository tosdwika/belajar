use pulldown_cmark::{Event, Options, Parser, Tag, html};

/// Mengambil judul dari baris `# ...` pertama dan membuang baris itu dari isi,
/// supaya judul tidak tampil dua kali (view sudah menampilkannya sebagai <h1>).
pub fn split_title(markdown: &str) -> (Option<&str>, &str) {
    let trimmed = markdown.trim_start();
    let Some(rest) = trimmed.strip_prefix("# ") else {
        return (None, markdown);
    };
    match rest.split_once('\n') {
        Some((title, body)) => (Some(title.trim()), body),
        None => (Some(rest.trim()), ""),
    }
}

pub fn to_html(markdown: &str) -> String {
    let parser = Parser::new_ext(markdown, Options::ENABLE_TABLES);
    let mut output = String::new();
    html::push_html(&mut output, parser);
    output
}

/// Id latihan dari link Markdown `[...](/exercises/<id>)`, unik dan terurut.
/// Teks biasa atau kode inline yang kebetulan berisi `/exercises/...` tidak dihitung.
pub fn exercise_links(markdown: &str) -> Vec<String> {
    let mut ids: Vec<String> = Parser::new_ext(markdown, Options::ENABLE_TABLES)
        .filter_map(|event| match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                let id = dest_url.strip_prefix("/exercises/")?;
                let valid =
                    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                valid.then(|| id.to_string())
            }
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_title_takes_first_heading_and_removes_it() {
        assert_eq!(
            split_title("# Halo\n\nIsi pelajaran"),
            (Some("Halo"), "\nIsi pelajaran")
        );
        assert_eq!(split_title("\n# Halo  \r\nIsi"), (Some("Halo"), "Isi"));
        assert_eq!(split_title("# Hanya judul"), (Some("Hanya judul"), ""));
    }

    #[test]
    fn split_title_without_heading_keeps_body() {
        assert_eq!(split_title("Tanpa judul"), (None, "Tanpa judul"));
        assert_eq!(split_title("## Bukan h1"), (None, "## Bukan h1"));
    }

    #[test]
    fn renders_code_block() {
        let html = to_html("```rust\nfn main() {}\n```");
        assert!(html.contains("<pre><code class=\"language-rust\">fn main() {}"));
    }

    #[test]
    fn finds_only_real_exercise_links() {
        let body = "[A](/exercises/m00_01_a). Lagi: [A](/exercises/m00_01_a), [B](/exercises/m00_02_b)\n\n\
            Bukan link: `POST /exercises/{id}/check`, `views/exercises/show.html`, /exercises/teks.";
        assert_eq!(exercise_links(body), vec!["m00_01_a", "m00_02_b"]);
        assert!(exercise_links("[x](/exercises/m00_01?a=1) [y](/exercises/)").is_empty());
    }
}
