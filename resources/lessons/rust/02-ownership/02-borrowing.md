# Borrowing: meminjam dengan &

**Intinya:** daripada memindahkan, pinjamkan saja. `&` untuk pinjam lihat, `&mut` untuk pinjam ubah.

**Analogi:** teman boleh *melihat* buku catatanmu ramai-ramai. Tapi kalau ada yang mau *menulis* di buku itu, hanya satu orang yang pegang, dan yang lain menunggu.

```rust
fn panjang(teks: &String) -> usize {
    teks.len()
}

fn tambah_seru(teks: &mut String) {
    teks.push_str("!");
}

fn main() {
    let mut kalimat = String::from("Rust asyik");
    let n = panjang(&kalimat);   // dipinjam untuk dilihat
    tambah_seru(&mut kalimat);   // dipinjam untuk diubah
    println!("{kalimat} (panjang awal {n})");
}
```

Setelah dipinjamkan, `kalimat` tetap milik `main` dan masih bisa dipakai.

## Aturan meminjam

Dalam satu waktu, pilih salah satu:

- **banyak** peminjam `&` (semua hanya melihat), **atau**
- **satu** peminjam `&mut` (yang boleh mengubah).

Untuk meminjamkan `&mut`, variabel aslinya juga harus `let mut`.

Contoh yang ditolak compiler:

```rust
let mut daftar = vec![1, 2, 3];
let pertama = &daftar[0]; // pinjam lihat
daftar.push(4);           // error E0502: mau mengubah saat masih dipinjam
println!("{pertama}");
```

`vec!` adalah daftar yang bisa bertambah panjang (dibahas di modul 5). Saat `push`, daftar bisa pindah tempat di gudang, sehingga `pertama` bisa menunjuk ke tempat kosong. Rust mencegahnya sejak awal.

## Di Laravel ini seperti...

Mirip mengoper object ke fungsi PHP: fungsi bisa mengubah isinya. Bedanya, di Rust kamu harus menulis jelas `&mut` kalau memang mau diubah. Pembaca kode langsung tahu fungsi mana yang mengubah data.

## Coba sendiri

[Latihan: Pinjam untuk mengubah](/exercises/m02_02_pinjam_ubah)

## Kalau error

```text
error[E0596]: cannot borrow `*nama` as mutable, as it is behind a `&` reference
```

Fungsinya mau mengubah, tapi hanya dapat pinjaman lihat (`&`). Ganti jadi `&mut`, di parameter dan saat memanggil.
