-- Akun untuk halaman login. Password disimpan sebagai hash argon2, bukan teks aslinya.
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    username TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Satu baris = satu login yang masih aktif. Token aslinya hanya ada di cookie browser;
-- yang disimpan di sini hash-nya, jadi isi database yang bocor tidak bisa dipakai untuk masuk.
CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY NOT NULL,
    user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);
