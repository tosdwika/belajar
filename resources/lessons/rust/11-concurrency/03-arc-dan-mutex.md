# Arc dan Mutex: berbagi data antar thread

**Intinya:** `Arc` membuat satu nilai bisa dimiliki banyak thread. `Mutex` memastikan hanya satu thread yang mengubahnya dalam satu waktu.

**Analogi:** satu papan skor dipakai bersama oleh beberapa juri. `Arc` memberi setiap juri akses ke papan yang sama. `Mutex` adalah spidol tunggal: juri harus memegang spidol dulu sebelum menulis, yang lain menunggu.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let skor = Arc::new(Mutex::new(0));
    let mut juri = Vec::new();

    for _ in 0..4 {
        let skor = Arc::clone(&skor);
        juri.push(thread::spawn(move || {
            let mut papan = skor.lock().unwrap(); // ambil spidol
            *papan += 10;
        })); // spidol otomatis dikembalikan di sini
    }

    for j in juri {
        j.join().unwrap();
    }
    println!("skor akhir {}", *skor.lock().unwrap()); // 40
}
```

- `Arc` (*Atomic Reference Counted*) sama seperti `Rc`, tapi aman dipakai banyak thread.
- `.lock()` menunggu giliran, lalu memberi akses untuk mengubah. Akses dilepas otomatis saat variabelnya selesai dipakai.

## Send dan Sync versi bayi

Rust mengecek saat compile apakah sebuah tipe aman dibawa ke thread lain (`Send`) dan aman dibaca bersama dari banyak thread (`Sync`). `Rc` tidak aman, karena hitungan pemiliknya bisa kacau kalau diubah dua thread sekaligus. Karena itu, compiler menolak `Rc` di dalam `thread::spawn`.

Kesalahan berbagi data antar thread (*data race*) di bahasa lain baru ketahuan saat program jalan, kadang hanya sesekali. Di Rust, kesalahan ini sudah ditolak saat compile.

## Di Laravel ini seperti...

Mirip `Cache::lock('skor')->get(...)` di Laravel: hanya satu proses yang boleh mengubah data pada satu waktu. Bedanya, di Rust aturan ini dicek compiler.

## Coba sendiri

[Latihan: Hitung bersama](/exercises/m11_02_arc_mutex)

## Kalau error

```text
error[E0277]: `Rc<Mutex<u64>>` cannot be sent between threads safely
```

`Rc` tidak boleh dibawa ke thread lain. Ganti dengan `Arc`.
