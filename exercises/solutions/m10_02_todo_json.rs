use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Tugas {
    judul: String,
    selesai: bool,
}

fn simpan(daftar: &[Tugas]) -> Result<String, serde_json::Error> {
    serde_json::to_string(daftar)
}

fn muat(json: &str) -> Result<Vec<Tugas>, serde_json::Error> {
    serde_json::from_str(json)
}

fn hapus(daftar: &mut Vec<Tugas>, nomor: usize) -> Option<Tugas> {
    if nomor == 0 || nomor > daftar.len() {
        return None;
    }
    Some(daftar.remove(nomor - 1))
}
