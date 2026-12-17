# Variabel dan mut

**Intinya:** `let` membuat variabel. Isinya tidak bisa diubah, kecuali kamu menulis `mut`.

**Analogi:** variabel itu kotak berlabel. Kotak biasa langsung disegel setelah diisi. Kalau isinya mau diganti nanti, minta kotak tanpa segel: `let mut`.

```rust
fn main() {
    let umur = 20;           // kotak bersegel
    let mut saldo = 1000;    // kotak tanpa segel
    saldo = saldo + 500;     // boleh, karena pakai mut
    println!("umur {umur}, saldo {saldo}");
}
```

`{umur}` di dalam teks `println!` akan diganti dengan isi variabel `umur`.

## Konstanta

Nilai yang tidak pernah berubah selama program jalan ditulis dengan `const`. Namanya huruf besar, dan tipenya wajib ditulis:

```rust
const BATAS_LOGIN: u32 = 3;
```

## Shadowing: label lama dipakai lagi

Kamu boleh membuat variabel baru dengan nama yang sama. Yang lama tertutup oleh yang baru:

```rust
fn main() {
    let jarak = 5;            // dalam kilometer
    let jarak = jarak * 1000; // variabel baru, sekarang dalam meter
    println!("{jarak} meter");
}
```

Ini berbeda dengan `mut`. Shadowing membuat kotak baru, jadi tipe datanya juga boleh berubah.

## Di Laravel ini seperti...

Di PHP, `$saldo = 1000; $saldo += 500;` selalu boleh. Rust sengaja minta izin `mut` dulu, supaya tidak ada nilai yang berubah diam-diam di tempat lain.

## Coba sendiri

[Latihan: Saldo yang bisa bertambah](/exercises/m01_01_saldo)

## Kalau error

```text
error[E0384]: cannot assign twice to immutable variable `saldo`
```

Artinya kamu mengubah kotak yang masih bersegel. Tambahkan `mut`: `let mut saldo = ...`.
