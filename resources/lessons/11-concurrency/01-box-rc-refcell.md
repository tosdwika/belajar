# Box, Rc, dan RefCell (sekilas)

**Intinya:** ketiganya adalah *smart pointer*, yaitu pembungkus yang menambah kemampuan khusus pada sebuah nilai.

**Analogi:** `Box` itu kotak penyimpanan di gudang. `Rc` itu kunci gudang yang digandakan untuk beberapa orang. `RefCell` itu buku pinjaman yang dicatat petugas saat program jalan.

## Box: simpan di heap

```rust
#[derive(Debug)]
enum Kategori {
    Daun(String),
    Cabang(String, Box<Kategori>), // tanpa Box, ukurannya tidak terbatas
}

fn main() {
    let elektronik = Kategori::Cabang(
        String::from("Elektronik"),
        Box::new(Kategori::Daun(String::from("Laptop"))),
    );
    println!("{elektronik:?}");
}
```

`Box` dipakai untuk data yang bersarang (pohon kategori, menu bertingkat), dan untuk menyimpan "apa saja yang punya trait X" dengan `Box<dyn X>`.

## Rc: satu nilai, banyak pemilik

```rust
use std::rc::Rc;

fn main() {
    let alamat = Rc::new(String::from("Jl. Melati 5"));
    let untuk_kurir = Rc::clone(&alamat); // tidak menyalin isi, hanya menambah hitungan pemilik
    println!("{untuk_kurir}, pemilik: {}", Rc::strong_count(&alamat)); // 2
}
```

Nilainya baru dibuang setelah pemilik terakhir selesai. `Rc` hanya untuk satu thread. Untuk banyak thread, pakai `Arc` (pelajaran berikutnya).

## RefCell: ubah di balik pinjaman biasa

```rust
use std::cell::RefCell;

fn main() {
    let catatan = RefCell::new(Vec::new());
    catatan.borrow_mut().push("login"); // dicek saat program jalan, bukan saat compile
    println!("{:?}", catatan.borrow());
}
```

Aturan pinjam tetap berlaku (banyak baca atau satu ubah), tapi dicek saat program jalan. Kalau dilanggar, program panik. Pakai hanya kalau benar-benar perlu.

## Di Laravel ini seperti...

PHP tidak membedakan ini semua, karena setiap object otomatis bisa dipegang banyak variabel. Di Rust, kemampuan itu harus diminta secara eksplisit lewat pembungkusnya.

## Coba sendiri

Pelajaran ini tidak punya latihan otomatis. Kamu akan lebih sering bertemu `Arc` dan `Mutex` di pelajaran berikutnya.
