# Option, if let, dan let else

**Intinya:** Rust tidak punya `null`. Nilai yang mungkin kosong ditulis sebagai `Option`: isinya `Some(nilai)` atau `None`.

**Analogi:** `Option` itu kotak kado. Sebelum dipakai, kamu wajib membukanya dulu untuk melihat ada isinya atau kosong.

```rust
fn cari_harga(nama: &str) -> Option<u32> {
    if nama == "kopi" {
        Some(18_000)
    } else if nama == "teh" {
        Some(8_000)
    } else {
        None
    }
}

fn main() {
    // 1. match: tangani dua-duanya
    match cari_harga("kopi") {
        Some(harga) => println!("kopi {harga}"),
        None => println!("kopi tidak ada"),
    }

    // 2. if let: hanya peduli kalau ada isinya
    if let Some(harga) = cari_harga("teh") {
        println!("teh {harga}");
    }

    // 3. unwrap_or: pakai nilai cadangan kalau kosong
    let harga = cari_harga("susu").unwrap_or(0);
    println!("susu {harga}");
}
```

`Option<u32>` tidak bisa langsung dikali atau ditambah. Kamu harus membuka kotaknya dulu. Inilah cara Rust mencegah error "null" yang sering terjadi di bahasa lain.

## let else: keluar lebih awal kalau kosong

```rust
fn total(nama: &str, jumlah: u32) -> u32 {
    let Some(harga) = cari_harga(nama) else {
        return 0; // barang tidak ada: berhenti di sini
    };
    harga * jumlah // di bawah sini, harga pasti ada isinya
}
```

## let chains (edition 2024)

Beberapa syarat bisa digabung dengan `&&` di dalam `if let`:

```rust
if let Some(harga) = cari_harga(nama) && harga > 10_000 {
    println!("{nama} termasuk mahal");
}
```

Aplikasi Sinau sendiri memakainya di `src/main.rs` untuk membaca file `.env`.

## Di Laravel ini seperti...

`$produk?->harga ?? 0` mirip `cari_harga(nama).unwrap_or(0)`. Bedanya, PHP membiarkanmu lupa mengecek `null`, sedangkan Rust tidak.

## Coba sendiri

[Latihan: Total bayar](/exercises/m03_03_option)

## Kalau error

```text
error[E0369]: cannot multiply `Option<u32>` by `u32`
```

Buka dulu isi `Option`-nya dengan `match`, `if let`, atau `let ... else`.
