# Crate, package, dan dependency

**Intinya:** *crate* adalah satu unit kode yang di-compile. *Package* adalah folder dengan `Cargo.toml` yang berisi satu atau beberapa crate.

**Analogi:** package itu kardus pindahan. Di dalamnya ada barang (crate). Label kardus (`Cargo.toml`) mencatat isi dan barang pinjaman dari tetangga (dependency).

## Dua jenis crate

- **Binary crate**: punya `src/main.rs` dan fungsi `main`. Hasilnya program yang bisa dijalankan.
- **Library crate**: punya `src/lib.rs`. Isinya kode untuk dipakai crate lain, tidak bisa dijalankan sendiri.

Satu package boleh punya keduanya. Folder `exercises/` di aplikasi ini adalah library crate, dan setiap latihan ada di folder `tests/`.

## Menambah library

Library Rust disebut crate dan dikumpulkan di [crates.io](https://crates.io). Dokumentasinya otomatis ada di [docs.rs](https://docs.rs).

```text
cargo add serde --features derive
```

Perintah itu menambah baris ini ke `Cargo.toml`:

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
```

- `features` menyalakan bagian tambahan dari sebuah crate. Yang tidak dipakai tidak ikut di-compile.
- `Cargo.lock` mencatat versi persis yang dipakai. Untuk aplikasi, file ini ikut di-commit supaya semua orang memakai versi yang sama.

## Workspace (sekilas)

Kalau proyek tumbuh jadi beberapa package (misalnya `api`, `worker`, dan `shared`), gabungkan dalam satu *workspace*. Semua package memakai satu folder `target` dan satu `Cargo.lock`.

```toml
[workspace]
members = ["api", "worker", "shared"]
```

## Di Laravel ini seperti...

| Rust | Laravel/PHP |
|---|---|
| `Cargo.toml` | `composer.json` |
| `Cargo.lock` | `composer.lock` |
| `cargo add` | `composer require` |
| crates.io | Packagist |
| features | tidak ada padanan langsung, mirip paket opsional |

## Coba sendiri

Pelajaran ini tidak punya latihan otomatis. Coba langsung di terminal: buat proyek dengan `cargo new coba`, jalankan `cargo add rand`, lalu buka `Cargo.toml` dan lihat baris yang bertambah.
