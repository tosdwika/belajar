# Iterator

**Intinya:** iterator mengolah isi daftar satu per satu lewat rangkaian langkah: saring, ubah, lalu kumpulkan.

**Analogi:** ban berjalan di pabrik. Barang lewat satu per satu. Pos pertama membuang yang rusak, pos kedua mengecat, pos terakhir memasukkan ke kardus.

```rust
fn main() {
    let harga = vec![12_000, 45_000, 8_000, 150_000];

    let total: u32 = harga.iter().sum();

    let mahal: Vec<u32> = harga
        .iter()
        .filter(|h| **h >= 40_000) // saring
        .map(|h| h * 2)            // ubah
        .collect();                // kumpulkan

    let jumlah_murah = harga.iter().filter(|h| **h < 10_000).count();

    println!("{total} {mahal:?} {jumlah_murah}");
}
```

- `.iter()` meminjam setiap isi daftar. Isinya bertipe `&u32`, dan di dalam `filter` menjadi `&&u32`, itu sebabnya ada `**h`.
- `.map(...)` mengubah setiap isi.
- `.filter(...)` hanya meneruskan isi yang syaratnya `true`.
- `.collect()` mengumpulkan hasilnya. Tipe tujuannya ditulis di variabel, misalnya `Vec<u32>`.
- `.sum()`, `.count()`, `.max()`, `.min()` langsung menghasilkan satu nilai.
- `.fold(awal, |akumulasi, x| ...)` untuk hitungan bebas.

Iterator itu malas: tidak ada yang dikerjakan sampai ada langkah penutup seperti `collect` atau `sum`. Hasilnya secepat `for` biasa.

## Di Laravel ini seperti...

Hampir sama persis dengan Collection Laravel:

| Laravel | Rust |
|---|---|
| `collect($harga)->filter(...)->map(...)->values()` | `harga.iter().filter(...).map(...).collect()` |
| `->sum()` | `.sum()` |
| `->count()` | `.count()` |
| `->reduce(fn, awal)` | `.fold(awal, fn)` |

## Coba sendiri

[Latihan: Laporan transaksi](/exercises/m09_02_laporan)

## Kalau error

```text
error[E0282]: type annotations needed
```

Rust tidak tahu `collect` atau `sum` harus menghasilkan tipe apa. Tulis tipenya: `let hasil: Vec<u32> = ...`.
