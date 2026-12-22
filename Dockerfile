# Image versi online lengkap: menampilkan pelajaran dan mengecek jawaban latihan.
# Karena mengecek jawaban = meng-compile kode, image akhir berisi compiler Rust (±2 GB).
# Wajib dipasang di belakang nginx dengan password (Basic Auth), lihat README.

# Tahap 1: compile aplikasi web.
FROM rust:1.100-slim-trixie AS build
WORKDIR /app

# Library di-compile dulu dengan main kosong, supaya layer ini dipakai ulang (cache)
# selama Cargo.toml dan Cargo.lock tidak berubah.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

# Template dan migration ikut dibaca saat compile (Askama dan sqlx::migrate!).
COPY askama.toml ./
COPY src src
COPY resources/views resources/views
COPY database/migrations database/migrations
RUN touch src/main.rs && cargo build --release --locked

# Tahap 2: image yang dijalankan. Tetap image Rust karena latihan di-compile di sini.
FROM rust:1.100-slim-trixie
RUN useradd --system --uid 10001 --home-dir /app app \
    && mkdir -p /app && chown app:app /app
WORKDIR /app
USER app

# Library latihan (tokio, axum, sqlx, ...) diunduh dan di-compile sekarang, supaya
# cek jawaban pertama tidak lama dan server tidak perlu internet untuk mengunduh crate.
ENV CARGO_HOME=/app/.cargo-home
COPY --chown=app:app exercises/Cargo.toml exercises/Cargo.lock exercises/
COPY --chown=app:app exercises/.cargo exercises/.cargo
COPY --chown=app:app exercises/src exercises/src
RUN cd exercises && mkdir tests && touch tests/pemanasan.rs \
    && cargo test --no-run --locked \
    && rm tests/pemanasan.rs
ENV CARGO_NET_OFFLINE=true

# Kunci jawaban (exercises/solutions) sengaja tidak ikut.
COPY --chown=app:app exercises/starters exercises/starters
COPY --chown=app:app exercises/tests exercises/tests
# Latihan SQL dicek dengan membandingkan hasil kunci jawaban, jadi kuncinya harus ikut.
COPY --chown=app:app exercises/sql exercises/sql
COPY --chown=app:app exercises/qa/starters exercises/qa/starters
COPY --chown=app:app exercises/qa/tests exercises/qa/tests
COPY --chown=app:app public public
COPY --chown=app:app resources resources
COPY --chown=app:app lang lang
COPY --from=build /app/target/release/rust-learn /usr/local/bin/rust-learn
# Dua folder ini dipasang sebagai volume supaya progres dan jawaban tidak hilang saat deploy.
RUN mkdir -p database exercises/work

# APP_HOST 0.0.0.0 hanya di dalam container; port container dibuka ke 127.0.0.1 server saja.
# Login wajib: siapa pun yang bisa membuka app ini bisa menjalankan kode di dalam container.
# Buat akun: docker exec -it <container> rust-learn user:create <nama>
ENV APP_MODE=local \
    APP_LOGIN=true \
    APP_HOST=0.0.0.0 \
    APP_PORT=8000 \
    DATABASE_URL=sqlite://database/database.sqlite?mode=rwc \
    RUST_LOG=info
EXPOSE 8000
CMD ["rust-learn"]
