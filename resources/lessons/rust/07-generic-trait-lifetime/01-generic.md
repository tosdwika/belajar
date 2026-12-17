# Generic

**Intinya:** generic membuat satu fungsi atau struct bisa dipakai untuk banyak tipe. Tipenya ditulis sebagai huruf, biasanya `T`.

**Analogi:** cetakan kue yang sama bisa dipakai untuk adonan cokelat, pandan, atau keju. Bentuknya sama, bahannya beda-beda.

```rust
// T boleh tipe apa saja
struct Kotak<T> {
    isi: T,
}

impl<T> Kotak<T> {
    fn buka(self) -> T {
        self.isi
    }
}

fn main() {
    let angka = Kotak { isi: 42 };
    let teks = Kotak { isi: "halo" };
    println!("{} {}", angka.buka(), teks.buka());
}
```

## Syarat untuk T (trait bound)

Kalau fungsi butuh kemampuan tertentu, misalnya membandingkan dengan `>`, tulis syaratnya:

```rust
fn lebih_besar<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", lebih_besar(3, 7));       // angka bulat
    println!("{}", lebih_besar(2.5, 1.5));   // angka desimal
    println!("{}", lebih_besar('a', 'z'));   // huruf
}
```

`T: PartialOrd` artinya "T boleh tipe apa saja, asal bisa dibandingkan". Tanpa syarat itu, compiler menolak `a > b`, karena tidak semua tipe bisa dibandingkan.

Syarat yang sering dipakai:

- `PartialOrd`: bisa dibandingkan dengan `<` dan `>`.
- `PartialEq`: bisa dibandingkan dengan `==`.
- `Copy`: bisa disalin otomatis seperti angka.
- `Clone`: bisa disalin dengan `.clone()`.
- `std::fmt::Display`: bisa dicetak dengan `{}`.

Kalau syaratnya banyak, gabungkan dengan `+`: `T: PartialOrd + Copy`.

## Di Laravel ini seperti...

PHP tidak punya generic sungguhan. Yang paling mirip adalah anotasi `@template T` di PHPDoc yang dibaca PHPStan. Bedanya, generic Rust diperiksa compiler dan tidak membuat program lebih lambat.

## Coba sendiri

[Latihan: Nilai terbesar](/exercises/m07_01_terbesar)

## Kalau error

```text
error[E0369]: binary operation `>` cannot be applied to type `T`
help: consider restricting type parameter `T` with trait `PartialOrd`
```

Tambahkan syarat yang disarankan `help:` ke `T`.
