use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

/// Isi folder diurutkan berdasarkan nama. Folder yang belum ada dianggap kosong, bukan error.
pub async fn sorted_entries(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut reader = match tokio::fs::read_dir(dir).await {
        Ok(reader) => reader,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error).context(format!("membaca folder {}", dir.display())),
    };

    let mut paths = Vec::new();
    while let Some(entry) = reader.next_entry().await? {
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

pub fn file_stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|ext| ext == extension)
}
