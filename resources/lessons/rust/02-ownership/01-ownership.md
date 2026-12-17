# Ownership: satu nilai, satu pemilik

**Intinya:** setiap nilai punya tepat satu pemilik. Saat pemiliknya selesai (keluar dari `{ }`), nilainya otomatis dibuang.

**Analogi:** kamu punya satu mainan robot. Kalau robotnya kamu *berikan* ke adik, robot itu sekarang milik adik. Kamu tidak bisa memainkannya lagi.

## Meja dan gudang

- Angka dan `bool` ukurannya kecil dan tetap. Disimpan di **stack**, seperti barang di atas meja: cepat diambil, gampang disalin.
- `String` bisa memanjang. Isinya disimpan di **heap**, seperti barang di gudang. Variabelnya hanya memegang *kunci gudang*.

## Move: kuncinya pindah tangan

```rust
fn main() {
    let mainan = String::from("robot");
    let punya_adik = mainan; // kunci gudang pindah ke adik
    // println!("{mainan}"); // error E0382: mainan sudah pindah
    println!("{punya_adik}");
}
```

Setelah `let punya_adik = mainan;`, variabel `mainan` tidak bisa dipakai lagi. Inilah *move*.

Mengirim `String` ke fungsi juga memindahkan kepemilikannya:

```rust
fn simpan(barang: String) {
    println!("disimpan: {barang}");
} // di sini barang dibuang

fn main() {
    let tas = String::from("tas");
    simpan(tas);
    // tas tidak bisa dipakai lagi di sini
}
```

## Clone: bikin barang baru

Kalau memang butuh dua, buat salinannya:

```rust
fn main() {
    let mainan = String::from("robot");
    let salinan = mainan.clone(); // gudang diisi robot kedua
    println!("{mainan} dan {salinan}");
}
```

`clone` itu menyalin seluruh isi, jadi lebih lambat. Pakai saat memang perlu.

Angka tidak perlu `clone`. `let a = 5; let b = a;` membuat keduanya tetap bisa dipakai, karena angka disalin otomatis (tipe seperti ini disebut `Copy`).

## Di Laravel ini seperti...

Di PHP, object yang sama bisa dipegang banyak variabel, lalu *garbage collector* yang beres-beres belakangan. Rust sudah tahu persis kapan nilai dibuang saat compile, jadi tidak perlu tukang bersih-bersih.

## Coba sendiri

[Latihan: Nama yang sudah pindah](/exercises/m02_01_move)

## Kalau error

```text
error[E0382]: use of moved value: `nama`
```

Nilainya sudah dipindah. Pilih salah satu: pinjamkan dengan `&` (pelajaran berikutnya), atau buat salinan dengan `.clone()`.
