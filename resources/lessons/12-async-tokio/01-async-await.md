# async dan await

**Intinya:** fungsi `async` tidak langsung jalan. Hasilnya baru diambil saat ditunggu dengan `.await`. Selama menunggu, program bisa mengerjakan hal lain.

**Analogi:** pelayan restoran mencatat pesanan meja 1, menyerahkannya ke dapur, lalu langsung melayani meja 2 tanpa berdiri menunggu di depan dapur. Saat masakan meja 1 siap, dia kembali mengantarnya.

Rust butuh *runtime* untuk menjalankan kode async. Yang paling banyak dipakai di dunia kerja adalah Tokio.

```text
cargo add tokio --features full
```

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn ambil_cuaca() -> String {
    sleep(Duration::from_millis(500)).await; // pura-pura menunggu jaringan
    String::from("cerah")
}

async fn ambil_kurs() -> u32 {
    sleep(Duration::from_millis(500)).await;
    16_000
}

#[tokio::main]
async fn main() {
    // Satu per satu: total sekitar 1 detik
    let cuaca = ambil_cuaca().await;
    let kurs = ambil_kurs().await;
    println!("{cuaca} {kurs}");

    // Bersamaan: total sekitar 0,5 detik
    let (cuaca, kurs) = tokio::join!(ambil_cuaca(), ambil_kurs());
    println!("{cuaca} {kurs}");
}
```

- `#[tokio::main]` menyiapkan runtime Tokio supaya `main` boleh `async`.
- `.await` artinya "tunggu hasilnya di sini". Selama menunggu, Tokio boleh menjalankan pekerjaan lain.
- `tokio::join!` menjalankan beberapa pekerjaan sekaligus, lalu menunggu semuanya selesai.
- Pakai `tokio::time::sleep`, bukan `std::thread::sleep`. Yang kedua membuat seluruh thread berhenti, termasuk pekerjaan lain.

Async cocok untuk pekerjaan yang banyak **menunggu**: jaringan, database, file. Untuk hitungan berat, async tidak membuat program lebih cepat.

## Di Laravel ini seperti...

PHP biasa menunggu setiap query atau HTTP request sampai selesai satu per satu. `tokio::join!` mirip `Http::pool(...)` di Laravel, yang mengirim beberapa HTTP request sekaligus.

## Coba sendiri

[Latihan: Ambil data bersamaan](/exercises/m12_01_join)
