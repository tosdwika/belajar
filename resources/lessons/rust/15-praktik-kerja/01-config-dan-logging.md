# Konfigurasi dan logging

**Intinya:** pengaturan yang berbeda antar komputer (port, alamat database, password) dibaca dari environment variable. Kejadian penting dicatat dengan `tracing`, bukan `println!`.

**Analogi:** `.env` itu kertas catatan yang ditempel di setiap mesin: isinya bisa berbeda di laptop dan di server, tapi mesinnya sama. `tracing` itu kotak hitam pesawat: mencatat apa yang terjadi, kapan, dan seberapa penting.

## Membaca konfigurasi

```rust
struct Config {
    port: u16,
    database_url: String,
}

impl Config {
    fn from_env() -> Result<Self, String> {
        let port = match std::env::var("APP_PORT") {
            Ok(teks) => teks
                .parse()
                .map_err(|_| format!("APP_PORT harus angka 1-65535, isinya: {teks}"))?,
            Err(_) => 8000, // tidak diisi: pakai bawaan
        };
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| String::from("DATABASE_URL wajib diisi"))?;
        Ok(Self { port, database_url })
    }
}

fn main() {
    match Config::from_env() {
        Ok(config) => println!("port {}, db {}", config.port, config.database_url),
        Err(pesan) => eprintln!("konfigurasi salah: {pesan}"),
    }
}
```

- Konfigurasi dibaca **sekali** saat program mulai, lalu dicek. Kalau ada yang salah, program berhenti dengan pesan yang jelas, bukan gagal diam-diam di tengah jalan.
- `.map_err(...)` mengubah error bawaan menjadi pesan yang mudah dipahami.
- File `.env` dibaca dengan crate `dotenvy`. File ini **tidak boleh** di-commit karena berisi rahasia. Yang di-commit adalah `.env.example` tanpa nilai rahasia.

Aplikasi Sinau memakai pola ini di `src/config/app.rs`.

## Logging dengan tracing

```text
cargo add tracing
cargo add tracing-subscriber --features env-filter
```

```rust
use tracing::{info, warn};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!(port = 8000, "server mulai");
    warn!("DATABASE_URL belum diisi, pakai bawaan");
}
```

Jalankan dengan `RUST_LOG=info cargo run` untuk melihat log level info ke atas. Di PowerShell: `$env:RUST_LOG="info"; cargo run`. Levelnya dari paling ramai: `trace`, `debug`, `info`, `warn`, `error`.

## Di Laravel ini seperti...

`std::env::var("APP_PORT")` mirip `env('APP_PORT')`, dan struct `Config` mirip file di folder `config/`. `info!(...)` mirip `Log::info(...)`, dan `RUST_LOG` mirip `LOG_LEVEL`.

## Coba sendiri

[Latihan: Baca port dengan aman](/exercises/m15_01_config)
