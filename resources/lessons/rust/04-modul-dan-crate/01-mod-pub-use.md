# mod, pub, dan use

**Intinya:** `mod` membuat laci untuk kode. Isi laci tertutup untuk luar, kecuali diberi `pub`. `use` membuat jalan pintas ke isi laci.

**Analogi:** lemari punya banyak laci. Laci berlabel `pub` boleh dibuka siapa saja. Laci tanpa label hanya boleh dibuka pemilik lemarinya sendiri.

```rust
mod models {
    pub struct Produk {
        pub nama: String,
        harga: u32, // tanpa pub: hanya bisa dibaca dari dalam modul models
    }

    impl Produk {
        pub fn new(nama: &str, harga: u32) -> Self {
            Self { nama: nama.to_string(), harga }
        }

        pub fn harga(&self) -> u32 {
            self.harga
        }
    }
}

use models::Produk; // jalan pintas: cukup tulis Produk

fn main() {
    let kopi = Produk::new("Kopi", 18_000);
    println!("{} {}", kopi.nama, kopi.harga());
}
```

Kolom `harga` sengaja dibuat privat. Orang luar hanya bisa membacanya lewat method `harga()`, dan tidak bisa mengubahnya sembarangan.

## Modul di file terpisah

Di proyek sungguhan, setiap modul biasanya satu file. Tulisan `mod models;` (diakhiri titik koma) di `src/main.rs` membuat Rust mencari `src/models.rs` atau `src/models/mod.rs`.

Aplikasi Sinau ini contohnya:

```text
src/main.rs                    mod app;
src/app/mod.rs                 pub mod controllers; pub mod models; ...
src/app/models/mod.rs          pub mod lesson;
src/app/models/lesson.rs       pub struct Module { ... }
```

Lalu di controller: `use crate::app::models::lesson::Module;`

- `crate::` artinya "mulai dari akar proyek".
- `super::` artinya "naik satu laci".

## Di Laravel ini seperti...

`namespace App\Models;` dan `use App\Models\Produk;`. Bedanya, di Rust folder tidak otomatis jadi modul. Setiap file harus didaftarkan dengan `mod`.

## Coba sendiri

- [Latihan: Buka akses fungsi](/exercises/m04_01_pub)
- [Latihan: Laci di dalam laci](/exercises/m04_02_use)

## Kalau error

```text
error[E0603]: function `hitung_ongkir` is private
```

Fungsinya belum diberi `pub`, jadi tidak bisa dipanggil dari luar modulnya.
