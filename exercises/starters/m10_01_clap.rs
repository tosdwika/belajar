// # Perintah selesai
//
// Aplikasi todo sudah punya perintah `tambah` dan `daftar`. Tambahkan perintah ketiga:
//
// ```text
// todo selesai 2
// ```
//
// Caranya: tambahkan varian `Selesai { nomor: usize }` ke enum `Perintah`, lengkap dengan komentar `///` sebagai teks bantuan.

use clap::{Parser, Subcommand};

#[derive(Parser, Debug, PartialEq)]
#[command(name = "todo")]
struct Cli {
    #[command(subcommand)]
    perintah: Perintah,
}

#[derive(Subcommand, Debug, PartialEq)]
enum Perintah {
    /// Tambah tugas baru
    Tambah { judul: String },
    /// Tampilkan semua tugas
    Daftar,
}
