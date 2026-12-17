# Closure

**Intinya:** closure adalah fungsi kecil tanpa nama yang bisa disimpan di variabel dan bisa memakai variabel di sekitarnya.

**Analogi:** catatan tempel berisi instruksi singkat, misalnya "kalikan dengan kurs hari ini". Kurs hari ini ditulis di papan dekat catatan itu, dan catatannya ikut membaca papan tersebut.

```rust
fn main() {
    let tambah_satu = |x: i32| x + 1;
    println!("{}", tambah_satu(4)); // 5

    let kurs = 16_000;
    let ke_rupiah = |dolar: u32| dolar * kurs; // memakai kurs dari luar
    println!("{}", ke_rupiah(3));

    let mut hitungan = 0;
    let mut klik = || hitungan += 1; // closure yang mengubah variabel luar
    klik();
    klik();
    println!("diklik {hitungan} kali");
}
```

- Parameter ditulis di antara `| |`.
- Tipe parameter boleh tidak ditulis kalau Rust bisa menebaknya.
- Closure yang mengubah variabel luar harus disimpan dengan `let mut`.

## move: bawa variabelnya sekalian

Kalau closure dipakai setelah fungsi pembuatnya selesai, tulis `move` supaya variabelnya ikut dibawa, bukan dipinjam:

```rust
fn buat_penyapa(nama: String) -> impl Fn() -> String {
    move || format!("Halo, {nama}")
}

fn main() {
    let sapa = buat_penyapa(String::from("Rani"));
    println!("{}", sapa());
}
```

`impl Fn() -> String` artinya "sesuatu yang bisa dipanggil tanpa parameter dan menghasilkan `String`".

Sejak Rust 1.85 juga ada closure async (`async || { ... }`), yang dipakai bersama Tokio di modul 12.

## Di Laravel ini seperti...

Closure Rust mirip arrow function PHP: `fn($x) => $x + 1`. `move` mirip `function () use ($nama) { ... }`, karena variabelnya dibawa masuk ke dalam fungsi.

## Coba sendiri

[Latihan: Pabrik pengali](/exercises/m09_01_pengali)

## Kalau error

```text
error[E0373]: closure may outlive the current function, but it borrows `n`
help: to force the closure to take ownership of `n`, use the `move` keyword
```

Tambahkan `move` di depan closure.
