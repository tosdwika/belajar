# Sinau: belajar Rust, SQL, QA, dan AI sambil praktek

Sinau adalah aplikasi untuk belajar bahasa pemrograman **Rust**, bahasa database **SQL**,
pekerjaan **QA** (memeriksa mutu aplikasi), dan pekerjaan **AI engineer** dari nol sampai siap kerja. Setiap pelajaran membahas satu hal kecil dengan bahasa sederhana, lalu kamu
langsung mencoba lewat latihan. Jawabanmu dicek otomatis, dan kalau salah, kamu dapat petunjuk
dalam Bahasa Indonesia.

Versi online: https://belajar.dwika.tech (harus login, hanya untuk pengguna yang diberi akun).

## Isi dan tujuan

Tujuannya sederhana: orang yang belum pernah memakai Rust bisa menulis program Rust yang
dipakai di dunia kerja, misalnya program command line, web API, dan aplikasi yang memakai database.

Bayangkan seperti kursus memasak. Setiap pelajaran adalah satu resep kecil. Setelah membaca
resepnya, kamu langsung memasak sendiri (latihan), lalu ada juri yang mencicipi (test otomatis).

Ada empat materi.

**Rust**: 16 modul, 43 pelajaran, dan 39 latihan.

| Modul | Materi |
|---|---|
| 0 | Persiapan: memasang Rust, Cargo, program pertama |
| 1 | Konsep dasar: variabel, tipe data, fungsi, perulangan |
| 2 | Ownership dan borrowing: aturan "siapa pemilik data" |
| 3 | Struct, enum, dan pattern |
| 4 | Merapikan kode dengan `mod` dan crate |
| 5 | Koleksi: `Vec`, `String`, `HashMap` |
| 6 | Error handling: `Result`, operator `?`, `thiserror`, `anyhow` |
| 7 | Generic, trait, dan lifetime |
| 8 | Testing |
| 9 | Closure dan iterator |
| 10 | Proyek CLI dengan `clap` dan `serde` |
| 11 | Smart pointer dan concurrency (thread, `Arc`, `Mutex`) |
| 12 | Async dan Tokio |
| 13 | Web dengan Axum |
| 14 | Database dengan SQLx |
| 15 | Praktik kerja nyata: konfigurasi, log, keamanan, Docker, CI |

**SQL**: 13 modul, 33 pelajaran, dan 32 latihan, untuk orang awam yang belum pernah memakai database.
Semua latihan memakai data contoh Toko Sinau (pelanggan, produk, pesanan, karyawan).

| Modul | Materi |
|---|---|
| 0 | Kenalan: database, tabel, baris, kolom, dan data Toko Sinau |
| 1 | Mengambil data: `SELECT`, `AS`, hitungan |
| 2 | Menyaring: `WHERE`, `AND`/`OR`, `IN`, `BETWEEN`, `LIKE`, `NULL` |
| 3 | Mengurutkan dan membatasi: `ORDER BY`, `LIMIT`, `DISTINCT` |
| 4 | Merangkum: `COUNT`, `SUM`, `AVG`, `GROUP BY`, `HAVING` |
| 5 | Menggabungkan tabel: primary key, foreign key, `JOIN`, `LEFT JOIN`, self join |
| 6 | Subquery dan `WITH` (CTE) |
| 7 | `CASE`, fungsi teks, dan fungsi tanggal |
| 8 | Fungsi jendela: `ROW_NUMBER`, `RANK`, total berjalan, `LAG` |
| 9 | Mengubah data: `INSERT`, `UPDATE`, `DELETE` |
| 10 | Membuat tabel: `CREATE TABLE`, constraint, index |
| 11 | Transaksi: `BEGIN`, `COMMIT`, `ROLLBACK` |
| 12 | Praktik kerja: laporan penjualan, rekap pelanggan, kebiasaan aman |

Latihan SQL memakai SQLite. Setiap kali dicek, Sinau membuat salinan baru data contoh di memori,
menjalankan query-mu (paling lama 3 detik), lalu membandingkan hasilnya dengan hasil kunci jawaban.

**QA (Quality Assurance)**: 14 modul, 53 pelajaran, dan 52 latihan, untuk orang awam yang belum pernah
mengetes aplikasi. Urutannya mengacu pada bab-bab silabus ISTQB CTFL v4.0, ditambah keterampilan kerja
seperti API, SQL, dan otomasi.

| Modul | Materi |
|---|---|
| 0 | Kenalan: apa itu QA, bug, dan tujuh prinsip testing |
| 1 | Proses kerja: SDLC, STLC, Scrum, level test, jenis test |
| 2 | Membaca kebutuhan: user story, Given-When-Then, kalimat yang kabur |
| 3 | Menulis test case dan memilih data test |
| 4 | Teknik memilih test: partisi, nilai batas, tabel keputusan, transisi status, coverage |
| 5 | Menebak kesalahan dan exploratory testing |
| 6 | Laporan bug, severity dan priority, siklus hidup bug |
| 7 | Mengetes web, aplikasi HP, dan aksesibilitas |
| 8 | Mengetes API, Postman, dan SQL untuk QA |
| 9 | Dasar performa dan keamanan |
| 10 | Test otomatis: Playwright, CI, flaky test |
| 11 | Risiko, rencana test, dan laporan hasil |
| 12 | Praktik kerja: proyek kupon, laporan bug, portofolio |
| 13 | Persiapan ujian ISTQB CTFL: review, ATDD, estimasi, quadrants, dan latihan soal |

Latihan QA ada dua jenis. Jenis pertama berupa isian. Jenis kedua "berburu bug": kamu menulis daftar
test, lalu Sinau menjalankannya ke beberapa versi aturan yang sengaja diberi bug. Kamu lulus kalau
semua bug tertangkap.

**AI Engineer**: 16 modul, 59 pelajaran, dan 59 latihan, untuk orang awam yang ingin membuat aplikasi
memakai model AI. Susunannya mengacu pada AI Engineer Roadmap (roadmap.sh), Generative AI for Beginners
(Microsoft), buku AI Engineering (Chip Huyen), dan OWASP Top 10 untuk aplikasi LLM edisi 2026.

| Modul | Materi |
|---|---|
| 0 | Kenalan: apa itu AI engineer, AI, ML, LLM, dan kapan AI dibutuhkan |
| 1 | Cara kerja LLM: token, context window, temperature, halusinasi |
| 2 | Menulis prompt: bagian prompt, contoh, memecah tugas, versi prompt |
| 3 | Memanggil model dari kode: Python dasar, JSON, kegagalan, streaming |
| 4 | Memilih model dan menghitung biaya |
| 5 | Embedding, kemiripan, vector database |
| 6 | RAG: memotong dokumen, mencari, menjawab dengan sumber |
| 7 | Mengatur context dan ingatan |
| 8 | Tool calling, agent, izin, MCP |
| 9 | Evaluasi: soal, juri, precision, recall, pintu rilis |
| 10 | Keamanan: prompt injection, risiko OWASP, data pribadi, bias |
| 11 | Produksi: susunan aplikasi, cache, pemantauan, umpan balik |
| 12 | Fine-tuning, data, dan menjalankan model sendiri |
| 13 | Gambar dan suara |
| 14 | Praktik kerja: rancangan asisten, uji aturan, AI di laptop, portofolio |
| 15 | Simulasi tes AI engineer: tiga lapis soal dengan timer, studi kasus tiket, diskusi sistem |

Latihan AI memakai dua jenis latihan yang sama dengan QA. Latihannya tidak memanggil AI sungguhan,
jadi tidak butuh kunci API dan tidak ada biaya. Modul 14 menjelaskan cara menjalankan model di laptop.

Kalau kamu pernah memakai Laravel, struktur folder aplikasi ini sengaja dibuat mirip Laravel
(routes, controllers, models, views), jadi lebih mudah dipahami.

## Spesifikasi

| Bagian | Yang dipakai |
|---|---|
| Bahasa | Rust 1.100, edition 2024 |
| Web server | Axum 0.8 dan Tokio |
| Tampilan (view) | Askama, file di `resources/views` |
| Database | SQLite lewat SQLx, menyimpan latihan yang sudah lulus |
| Isi pelajaran | File Markdown di `resources/lessons/<materi>` |
| Latihan Rust | Crate Rust di folder `exercises`, dicek dengan `cargo test` |
| Latihan SQL | File `.sql` di `exercises/sql`, dicek di database SQLite sementara |
| Latihan QA dan AI | File `.txt` dan aturan `.json` di `exercises/qa` |
| Server online | Docker (berisi compiler Rust) di belakang nginx, dengan halaman login, dikirim otomatis oleh GitHub Actions |

Peta folder, dibandingkan dengan Laravel:

| Folder di Sinau | Di Laravel | Isinya |
|---|---|---|
| `src/routes/web.rs` | `routes/web.php` | daftar alamat (URL) |
| `src/app/controllers/` | `app/Http/Controllers/` | yang menangani setiap halaman |
| `src/app/requests/` | `app/Http/Requests/` | pemeriksaan isian form |
| `src/app/models/` | `app/Models/` | data: pelajaran, latihan, progres |
| `src/app/services/` | `app/Services/` | menjalankan dan mengecek kode latihan |
| `src/app/middleware/` | `app/Http/Middleware/` | penjaga sebelum request masuk |
| `src/config/` | `config/` | pengaturan dari file `.env` |
| `resources/views/` | `resources/views/` | template HTML |
| `database/migrations/` | `database/migrations/` | struktur tabel database |
| `public/` | `public/` | CSS dan font |

## Cara memasang

Kamu cukup melakukan ini sekali saja.

### 1. Pasang Rust

Rust dipasang lewat program bernama **rustup**. Anggap saja rustup itu "toko aplikasi" khusus Rust.

**Windows**

1. Pasang **Visual Studio Build Tools** dari https://visualstudio.microsoft.com/visual-cpp-build-tools/.
   Saat memasang, centang **Desktop development with C++**. Rust di Windows butuh alat ini untuk
   menyatukan program (proses ini namanya *linking*).
2. Unduh dan jalankan `rustup-init.exe` dari https://rustup.rs, lalu pilih pilihan bawaan (tekan Enter).
3. Tutup lalu buka lagi terminal (PowerShell).

**macOS dan Linux**

Buka terminal, lalu jalankan:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Di Linux, kalau muncul error soal `cc` atau `linker`, pasang dulu alat compile C
(di Ubuntu: `sudo apt install build-essential`).

Cek apakah Rust sudah terpasang:

```sh
cargo --version
```

Kalau muncul nomor versi, berarti berhasil.

### 2. Pasang Git dan ambil kode aplikasinya

Pasang Git dari https://git-scm.com kalau belum ada, lalu jalankan:

```sh
git clone https://github.com/tosdwika/belajar.git
cd belajar
```

Sekarang kamu berada di dalam folder aplikasi.

## Cara menjalankan

Dari dalam folder aplikasi, jalankan:

```sh
cargo run
```

Pertama kali, perintah ini butuh beberapa menit karena Rust menyiapkan semua bahan.
Setelah muncul tulisan `listening on http://127.0.0.1:8000`, buka alamat ini di browser:

http://127.0.0.1:8000

Selesai. Pilih pelajaran pertama, baca, lalu kerjakan latihannya.

Hal yang perlu kamu tahu:

- **Cek jawaban pertama butuh sekitar 1 menit**, karena library latihan di-compile dulu.
  Cek berikutnya hanya beberapa detik.
- Progres latihan disimpan di file `database/database.sqlite`. Hapus file itu kalau mau mulai dari awal.
- Untuk mematikan aplikasi, tekan `Ctrl + C` di terminal.
- Aplikasi hanya bisa dibuka dari komputermu sendiri, karena aplikasi ini menjalankan kode
  yang kamu ketik. Ini disengaja supaya aman.

### Mengubah pengaturan

Salin `.env.example` menjadi `.env`, lalu ubah isinya. Contohnya `APP_PORT=8080` untuk memakai port lain.

| Pengaturan | Arti | Bawaan |
|---|---|---|
| `APP_PORT` | nomor port | `8000` |
| `APP_HOST` | alamat yang didengar server; biarkan `127.0.0.1` kecuali di dalam Docker | `127.0.0.1` |
| `APP_MODE` | `local` (lengkap) atau `public` (hanya baca, cek jawaban dimatikan) | `local` |
| `APP_LOGIN` | `true` = semua halaman harus login dulu; wajib kalau `APP_HOST` bukan `127.0.0.1` | `false` |
| `APP_URL` | alamat publik kalau dipasang di belakang nginx, misalnya `https://belajar.dwika.tech` | kosong |
| `DATABASE_URL` | lokasi file database progres | `sqlite://database/database.sqlite?mode=rwc` |
| `RUST_LOG` | seberapa banyak log yang ditampilkan | `info` |

### Untuk pengembang

Sebelum mengirim perubahan, jalankan pemeriksaan yang sama dengan yang dijalankan GitHub:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Menambah pelajaran: buat file Markdown baru di `resources/lessons/<materi>/<nn-modul>/`.
Urutan mengikuti nama file, jadi beri awalan angka (`01-`, `02-`, ...). Materi baru cukup berupa
folder baru di `resources/lessons` dengan `README.md` berisi judul dan deskripsinya.

Menambah latihan: buat tiga file dengan nama yang sama, yaitu `exercises/starters/<id>.rs`
(kode awal dan petunjuk), `exercises/tests/<id>.rs` (test), dan `exercises/solutions/<id>.rs`
(kunci jawaban). Setelah itu tulis link `[judul](/exercises/<id>)` di pelajarannya.

Menambah latihan SQL: buat `exercises/sql/starters/<id>.sql` (petunjuk di komentar `--` paling atas,
lalu kode awal) dan `exercises/sql/tests/<id>.sql` (kunci jawaban). Untuk latihan yang mengubah data,
tulis baris `-- @cek` di kunci jawaban, lalu query yang hasilnya dibandingkan setelah jawaban dijalankan.
Test `every_exercise_has_working_answer_and_unsolved_starter` memeriksa semua latihan SQL.

Menambah latihan QA atau AI: buat `exercises/qa/starters/<id>.txt` (petunjuk di komentar `//` paling atas, lalu
format jawaban), `exercises/qa/tests/<id>.json` (aturan pengecekan: `isian` atau `tabel`), dan
`exercises/qa/solutions/<id>.txt` (kunci jawaban). Test dengan nama yang sama di
`src/app/services/qa_runner.rs` memeriksa semuanya. Id latihan AI diawali `ai`.

## Versi online dan deploy otomatis

Versi online di https://belajar.dwika.tech adalah aplikasi lengkap: pelajaran bisa dibaca dan
jawaban latihan bisa dicek. Karena mengecek jawaban berarti menjalankan kode yang diketik,
pintunya dikunci: setiap halaman meminta login dulu. Akun dibuat oleh pengelola server,
tidak ada pendaftaran sendiri. Progres dan jawaban disimpan satu untuk semua akun, jadi
berikan akun hanya ke orang yang memang memakainya bersama.

Container di server juga dibatasi: tidak berjalan sebagai root, tidak bisa mengunduh crate,
dan memori, CPU, serta jumlah prosesnya dibatasi.

Setiap kali ada push ke branch `main`, GitHub Actions bekerja seperti ban berjalan di pabrik:

1. **Periksa**: menjalankan `cargo fmt`, `cargo clippy`, `cargo test`, dan memastikan semua
   kunci jawaban latihan lulus.
2. **Bungkus**: membuat image Docker di server GitHub (lihat `Dockerfile`), lalu menyimpannya
   di GitHub Container Registry (`ghcr.io/tosdwika/belajar`).
3. **Kirim**: masuk ke server lewat SSH, mengambil image baru, lalu menyalakan container baru.
   Progres dan jawaban ada di volume Docker (`sinau-database`, `sinau-work`), jadi tidak hilang.
4. **Cek**: memastikan halaman depan bisa dibuka. Kalau gagal, deploy ditandai merah dan
   log container ditampilkan.

Secret yang dibutuhkan di GitHub (Settings, Secrets and variables, Actions):
`SSH_HOST`, `SSH_PORT`, `SSH_USERNAME`, `SSH_PASSWORD`.

Di server, nginx meneruskan `belajar.dwika.tech` ke container yang hanya dibuka di `127.0.0.1:8096`,
dan membatasi percobaan login supaya password tidak bisa ditebak beramai-ramai.

Untuk membuat akun, atau mengganti password akun yang sudah ada, jalankan di server:

```sh
docker exec -it sinau rust-learn user:create namapengguna
```

Password diketik dua kali dan tidak tampil di layar. Mengganti password otomatis
mengeluarkan semua login lama akun itu.

Di laptop, login biasanya tidak perlu. Kalau ingin mencobanya, isi `APP_LOGIN=true` di `.env`,
lalu buat akun dengan `cargo run -- user:create namapengguna`.

## Lisensi

Font Nunito memakai SIL Open Font License (lihat `public/fonts/Nunito-OFL.txt`).

&copy; dwika.tech
