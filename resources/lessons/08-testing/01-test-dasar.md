# Test dasar

**Intinya:** test adalah fungsi biasa dengan tanda `#[test]`. Kalau isinya panik, test gagal. Kalau tidak, test lulus.

**Analogi:** robot pengecek PR. Kamu memberinya soal dan kunci jawaban. Setiap kali kodenya diubah, robot langsung mengecek ulang semuanya.

```rust
fn harga_setelah_diskon(harga: u32, persen: u32) -> u32 {
    harga - harga * persen / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diskon_sepuluh_persen() {
        assert_eq!(harga_setelah_diskon(50_000, 10), 45_000);
    }

    #[test]
    fn tanpa_diskon() {
        let harga = harga_setelah_diskon(50_000, 0);
        assert!(harga == 50_000, "harga tidak boleh berubah, dapat {harga}");
    }
}
```

- `#[cfg(test)]` artinya modul ini hanya di-compile saat `cargo test`, tidak ikut ke program jadi.
- `use super::*;` membuat semua fungsi di file itu bisa dipakai di dalam test.
- `assert_eq!(hasil, harapan)` gagal kalau kedua nilai berbeda. `assert_ne!` kebalikannya.
- `assert!(syarat, "pesan")` gagal kalau syaratnya `false`. Pesannya boleh ditambahkan.

## Menjalankan test

```text
cargo test                     jalankan semua test
cargo test diskon              hanya test yang namanya mengandung "diskon"
cargo test -- --nocapture      tampilkan juga hasil println! dari dalam test
```

## Membaca test yang gagal

```text
thread 'tests::diskon_sepuluh_persen' panicked at src/lib.rs:12:9:
assertion `left == right` failed
  left: 44000
 right: 45000
```

`left` adalah nilai pertama di `assert_eq!` (biasanya hasil kodemu), `right` adalah nilai kedua (harapanmu).

Saat test gagal, belum tentu kodenya yang salah. Kadang **test-nya** yang salah hitung. Cek dua-duanya.

## Di Laravel ini seperti...

`cargo test` sama dengan `php artisan test` (PHPUnit atau Pest). `assert_eq!` sama dengan `$this->assertEquals()`. Bedanya, test Rust biasanya ditulis di file yang sama dengan kodenya.

## Coba sendiri

[Latihan: Test yang salah hitung](/exercises/m08_01_test_salah)
