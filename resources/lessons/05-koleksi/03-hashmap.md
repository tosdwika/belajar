# HashMap: buku telepon

**Intinya:** `HashMap<K, V>` menyimpan pasangan kunci dan nilai. Kamu mencari nilai lewat kuncinya.

**Analogi:** buku telepon. Kuncinya nama orang, nilainya nomor telepon. Kamu tidak membaca dari halaman pertama, tapi langsung mencari namanya.

```rust
use std::collections::HashMap;

fn main() {
    let mut stok: HashMap<String, u32> = HashMap::new();
    stok.insert(String::from("apel"), 5);
    stok.insert(String::from("jeruk"), 3);

    // get menghasilkan Option, karena kuncinya belum tentu ada
    if let Some(jumlah) = stok.get("apel") {
        println!("apel: {jumlah}");
    }

    // entry: ambil kalau ada, isi 0 kalau belum ada, lalu tambah
    *stok.entry(String::from("mangga")).or_insert(0) += 2;
    *stok.entry(String::from("apel")).or_insert(0) += 1;

    for (buah, jumlah) in &stok {
        println!("{buah}: {jumlah}"); // urutannya acak
    }
}
```

- `insert` dengan kunci yang sama akan **menimpa** nilai lama.
- `entry(...).or_insert(0)` adalah cara paling umum untuk menghitung: "kalau belum ada, mulai dari 0".
- Urutan isi `HashMap` tidak dijamin. Kalau butuh urut, pakai `BTreeMap`.

## Di Laravel ini seperti...

Array asosiatif PHP: `$stok['apel'] = 5;`. Collection `countBy()` di Laravel mirip pola `entry().or_insert(0) += 1`.

## Coba sendiri

[Latihan: Hitung kata](/exercises/m05_03_hitung_kata)

## Kalau error

```text
error[E0433]: failed to resolve: use of undeclared type `HashMap`
```

`HashMap` belum di-*import*. Tambahkan `use std::collections::HashMap;` di atas.
