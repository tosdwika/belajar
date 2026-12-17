# String itu UTF-8

**Intinya:** teks Rust disimpan dalam UTF-8. Satu huruf bisa memakai lebih dari satu byte, jadi huruf tidak bisa diambil dengan `[0]`.

**Analogi:** bayangkan kalung manik-manik. Ada manik kecil (huruf `a`) dan manik besar (huruf `é` atau emoji). Kalau kamu menghitung "manik ke-1" berdasarkan panjang tali, kamu bisa memotong manik besar jadi dua.

```rust
fn main() {
    let kata = String::from("Résumé");
    println!("byte: {}", kata.len());               // 8, bukan 6
    println!("huruf: {}", kata.chars().count());    // 6

    for huruf in kata.chars() {
        print!("[{huruf}]");
    }
    println!();

    let pertama = kata.chars().next(); // Option<char>
    println!("{pertama:?}");           // Some('R')

    let mut sapaan = String::from("Halo");
    sapaan.push_str(", dunia"); // tambah teks
    sapaan.push('!');           // tambah satu huruf
    println!("{} | {}", sapaan, sapaan.to_uppercase());
}
```

- `.len()` menghitung **byte**, bukan huruf.
- `.chars()` membaca huruf satu per satu dengan benar.
- `.chars().next()` mengambil huruf pertama. Hasilnya `Option`, karena teksnya bisa kosong.
- `.split_whitespace()` memecah teks per kata.

## Di Laravel ini seperti...

Di PHP, `strlen("Résumé")` juga 8, dan kamu perlu `mb_strlen` untuk menghitung huruf. Rust memilih jalan aman: tidak ada akses `[0]` sama sekali, supaya tidak ada huruf yang terpotong.

## Coba sendiri

[Latihan: Inisial nama](/exercises/m05_02_inisial)

## Kalau error

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
```

Teks tidak bisa diambil hurufnya dengan `[0]`. Pakai `.chars()`.
