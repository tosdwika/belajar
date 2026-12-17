# Pool koneksi dan migration

**Intinya:** *pool* adalah kumpulan koneksi database yang dipakai bergantian. *Migration* adalah file SQL berurutan yang membangun struktur tabel.

**Analogi:** pool itu deretan kasir di bank. Nasabah (request) tidak perlu membuka kasir baru setiap datang, cukup antre di kasir yang kosong. Migration itu buku catatan renovasi: setiap perubahan rumah ditulis berurutan, supaya rumah lain bisa direnovasi persis sama.

```text
cargo add sqlx --features runtime-tokio,sqlite,migrate,macros
cargo add tokio --features full
cargo add dotenvy anyhow
```

`.env`:

```text
DATABASE_URL=sqlite://database/toko.sqlite?mode=rwc
```

`?mode=rwc` artinya file database dibuat otomatis kalau belum ada. Untuk PostgreSQL, isinya seperti `postgres://user:password@localhost/toko`, dan fitur `sqlite` diganti `postgres`.

## Membuat migration

Pasang alat bantunya sekali saja:

```text
cargo install sqlx-cli --no-default-features --features sqlite,postgres
sqlx migrate add create_products_table
```

Perintah kedua membuat file `migrations/<waktu>_create_products_table.sql`. Isi dengan SQL:

```sql
CREATE TABLE products (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nama TEXT NOT NULL,
    harga INTEGER NOT NULL
);
```

Lalu jalankan dengan `sqlx migrate run`.

## Menjalankan migration dari kode

Supaya pengguna aplikasimu tidak perlu `sqlx-cli`, migration bisa ditanam ke dalam program:

```rust
use sqlx::sqlite::SqlitePoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL")?;

    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?; // jalankan yang belum pernah jalan
    println!("database siap");
    Ok(())
}
```

SQLx mencatat migration yang sudah jalan di tabel `_sqlx_migrations`, jadi menjalankannya berkali-kali tetap aman.

Aplikasi Sinau memakai cara ini di `src/main.rs`, dengan folder `database/migrations/`.

## Di Laravel ini seperti...

| Laravel | SQLx |
|---|---|
| `DB_CONNECTION`, `DB_DATABASE` di `.env` | `DATABASE_URL` |
| `php artisan make:migration` | `sqlx migrate add` |
| `php artisan migrate` | `sqlx migrate run` atau `sqlx::migrate!()` |
| tabel `migrations` | tabel `_sqlx_migrations` |

Bedanya, migration SQLx ditulis dalam SQL biasa, bukan Schema Builder PHP.

## Coba sendiri

Pelajaran ini tidak punya latihan otomatis. Latihan query ada di pelajaran berikutnya.
