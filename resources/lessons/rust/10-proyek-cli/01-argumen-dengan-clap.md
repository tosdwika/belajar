# Membaca argumen dengan clap

**Intinya:** `clap` mengubah perintah di terminal (`todo tambah "beli susu"`) menjadi struct dan enum Rust, lengkap dengan pesan bantuan otomatis.

**Analogi:** clap itu resepsionis. Dia membaca formulir yang diisi tamu, memastikan kolomnya benar, lalu menyerahkan data yang sudah rapi ke kamu.

```text
cargo new todo
cd todo
cargo add clap --features derive
```

```rust
use clap::{Parser, Subcommand};

/// Catatan tugas sederhana di terminal.
#[derive(Parser)]
#[command(name = "todo")]
struct Cli {
    #[command(subcommand)]
    perintah: Perintah,
}

#[derive(Subcommand)]
enum Perintah {
    /// Tambah tugas baru
    Tambah { judul: String },
    /// Tampilkan semua tugas
    Daftar,
}

fn main() {
    let cli = Cli::parse(); // baca argumen; kalau salah, clap mencetak bantuan lalu keluar
    match cli.perintah {
        Perintah::Tambah { judul } => println!("menambah: {judul}"),
        Perintah::Daftar => println!("menampilkan daftar"),
    }
}
```

Cara memakainya:

```text
cargo run -- tambah "beli susu"
cargo run -- daftar
cargo run -- --help
```

- Tanda `--` setelah `cargo run` artinya "argumen setelah ini untuk programku, bukan untuk cargo".
- Komentar `///` di atas varian otomatis jadi teks bantuan di `--help`.
- Nama varian `Tambah` otomatis jadi perintah huruf kecil `tambah`.
- Kolom bertipe angka (misalnya `nomor: usize`) otomatis dicek. Kalau pengguna mengetik huruf, clap menolak dengan pesan yang jelas.

Untuk test, pakai `Cli::try_parse_from(["todo", "tambah", "beli susu"])`. Hasilnya `Result`, jadi tidak keluar dari program saat argumennya salah.

## Di Laravel ini seperti...

Mirip membuat Artisan command dengan `protected $signature = 'todo:tambah {judul}';`. Bedanya, di Rust bentuk perintahnya ditulis sebagai enum, dan compiler memastikan semua perintah ditangani di `match`.

## Coba sendiri

[Latihan: Perintah selesai](/exercises/m10_01_clap)
