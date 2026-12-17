# Operator ?

**Intinya:** tanda `?` di belakang `Result` artinya: kalau berhasil, ambil isinya. Kalau gagal, langsung kembalikan error-nya ke pemanggil.

**Analogi:** satpam di setiap pintu. Kalau tamunya punya undangan (`Ok`), silakan masuk. Kalau tidak (`Err`), tamu diantar keluar saat itu juga, tidak perlu lanjut ke pintu berikutnya.

```rust
use std::num::ParseIntError;

fn total_dari_teks(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?; // gagal? langsung return Err
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", total_dari_teks("2", " 3 ")); // Ok(5)
    println!("{:?}", total_dari_teks("2", "tiga")); // Err(...)
}
```

Tanpa `?`, setiap baris harus ditulis dengan `match`. Dengan `?`, kodenya pendek tapi tetap aman.

Syaratnya: `?` hanya bisa dipakai di fungsi yang hasilnya juga `Result` (atau `Option`).

## main juga boleh mengembalikan Result

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let umur: u8 = "25".parse()?;
    println!("umur {umur}");
    Ok(())
}
```

Kalau ada error, program berhenti dan mencetak error-nya. `()` artinya "tidak ada nilai yang dikembalikan".

## Di Laravel ini seperti...

Di PHP, exception otomatis naik ke atas sampai ada yang menangkap. Di Rust, `?` yang mengoper error ke atas, dan tandanya kelihatan jelas di setiap baris yang bisa gagal.

## Coba sendiri

[Latihan: Baca umur](/exercises/m06_02_baca_umur)

## Kalau error

```text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Ada `.unwrap()` yang bertemu `Err`. Ganti dengan `?` supaya error-nya dikembalikan, bukan membuat panik.
