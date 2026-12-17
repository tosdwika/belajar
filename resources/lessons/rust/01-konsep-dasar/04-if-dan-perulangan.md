# If dan perulangan

**Intinya:** `if` memilih jalan, `loop`, `while`, dan `for` mengulang pekerjaan.

**Analogi:** `if` itu persimpangan jalan. `for` itu membagikan permen ke setiap anak di barisan, satu per satu sampai habis.

## if

```rust
fn main() {
    let nilai = 80;
    if nilai >= 75 {
        println!("lulus");
    } else if nilai >= 60 {
        println!("remedial");
    } else {
        println!("ulang");
    }

    // if juga bisa menghasilkan nilai
    let status = if nilai >= 75 { "lulus" } else { "belum" };
    println!("{status}");
}
```

Syaratnya harus `bool`. Menulis `if nilai { ... }` itu error, berbeda dengan PHP.

## for

```rust
fn main() {
    for angka in 1..=3 {
        println!("hitungan {angka}"); // 1, 2, 3
    }

    let belanja = [12_000, 5_000, 8_000];
    let mut total = 0;
    for harga in belanja {
        total += harga;
    }
    println!("total {total}");
}
```

- `1..=3` artinya 1 sampai 3. `1..3` artinya 1 sampai 2 (angka terakhir tidak ikut).
- `%` adalah sisa bagi. `10 % 3` hasilnya `1`. Dipakai untuk mengecek kelipatan: `n % 3 == 0`.

## while dan loop

```rust
fn main() {
    let mut sisa = 3;
    while sisa > 0 {
        println!("{sisa}...");
        sisa -= 1;
    }

    let mut coba = 0;
    let hasil = loop {
        coba += 1;
        if coba == 4 {
            break coba * 10; // loop berhenti dan menghasilkan nilai
        }
    };
    println!("hasil {hasil}");
}
```

`loop` berulang terus sampai bertemu `break`.

## Di Laravel ini seperti...

`foreach ($belanja as $harga)` sama dengan `for harga in belanja`. `range(1, 3)` mirip `1..=3`.

## Coba sendiri

- [Latihan: FizzBuzz](/exercises/m01_04_fizzbuzz)
- [Latihan: Total belanja](/exercises/m01_05_total_belanja)

## Kalau error

```text
error[E0308]: mismatched types
  |     if nilai {
  |        ^^^^^ expected `bool`, found integer
```

Syarat `if` harus perbandingan, misalnya `if nilai > 0`.
