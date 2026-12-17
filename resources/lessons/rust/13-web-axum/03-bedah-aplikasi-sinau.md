# Bedah aplikasi Sinau

**Intinya:** aplikasi yang sedang kamu pakai ini ditulis dengan Axum dan disusun seperti proyek Laravel. Membaca kodenya adalah cara cepat melihat semua materi modul 13 dipakai sungguhan.

**Analogi:** setelah belajar teori mesin, sekarang kita membuka kap mobil yang sedang kamu kendarai.

## Perjalanan satu request

```text
Browser → main.rs → middleware → routes/web.rs → controller → request (validasi) → model / service → view → response
```

Contoh: kamu menekan **Cek jawaban**.

1. `src/main.rs` menyiapkan semuanya saat start: membaca `.env`, membuka database, menjalankan migration, lalu memasang router.
2. `src/app/middleware/verify_same_origin.rs` memeriksa request datang dari halaman aplikasi Sinau sendiri. Ini pengganti CSRF token di Laravel.
3. `src/routes/web.rs` mencocokkan `POST /exercises/{id}/check` ke `exercise_controller::check`.
4. `src/app/controllers/exercise_controller.rs` menerima `Form<CheckExerciseRequest>`, lalu memanggil `validate()`.
5. `src/app/requests/check_exercise_request.rs` menolak kode kosong atau terlalu besar.
6. `src/app/models/exercise.rs` menyimpan kodemu ke `exercises/work/<id>.rs`.
7. `src/app/services/exercise_runner.rs` menjalankan `cargo test` dengan batas waktu, lalu mencocokkan error dengan `lang/id/errors.json`.
8. `src/app/models/exercise_progress.rs` mencatat kelulusan ke SQLite.
9. `resources/views/exercises/show.html` (template Askama) dirender menjadi HTML.

## Peta folder

| Aplikasi Sinau | Laravel | Isi |
|---|---|---|
| `src/routes/web.rs` | `routes/web.php` | daftar URL |
| `src/app/controllers/` | `app/Http/Controllers/` | handler per halaman |
| `src/app/requests/` | `app/Http/Requests/` | aturan validasi |
| `src/app/models/` | `app/Models/` | baca/tulis data |
| `src/app/services/` | `app/Services/` | logika yang panjang |
| `src/app/middleware/` | `app/Http/Middleware/` | pemeriksaan sebelum controller |
| `src/app/error.rs` | `bootstrap/app.php` (exceptions) | halaman error |
| `src/config/` | `config/` | baca `.env` |
| `resources/views/` | `resources/views/` | template HTML |
| `database/migrations/` | `database/migrations/` | struktur tabel |
| `public/` | `public/` | CSS, font |

## Hal yang berbeda dari Laravel

- **Template di-compile.** Askama mengubah template menjadi kode Rust saat `cargo build`. Salah ketik nama variabel di template langsung ketahuan saat compile. Akibatnya, setelah mengubah HTML, server harus di-build ulang.
- **Error jadi tipe.** Setiap controller mengembalikan `Result<Response, AppError>`. `AppError` (di `src/app/error.rs`) mengubah error apa pun menjadi halaman 500 dan mencatatnya ke log.
- **Tidak ada ORM.** Model berisi query SQL biasa lewat SQLx (modul 14).

## Coba sendiri

Pelajaran ini tidak punya latihan otomatis. Buka folder proyek di VS Code, lalu ikuti sembilan langkah di atas dari satu file ke file berikutnya.
