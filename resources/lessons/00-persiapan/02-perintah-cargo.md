# Perintah Cargo sehari-hari

**Intinya:** empat perintah ini akan kamu pakai hampir setiap hari: `check`, `run`, `fmt`, dan `clippy`.

**Analogi:** Cargo itu asisten dapur. Kamu tinggal bilang "cek resepnya", "masak sekarang", "rapikan meja", atau "kasih saran", dan dia yang mengerjakan.

## `cargo check`: cek tanpa menjalankan

```text
cargo check
```

Cargo memeriksa apakah kodenya bisa di-compile, tapi tidak membuat program. Hasilnya lebih cepat dari `cargo run`, jadi cocok dipakai sambil menulis kode.

Kalau tidak ada masalah, baris terakhirnya `Finished`.

## `cargo run`: compile lalu jalankan

```text
cargo run
```

Ini yang kamu pakai di pelajaran sebelumnya. Kalau kodenya error, program tidak jalan dan pesan error ditampilkan.

## `cargo fmt`: merapikan kode

Kode yang spasinya berantakan:

```rust
fn main() {
let  x = 5;
    println!("{}", x);
}
```

Setelah `cargo fmt`, file langsung dirapikan:

```rust
fn main() {
    let x = 5;
    println!("{}", x);
}
```

`cargo fmt` tidak mencetak apa-apa kalau berhasil. Cek saja filenya.

## `cargo clippy`: minta saran

Clippy membaca kodemu dan memberi saran supaya lebih rapi atau lebih jelas. Contoh kode:

```rust
fn main() {
    let v = vec![1, 2, 3];
    if v.len() == 0 {
        println!("kosong");
    }
}
```

Clippy akan bilang:

```text
warning: length comparison to zero
 --> src\main.rs:3:8
  |
3 |     if v.len() == 0 {
  |        ^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `v.is_empty()`
```

Artinya: daripada mengecek panjangnya nol, pakai `v.is_empty()` yang lebih mudah dibaca. Ini `warning`, bukan `error`, jadi program tetap bisa jalan. Tapi biasakan mengikuti sarannya.

## Di Laravel ini seperti...

| Rust | Laravel |
|---|---|
| `cargo run` | `php artisan serve` |
| `cargo fmt` | Laravel Pint |
| `cargo clippy` | Larastan / PHPStan |
| `cargo add nama` | `composer require nama` |

## Coba sendiri

[Latihan: Cari titik koma yang hilang](/exercises/m00_02_titik_koma). Klik **Cek jawaban** dulu sebelum mengubah apa pun, lalu baca pesan errornya.
