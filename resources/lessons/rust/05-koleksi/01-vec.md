# Vec: daftar yang bisa bertambah

**Intinya:** `Vec<T>` adalah daftar berisi nilai setipe yang panjangnya bisa berubah.

**Analogi:** array itu kotak telur isi 10, ukurannya tetap. `Vec` itu keranjang belanja: bisa terus ditambah selama masih belanja.

```rust
fn main() {
    let mut keranjang: Vec<String> = Vec::new();
    keranjang.push(String::from("apel"));
    keranjang.push(String::from("roti"));

    let angka = vec![10, 20, 30]; // cara cepat membuat Vec

    println!("isi keranjang: {}", keranjang.len());
    println!("angka kedua: {}", angka[1]);

    // get aman: hasilnya Option, tidak panik kalau tidak ada
    match angka.get(9) {
        Some(n) => println!("ada: {n}"),
        None => println!("urutan ke-9 tidak ada"),
    }

    for barang in &keranjang {
        println!("- {barang}");
    }
}
```

- `angka[9]` membuat program panik kalau urutannya tidak ada. `angka.get(9)` mengembalikan `None`.
- `for barang in &keranjang` meminjam isi keranjang. Tanpa `&`, keranjangnya dipindah ke `for` dan tidak bisa dipakai lagi.
- Untuk mengubah setiap isi: `for n in &mut angka { *n += 1; }`. Tanda `*` artinya "nilai yang dipinjam itu sendiri".

## Parameter: pakai &[T]

Fungsi yang hanya membaca daftar sebaiknya menerima *slice* `&[T]`, supaya bisa dipanggil dengan `Vec` maupun array:

```rust
fn jumlah(angka: &[i32]) -> i32 {
    let mut total = 0;
    for n in angka {
        total += n;
    }
    total
}

fn main() {
    println!("{}", jumlah(&vec![1, 2, 3]));
    println!("{}", jumlah(&[4, 5]));
}
```

## Di Laravel ini seperti...

`Vec` mirip array PHP yang berurutan (`$keranjang[] = 'apel';`). Bedanya, isi `Vec` harus setipe semua.

## Coba sendiri

[Latihan: Ambil angka genap](/exercises/m05_01_genap)

## Kalau error

```text
error[E0308]: mismatched types
  |     hasil.push(n);
  |                ^ expected `i32`, found `&i32`
```

`n` adalah pinjaman (`&i32`). Ambil nilainya dengan `*n`.
