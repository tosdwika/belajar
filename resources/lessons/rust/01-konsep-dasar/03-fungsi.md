# Fungsi

**Intinya:** fungsi adalah resep. Bahannya parameter, hasilnya nilai kembalian.

**Analogi:** resep "jus" menerima buah, lalu menghasilkan segelas jus. Kamu cukup memanggil resepnya, tidak perlu menulis ulang caranya.

```rust
fn luas_persegi(sisi: u32) -> u32 {
    sisi * sisi // baris terakhir tanpa ; adalah hasilnya
}

fn main() {
    let luas = luas_persegi(4);
    println!("luas = {luas}");
}
```

- Tipe parameter wajib ditulis: `sisi: u32`.
- Tipe hasil ditulis setelah `->`.
- Baris terakhir **tanpa titik koma** otomatis jadi hasil fungsi. Tidak perlu `return`.
- `return` tetap boleh dipakai untuk keluar lebih awal di tengah fungsi.

## Jebakan titik koma

```rust
fn luas_persegi(sisi: u32) -> u32 {
    sisi * sisi; // dengan ; baris ini tidak lagi jadi hasil
}
```

Dengan titik koma, fungsi ini tidak mengembalikan apa-apa (tipe `()`, artinya "kosong"), padahal janjinya `u32`. Compiler langsung menegur.

## Di Laravel ini seperti...

```php
function luasPersegi(int $sisi): int {
    return $sisi * $sisi;
}
```

Bedanya hanya `return` yang di Rust boleh dihilangkan di baris terakhir.

## Coba sendiri

[Latihan: Celsius ke Fahrenheit](/exercises/m01_03_suhu)

## Kalau error

```text
error[E0308]: mismatched types
  |     ^^^ expected `f64`, found `()`
help: remove this semicolon to return this value
```

Hapus titik koma di baris terakhir fungsi.
