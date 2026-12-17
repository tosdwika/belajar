// # Muat dan hapus tugas
//
// Lengkapi aplikasi todo:
//
// 1. `muat`: ubah teks JSON menjadi `Vec<Tugas>` dengan `serde_json::from_str`.
// 2. `hapus`: buang tugas nomor sekian. Nomor dihitung mulai dari **1**, seperti yang dilihat pengguna. Kembalikan tugas yang dihapus, atau `None` kalau nomornya tidak ada. Jangan sampai panik.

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
    todo!("pakai serde_json::from_str")
}

fn hapus(daftar: &mut Vec<Tugas>, nomor: usize) -> Option<Tugas> {
    Some(daftar.remove(nomor))
}
