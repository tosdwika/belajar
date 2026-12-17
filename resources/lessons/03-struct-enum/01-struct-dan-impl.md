# Struct dan impl

**Intinya:** `struct` adalah cetakan data. `impl` berisi fungsi-fungsi milik cetakan itu.

**Analogi:** `struct` itu formulir kosong dengan kolom-kolom. Setiap formulir yang diisi adalah satu barang. `impl` adalah daftar hal yang bisa dilakukan dengan formulir itu.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Produk {
    nama: String,
    harga: u32,
}

impl Produk {
    // Associated function: dipanggil dengan Produk::new(...), seperti constructor.
    fn new(nama: &str, harga: u32) -> Self {
        Self { nama: String::from(nama), harga }
    }

    // Method: punya &self, dipanggil dengan kopi.label().
    fn label(&self) -> String {
        format!("{} (Rp{})", self.nama, self.harga)
    }
}

fn main() {
    let kopi = Produk::new("Kopi", 18_000);
    println!("{}", kopi.label());
    println!("{kopi:?}"); // {:?} bisa dipakai karena derive(Debug)
}
```

- `Self` artinya "tipe ini sendiri", di sini `Produk`.
- `&self` artinya method meminjam barangnya untuk dilihat. Pakai `&mut self` kalau method mengubah isinya.
- `Self { nama: ..., harga }`: kalau nama variabel sama dengan nama kolom, cukup tulis sekali (`harga`).

## derive: kemampuan gratis

`#[derive(...)]` menyuruh compiler menulis kode umum untukmu:

- `Debug`: bisa dicetak dengan `{:?}`.
- `Clone`: bisa disalin dengan `.clone()`.
- `PartialEq`: bisa dibandingkan dengan `==`.

## Di Laravel ini seperti...

```php
class Produk {
    public function __construct(public string $nama, public int $harga) {}
    public function label(): string { return "{$this->nama} (Rp{$this->harga})"; }
}
```

Bedanya, Rust memisahkan data (`struct`) dan perilaku (`impl`), dan tidak ada `extends` (pewarisan).

## Coba sendiri

[Latihan: Harga diskon](/exercises/m03_01_produk)

## Kalau error

```text
error[E0063]: missing field `harga` in initializer of `Produk`
```

Semua kolom struct wajib diisi saat membuatnya.
