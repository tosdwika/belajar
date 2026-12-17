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
    /// Tandai tugas nomor sekian sebagai selesai
    Selesai { nomor: usize },
}
