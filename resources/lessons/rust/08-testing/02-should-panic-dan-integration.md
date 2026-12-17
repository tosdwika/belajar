# should_panic dan integration test

**Intinya:** `#[should_panic]` mengetes bahwa kode **memang** panik. Integration test mengetes crate dari luar, seperti pengguna sungguhan.

**Analogi:** alarm kebakaran juga perlu dites: nyalakan sedikit asap, lalu pastikan alarmnya berbunyi.

## should_panic

```rust
fn bagi_rata(total: u32, orang: u32) -> u32 {
    if orang == 0 {
        panic!("jumlah orang tidak boleh 0");
    }
    total / orang
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "jumlah orang tidak boleh 0")]
    fn nol_orang_harus_panik() {
        bagi_rata(10_000, 0);
    }
}
```

`expected = "..."` memastikan pesan paniknya benar, bukan sekadar panik karena alasan lain.

`panic!` cocok untuk kesalahan pemrogram (misalnya memanggil fungsi dengan nilai yang dilarang). Untuk data dari luar, tetap pakai `Result` seperti di modul 6.

## Test yang mengembalikan Result

```rust
#[test]
fn baca_angka() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "42".parse()?;
    assert_eq!(n, 42);
    Ok(())
}
```

Dengan cara ini, operator `?` boleh dipakai di dalam test.

## Integration test di folder tests/

```text
toko/
├── src/lib.rs        kode library
└── tests/
    └── keranjang.rs  setiap file di sini adalah crate test terpisah
```

File di `tests/` hanya bisa memakai bagian yang `pub`, persis seperti pengguna library. Latihan di aplikasi ini juga memakai cara ini: setiap latihan punya satu file di `exercises/tests/`.

## Di Laravel ini seperti...

`#[should_panic]` mirip `$this->expectException(...)`. Folder `tests/` di Rust mirip `tests/Feature` di Laravel, dan test di dalam `src/` mirip `tests/Unit`.

## Coba sendiri

[Latihan: Panik dengan pesan jelas](/exercises/m08_02_should_panic)

## Kalau error

```text
panic did not contain expected string
      panic message: "attempt to divide by zero"
 expected substring: "jumlah orang tidak boleh 0"
```

Kodenya memang panik, tapi pesannya berbeda dari yang diharapkan test.
