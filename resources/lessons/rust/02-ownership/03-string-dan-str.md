# String dan &str

**Intinya:** `String` adalah teks milik sendiri. `&str` adalah pinjaman sepotong teks.

**Analogi:** `String` itu buku tulis milikmu, bisa ditambah halamannya. `&str` itu fotokopi beberapa halaman: bisa dibaca, tidak bisa ditambah.

```rust
fn main() {
    let milik: String = String::from("Halo dunia"); // teks milik sendiri
    let literal: &str = "Halo";                     // teks di dalam kode selalu &str
    let potongan: &str = &milik[0..4];              // pinjam huruf ke-0 sampai ke-3
    println!("{milik} | {literal} | {potongan}");
}
```

`&milik[0..4]` disebut *slice*: meminjam sebagian, bukan menyalin. Hal yang sama berlaku untuk array: `&angka[1..3]` bertipe `&[i32]`.

## Aturan praktis untuk parameter

Kalau fungsimu hanya membaca teks, pakai `&str`:

```rust
fn sapa(nama: &str) -> String {
    format!("Halo, {nama}")
}

fn main() {
    let dari_input = String::from("Ani");
    println!("{}", sapa(&dari_input)); // &String otomatis jadi &str
    println!("{}", sapa("Budi"));      // literal sudah &str
}
```

Dengan `&str`, fungsi bisa menerima `String` (dipinjam dengan `&`) maupun teks literal. Kalau parameternya `&String`, teks literal ditolak.

## Di Laravel ini seperti...

PHP hanya punya satu jenis string. Rust membedakan "punya sendiri" dan "pinjam", supaya jelas siapa yang bertanggung jawab membuang teksnya.

## Coba sendiri

[Latihan: Terima semua jenis teks](/exercises/m02_03_str)

## Kalau error

```text
error[E0308]: mismatched types
  |     sapa("Budi")
  |          ^^^^^^ expected `&String`, found `&str`
```

Ganti tipe parameter fungsinya jadi `&str`.
