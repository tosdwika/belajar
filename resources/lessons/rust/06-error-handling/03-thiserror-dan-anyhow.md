# Error buatan sendiri: thiserror dan anyhow

**Intinya:** untuk library, buat enum error sendiri dengan `thiserror`. Untuk aplikasi, kumpulkan semua jenis error dengan `anyhow`.

**Analogi:** `thiserror` itu formulir keluhan dengan pilihan yang jelas: "barang rusak", "barang terlambat". `anyhow` itu kotak saran: semua keluhan diterima, dicatat, lalu dilaporkan.

## thiserror: daftar error yang jelas

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum TokoError {
    #[error("produk {0} tidak ditemukan")]
    TidakDitemukan(u32),

    #[error("stok kurang: sisa {sisa}")]
    StokKurang { sisa: u32 },
}
```

- `#[error("...")]` adalah pesan yang muncul saat error dicetak. `{0}` dan `{sisa}` diisi dari data variannya.
- Pemanggil bisa memakai `match` untuk menangani setiap jenis error dengan cara berbeda.
- Tambahkan dengan `cargo add thiserror`.

## anyhow: untuk aplikasi

```rust
use anyhow::Context;

fn baca_port(teks: &str) -> anyhow::Result<u16> {
    let port = teks
        .parse()
        .with_context(|| format!("APP_PORT harus angka, isinya: {teks}"))?;
    Ok(port)
}
```

- `anyhow::Result<T>` bisa menampung error jenis apa saja.
- `.context(...)` atau `.with_context(...)` menambahkan keterangan, supaya pesan error-nya mudah dipahami.

Aplikasi Sinau memakai keduanya: `anyhow` di `src/main.rs` dan `src/config/app.rs`, lalu `src/app/error.rs` mengubah error apa pun menjadi halaman error 500.

## Di Laravel ini seperti...

`thiserror` mirip membuat class exception sendiri (`class StokKurang extends Exception`). `anyhow` mirip handler di `bootstrap/app.php` yang menangkap semua exception lalu mencatatnya.

## Coba sendiri

[Latihan: Error stok](/exercises/m06_03_stok_error)

## Kalau error

```text
error: missing #[error("...")] display attribute
```

Setiap varian enum yang memakai `thiserror` wajib punya `#[error("...")]`.
