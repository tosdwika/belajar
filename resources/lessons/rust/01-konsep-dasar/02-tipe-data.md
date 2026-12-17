# Tipe data

**Intinya:** setiap nilai di Rust punya tipe, dan tipenya tidak bisa berubah.

**Analogi:** tipe itu bentuk kotaknya. Kotak telur hanya untuk telur. Kotak sepatu hanya untuk sepatu.

```rust
fn main() {
    let harga: u32 = 15_000;          // bilangan bulat, tidak bisa minus
    let suhu: f64 = 36.5;             // bilangan desimal
    let lunas: bool = true;           // benar atau salah
    let nilai: char = 'A';            // satu huruf, pakai kutip satu
    let titik: (i32, i32) = (3, 4);   // tuple: beberapa nilai sekaligus
    let hari = ["Sen", "Sel", "Rab"]; // array: isinya setipe, panjangnya tetap

    println!("{harga} {suhu} {lunas} {nilai}");
    println!("x = {}, y = {}", titik.0, titik.1);
    println!("hari pertama: {}", hari[0]);
}
```

- Angka bulat: `i32` (bisa minus, paling sering dipakai), `u32` (tidak bisa minus), `u8` (0 sampai 255), dan lainnya.
- Angka desimal: `f64`.
- `15_000` sama dengan `15000`. Garis bawah hanya supaya mudah dibaca.
- Tuple dibaca dengan `.0`, `.1`. Array dibaca dengan `[0]`, `[1]`. Hitungan mulai dari 0.

Tipe tidak selalu harus ditulis. Kalau kamu menulis `let umur = 20;`, Rust menebak sendiri tipenya (`i32`).

## Angka desimal dan angka bulat tidak dicampur

```rust
let rata = 170.0 / 2.0; // benar: desimal dibagi desimal
```

Menulis `170.0 / 2` membuat error, karena `2` itu bulat. Rust tidak mengubah tipe diam-diam.

## Di Laravel ini seperti...

Di PHP, `"5" + 3` jadi `8`. Di Rust itu error. Rust lebih cerewet, tapi kesalahan tipe ketahuan sebelum program jalan, bukan saat dipakai pengguna.

## Coba sendiri

[Latihan: Rata-rata nilai](/exercises/m01_02_rata_rata)

## Kalau error

```text
error[E0277]: cannot divide `f64` by `{integer}`
```

Kamu membagi angka desimal dengan angka bulat. Tulis `3.0`, bukan `3`.
