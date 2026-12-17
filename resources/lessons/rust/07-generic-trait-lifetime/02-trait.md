# Trait

**Intinya:** trait adalah daftar kemampuan. Tipe yang memakai trait wajib menyediakan semua kemampuan di daftar itu.

**Analogi:** SIM adalah bukti seseorang bisa menyetir. Siapa pun yang punya SIM boleh disuruh menyetir, tidak peduli dia dokter atau guru.

```rust
trait Bentuk {
    fn luas(&self) -> f64;

    // Method dengan isi bawaan: boleh dipakai apa adanya atau ditimpa.
    fn keterangan(&self) -> String {
        format!("luasnya {:.2}", self.luas())
    }
}

struct Persegi {
    sisi: f64,
}

impl Bentuk for Persegi {
    fn luas(&self) -> f64 {
        self.sisi * self.sisi
    }
}

// Menerima tipe apa saja yang punya kemampuan Bentuk.
fn cetak(bentuk: &impl Bentuk) {
    println!("{}", bentuk.keterangan());
}

fn main() {
    cetak(&Persegi { sisi: 3.0 });
}
```

- `impl Bentuk for Persegi` artinya "Persegi punya kemampuan Bentuk".
- `&impl Bentuk` artinya "apa saja yang punya kemampuan Bentuk". Penulisan panjangnya `fn cetak<T: Bentuk>(bentuk: &T)`, atau dengan `where T: Bentuk` kalau syaratnya panjang.
- `{:.2}` mencetak angka desimal dengan 2 angka di belakang koma.

## Trait bawaan yang sering dipakai

- `Display`: cara mencetak dengan `{}`.
- `From`/`Into`: cara mengubah satu tipe ke tipe lain, misalnya `String::from("teks")`.
- `Default`: nilai awal, misalnya `0` untuk angka atau teks kosong untuk `String`.

```rust
use std::fmt;

struct Rupiah(u32);

impl fmt::Display for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rp{}", self.0)
    }
}

fn main() {
    println!("{}", Rupiah(15_000)); // Rp15000
}
```

## Di Laravel ini seperti...

Trait Rust mirip **interface** PHP (`class Persegi implements Bentuk`), bukan trait PHP. Trait PHP menempelkan kode ke class. Trait Rust adalah janji kemampuan yang dicek compiler, ditambah method bawaan yang bisa ditimpa.

## Coba sendiri

[Latihan: Luas lingkaran](/exercises/m07_02_bentuk)

## Kalau error

```text
error[E0599]: no method named `luas` found for struct `Lingkaran` in the current scope
```

Tipe itu belum memakai trait yang punya method `luas`. Tulis `impl Bentuk for Lingkaran { ... }`.
