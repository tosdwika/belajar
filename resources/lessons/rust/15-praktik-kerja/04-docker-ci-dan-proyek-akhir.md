# Docker, CI, dan proyek akhir

**Intinya:** Docker membungkus program supaya jalan sama persis di server mana pun. CI menjalankan pengecekan otomatis setiap kali kode di-push.

**Analogi:** Docker itu kontainer kapal: isinya dikemas sekali, lalu bisa diangkut kapal apa saja. CI itu satpam yang memeriksa setiap barang sebelum masuk gudang.

## Docker multi-stage

```dockerfile
# Tahap 1: compile (image besar, berisi Rust)
FROM rust:1.100-slim-trixie AS build
WORKDIR /app
COPY . .
RUN cargo build --release

# Tahap 2: jalankan (image kecil, hanya program jadinya)
FROM debian:trixie-slim
COPY --from=build /app/target/release/toko /usr/local/bin/toko
ENV APP_PORT=8000
EXPOSE 8000
CMD ["toko"]
```

- Tahap pertama butuh compiler Rust (ratusan MB). Tahap kedua hanya membawa file program jadinya, jadi image akhirnya jauh lebih kecil.
- Versi Debian di kedua tahap harus sama (di sini `trixie`), supaya library sistem yang dibutuhkan program tersedia.
- Ganti `toko` dengan nama package di `Cargo.toml`-mu.
- Di dalam container, server harus mendengarkan `0.0.0.0`, bukan `127.0.0.1`, supaya bisa diakses dari luar container.

## CI dengan GitHub Actions

File `.github/workflows/ci.yml`:

```yaml
name: ci
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
```

Setiap push, GitHub menjalankan tiga pengecekan yang sama dengan pelajaran sebelumnya. Kalau ada yang gagal, pull request ditandai merah.

## Proyek akhir: API toko kecil

Gabungkan semua yang sudah dipelajari menjadi satu proyek. Tidak ada pengecekan otomatis untuk proyek ini. Ukurannya adalah daftar di bawah.

1. Struktur folder gaya Laravel: `routes/`, `app/controllers/`, `app/requests/`, `app/models/`, `config/`, `database/migrations/`.
2. Tabel `products`, `orders`, dan `users` dengan migration SQLx (PostgreSQL atau SQLite).
3. Endpoint produk lengkap: `index`, `store`, `show`, `update`, `destroy`, dengan validasi dan status 201, 404, 422.
4. Membuat pesanan memakai transaksi: kurangi stok dan simpan pesanan, berhasil semua atau batal semua.
5. Register dan login dengan password yang di-hash.
6. Test API dengan `oneshot` untuk setiap endpoint.
7. Konfigurasi dari `.env`, log dengan `tracing`, dan error internal yang tidak bocor ke pengguna.
8. Dockerfile multi-stage dan workflow CI yang menjalankan fmt, clippy, dan test.

Delapan poin ini adalah pekerjaan sehari-hari backend developer: kalau semuanya jalan, kamu sudah mempraktikkan seluruh isi silabus ini dalam satu proyek.

## Di Laravel ini seperti...

Dockerfile multi-stage mirip memakai image `composer` untuk `composer install`, lalu menyalin hasilnya ke image `php-fpm` yang lebih kecil. Workflow CI-nya sama dengan menjalankan `pint --test`, `phpstan`, dan `php artisan test`.
