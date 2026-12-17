# Halo, dunia!

**Intinya:** program Rust paling kecil cukup berisi satu fungsi bernama `main`.

**Analogi:** `main` itu pintu depan rumah. Setiap kali program dijalankan, komputer selalu masuk lewat pintu ini dulu.

## Buat proyek baru

Buka terminal, lalu ketik:

```text
cargo new halo
cd halo
cargo run
```

Cargo membuat folder `halo` seperti ini:

```text
halo/
├── .gitignore    daftar file yang tidak ikut ke git
├── Cargo.toml    nama proyek dan daftar library yang dipakai
└── src/
    └── main.rs   kode programmu
```

`cargo run` lalu mencetak `Hello, world!`. Kode itu sudah disiapkan Cargo.

## Ubah jadi bahasa Indonesia

Buka `src/main.rs`, ganti isinya:

```rust
fn main() {
    println!("Halo, dunia!");
}
```

Jalankan `cargo run` lagi. Sekarang yang tercetak `Halo, dunia!`.

- `fn` artinya "fungsi".
- `main` adalah fungsi yang dijalankan pertama kali.
- `println!` mencetak teks ke layar lalu pindah baris. Tanda `!` artinya ini *macro*, bukan fungsi biasa. Untuk sekarang cukup ingat: `println!` selalu pakai `!`.
- Setiap perintah diakhiri titik koma `;`.

## Coba sendiri

[Latihan: Ubah sapaan](/exercises/m00_01_sapaan)

## Di Laravel ini seperti...

`cargo new` mirip `composer create-project`, dan `Cargo.toml` mirip `composer.json`.

`cargo run` mirip `php artisan serve` karena sama-sama menjalankan program. Bedanya, Rust di-*compile* dulu menjadi program `.exe` (di Windows letaknya `target\debug\halo.exe`), baru dijalankan.

## Kalau error

**Lupa titik koma:**

```text
error: expected `;`, found `println`
 --> src/main.rs:2:21
  |
2 |     println!("Halo")
  |                     ^ help: add `;` here
```

Baca baris `-->`: artinya file `src/main.rs`, baris 2, kolom 21. Tanda `^` menunjuk tempat yang salah, dan `help:` memberi tahu cara memperbaikinya.

**Salah ketik nama:**

```text
error: cannot find macro `prinln` in this scope
```

Compiler biasanya ikut menyarankan nama yang benar: `help: a macro with a similar name exists`.

Pesan error Rust memang panjang, tapi isinya membantu. Biasakan membacanya dari atas ke bawah.
