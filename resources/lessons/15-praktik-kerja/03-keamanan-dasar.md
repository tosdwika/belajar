# Keamanan dasar

**Intinya:** Rust mencegah banyak bug memori, tapi tidak mencegah kesalahan logika keamanan. Password, rahasia, input pengguna, dan library pihak ketiga tetap harus dijaga.

**Analogi:** rumahmu sudah dibangun dengan beton yang kuat (Rust). Pintunya tetap harus dikunci, dan kuncinya jangan ditaruh di bawah keset.

## Password

- Jangan pernah menyimpan password apa adanya. Simpan *hash*-nya dengan algoritma khusus password seperti Argon2 (crate `argon2`) atau bcrypt.
- Saat login, hash password yang diketik lalu bandingkan dengan hash yang tersimpan. Library-nya sudah menyediakan fungsi pembanding yang aman.
- API crate `argon2` berubah antar versi. Ikuti contoh di [docs.rs/argon2](https://docs.rs/argon2) untuk versi yang kamu pasang.

## Rahasia

- Rahasia (password database, API key, secret JWT) hanya ada di `.env` atau secret manager server, tidak di kode dan tidak di-commit.
- Detail error internal hanya ditulis ke log, tidak dikirim ke pengguna (pelajaran sebelumnya).

## Input

- Semua data dari luar divalidasi dulu (modul 13), dan query database selalu memakai `.bind(...)` (modul 14).
- Endpoint yang mengubah data butuh perlindungan: CSRF token atau pengecekan `Origin` untuk form, token atau sesi untuk API. Aplikasi Sinau memakai pengecekan `Origin` (lihat `src/app/middleware/verify_same_origin.rs`).

## Library pihak ketiga

```text
cargo install cargo-audit
cargo audit
```

`cargo audit` mencocokkan isi `Cargo.lock` dengan daftar celah keamanan yang sudah diketahui.

## Kualitas kode

```text
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`-D warnings` membuat semua peringatan clippy dianggap error, supaya tidak ada yang lolos ke server.

## Di Laravel ini seperti...

`Hash::make($password)` dan `Hash::check(...)` di Laravel memakai bcrypt atau Argon2, sama dengan yang dipakai di Rust. `cargo audit` mirip `composer audit`.

## Coba sendiri

Pelajaran ini tidak punya latihan otomatis. Jalankan `cargo audit` di proyek Rust milikmu dan baca hasilnya.
