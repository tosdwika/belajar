# panic dan Result

**Intinya:** `panic!` menghentikan program. `Result` mengembalikan kabar gagal ke pemanggil supaya bisa ditangani.

**Analogi:** pelayan restoran yang kehabisan menu punya dua pilihan. Pingsan di tempat (`panic!`), atau bilang "maaf, menunya habis" dan membiarkan tamu memilih menu lain (`Result`).

```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa dibagi nol"));
    }
    Ok(a / b)
}

fn main() {
    match bagi(10, 2) {
        Ok(hasil) => println!("hasil {hasil}"),
        Err(pesan) => println!("gagal: {pesan}"),
    }

    match bagi(1, 0) {
        Ok(hasil) => println!("hasil {hasil}"),
        Err(pesan) => println!("gagal: {pesan}"),
    }
}
```

- `Result<T, E>` isinya `Ok(nilai)` kalau berhasil, atau `Err(error)` kalau gagal.
- Pemanggil wajib membuka `Result` dulu, sama seperti `Option`. Error tidak bisa diabaikan diam-diam.

## unwrap dan expect

`.unwrap()` membuka `Result`: kalau `Ok`, ambil isinya. Kalau `Err`, program panik.

```rust
let angka: i32 = "42".parse().unwrap();
let port: u16 = "8000".parse().expect("port harus angka");
```

`expect` sama dengan `unwrap`, tapi pesan paniknya kamu tulis sendiri.

Kapan boleh dipakai:

- **Boleh:** di test, di contoh kode, atau kalau gagal itu memang mustahil.
- **Jangan:** untuk data dari luar (input pengguna, file, jaringan). Data seperti itu bisa salah kapan saja.

## Di Laravel ini seperti...

Di PHP, `intdiv(1, 0)` melempar exception yang bisa lupa di-*catch*. Di Rust, kemungkinan gagal tertulis di tipe hasilnya (`Result`), jadi tidak bisa terlupa.

## Coba sendiri

[Latihan: Pembagian yang aman](/exercises/m06_01_bagi)

## Kalau error

```text
thread 'main' panicked at src/main.rs:2:5:
attempt to divide by zero
```

Ada pembagian dengan nol. Cek pembaginya dulu sebelum membagi.
