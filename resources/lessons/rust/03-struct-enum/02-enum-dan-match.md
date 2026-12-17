# Enum dan match

**Intinya:** `enum` adalah daftar kemungkinan. `match` memeriksa kemungkinan mana yang sedang terjadi.

**Analogi:** lampu lalu lintas hanya punya tiga kemungkinan: merah, kuning, hijau. Pengemudi melihat lampunya, lalu memilih tindakan untuk masing-masing warna.

```rust
enum StatusPesanan {
    Baru,
    Dikirim { kurir: String }, // varian boleh membawa data
    Selesai,
    Batal(String),             // alasan pembatalan
}

fn keterangan(status: &StatusPesanan) -> String {
    match status {
        StatusPesanan::Baru => String::from("Menunggu diproses"),
        StatusPesanan::Dikirim { kurir } => format!("Dalam perjalanan bersama {kurir}"),
        StatusPesanan::Selesai => String::from("Sudah diterima"),
        StatusPesanan::Batal(alasan) => format!("Dibatalkan: {alasan}"),
    }
}

fn main() {
    let status = StatusPesanan::Dikirim { kurir: String::from("JNE") };
    println!("{}", keterangan(&status));
    println!("{}", keterangan(&StatusPesanan::Batal(String::from("stok habis"))));
}
```

## match harus lengkap

`match` wajib menangani **semua** varian. Kalau ada satu yang terlewat, program tidak bisa di-compile. Ini menyelamatkanmu saat menambah varian baru: compiler menunjukkan semua tempat yang perlu diperbarui.

Kalau sisanya mau diperlakukan sama, pakai `_`:

```rust
let nilai = 7;
let teks = match nilai {
    10 => "sempurna",
    7..=9 => "bagus",
    _ => "terus belajar",
};
```

## Di Laravel ini seperti...

PHP 8.1 punya `enum` dan ekspresi `match`. Bedanya, enum Rust bisa membawa data berbeda di setiap varian (`Dikirim` membawa nama kurir, `Batal` membawa alasan).

## Coba sendiri

[Latihan: Status pesanan](/exercises/m03_02_status)

## Kalau error

```text
error[E0004]: non-exhaustive patterns: `&StatusPesanan::Batal(_)` not covered
```

Ada varian yang belum ditangani di `match`. Tambahkan cabangnya.
