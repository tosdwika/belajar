# Lifetime

**Intinya:** lifetime adalah cara Rust memastikan pinjaman (`&`) tidak dipakai lebih lama dari umur pemiliknya.

**Analogi:** kamu meminjam buku perpustakaan. Kamu tidak boleh terus memegang buku itu setelah perpustakaannya tutup permanen.

Biasanya Rust menebak sendiri lifetime-nya. Kamu baru perlu menulisnya saat Rust bingung, misalnya fungsi menerima dua pinjaman dan mengembalikan salah satunya:

```rust
fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let pertama = String::from("rambutan");
    let kedua = String::from("apel");
    println!("{}", terpanjang(&pertama, &kedua));
}
```

`'a` (dibaca "lifetime a") adalah label, bukan nilai. Artinya: "hasil fungsi ini berlaku selama kedua pinjaman `a` dan `b` masih berlaku". Fungsinya sendiri tetap sama, hanya ditambah label.

## Yang dicegah lifetime

```rust
let hasil;
{
    let sementara = String::from("pendek sekali");
    hasil = terpanjang(&sementara, "x");
} // sementara dibuang di sini
// println!("{hasil}"); // error E0597: hasil meminjam sesuatu yang sudah dibuang
```

Di bahasa lain, kode seperti ini bisa membaca memori yang sudah dibuang. Di Rust, compiler menolaknya sebelum program jalan.

## Kapan harus menulis lifetime?

Jarang. Kebanyakan fungsi tidak butuh, karena Rust punya aturan tebakan otomatis. Kamu perlu menulisnya kalau:

- fungsi mengembalikan pinjaman dan menerima lebih dari satu pinjaman, atau
- struct menyimpan pinjaman: `struct Potongan<'a> { teks: &'a str }`.

Kalau bingung, ikuti saja saran `help:` dari compiler.

## Di Laravel ini seperti...

PHP tidak punya padanannya, karena memori diurus garbage collector. Lifetime adalah harga kecil yang dibayar Rust supaya tidak perlu garbage collector.

## Coba sendiri

[Latihan: Teks terpanjang](/exercises/m07_03_terpanjang)

## Kalau error

```text
error[E0106]: missing lifetime specifier
help: consider introducing a named lifetime parameter
```

Tambahkan `<'a>` setelah nama fungsi, lalu `'a` di setiap `&` yang disebut di saran `help:`.
