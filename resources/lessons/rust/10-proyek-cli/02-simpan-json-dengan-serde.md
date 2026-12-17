# Menyimpan data ke JSON dengan serde

**Intinya:** `serde` mengubah struct Rust menjadi JSON dan sebaliknya. `serde_json` adalah penerjemah khusus JSON-nya.

**Analogi:** serde itu mesin pengepak. Barang (struct) dimasukkan ke kardus (teks JSON) supaya bisa disimpan di gudang (file). Saat butuh, kardusnya dibongkar lagi menjadi barang semula.

```text
cargo add serde --features derive
cargo add serde_json
```

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Tugas {
    judul: String,
    selesai: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let daftar = vec![Tugas { judul: String::from("beli susu"), selesai: false }];

    let json = serde_json::to_string_pretty(&daftar)?; // struct ke JSON
    println!("{json}");

    let kembali: Vec<Tugas> = serde_json::from_str(&json)?; // JSON ke struct
    println!("{kembali:?}");
    Ok(())
}
```

- `Serialize` = bisa diubah jadi JSON. `Deserialize` = bisa dibaca dari JSON.
- `from_str` mengembalikan `Result`, karena JSON-nya bisa rusak atau kolomnya tidak cocok.
- Tipe tujuan wajib ditulis (`Vec<Tugas>`), supaya serde tahu bentuk yang diharapkan.

## Membaca dan menulis file

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    fs::write("tugas.json", "[]")?;            // tulis (menimpa isi lama)
    let isi = fs::read_to_string("tugas.json")?; // baca semua isi
    println!("{isi}");
    Ok(())
}
```

Kalau file belum ada, `read_to_string` mengembalikan error `NotFound`. Untuk aplikasi todo, anggap saja daftarnya masih kosong.

## Menggabungkan semuanya

Rangkaian program todo yang lengkap:

1. Baca perintah dengan `Cli::parse()` (pelajaran sebelumnya).
2. Baca `tugas.json`, ubah jadi `Vec<Tugas>`. Kalau file belum ada, mulai dari daftar kosong.
3. Jalankan perintahnya: `push` untuk tambah, cetak untuk daftar, ubah `selesai` untuk selesai, `remove` untuk hapus.
4. Ubah lagi daftar menjadi JSON, lalu tulis ke `tugas.json`.

Kalau kamu sedang belajar di jalur ini, coba tulis programnya sendiri dengan `cargo new todo`. Latihan di bawah mengetes bagian simpan, muat, dan hapus.

## Di Laravel ini seperti...

`serde_json::to_string` mirip `json_encode`, dan `from_str` mirip `json_decode`. Bedanya, hasil `from_str` langsung berupa struct yang sudah dicek tipenya, bukan array bebas.

## Coba sendiri

[Latihan: Muat dan hapus tugas](/exercises/m10_02_todo_json)

## Kalau error

```text
removal index (is 2) should be < len (is 2)
```

Urutan yang diminta melewati panjang daftar. Cek dulu nomornya sebelum memanggil `remove`.
