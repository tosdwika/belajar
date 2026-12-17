# Thread dan channel

**Intinya:** thread menjalankan pekerjaan bersamaan. Channel adalah pipa untuk mengirim pesan antar thread.

**Analogi:** dapur dengan beberapa koki. Setiap koki (thread) memasak sendiri-sendiri, lalu menaruh masakan di jendela pengambilan (channel) untuk diantar pelayan.

```rust
use std::thread;

fn main() {
    let daftar = vec![1, 2, 3];

    let koki = thread::spawn(move || {
        // move: daftar dibawa masuk ke thread
        let total: i32 = daftar.iter().sum();
        total
    });

    let hasil = koki.join().unwrap(); // tunggu thread selesai, ambil hasilnya
    println!("total {hasil}");
}
```

- `thread::spawn` menerima closure, lalu menjalankannya di thread baru.
- `move` wajib kalau closure memakai variabel dari luar. Thread bisa hidup lebih lama dari fungsi pembuatnya, jadi variabelnya harus dibawa, bukan dipinjam.
- `.join()` menunggu thread selesai dan mengambil hasilnya.

## Channel

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (kirim, terima) = mpsc::channel();

    for nomor in 1..=3 {
        let kirim = kirim.clone(); // setiap thread punya pengirim sendiri
        thread::spawn(move || {
            kirim.send(format!("pesanan {nomor} siap")).unwrap();
        });
    }
    drop(kirim); // tutup pengirim asli supaya perulangan di bawah bisa selesai

    for pesan in terima {
        println!("{pesan}");
    }
}
```

`mpsc` artinya *multiple producer, single consumer*: banyak pengirim, satu penerima. Urutan pesan bisa berbeda setiap kali program dijalankan.

## Di Laravel ini seperti...

PHP biasa berjalan satu alur per request. Yang paling mirip adalah queue worker: pekerjaan dikirim lewat antrian (mirip channel), lalu dikerjakan worker terpisah.

## Coba sendiri

[Latihan: Bawa data ke thread](/exercises/m11_01_thread)

## Kalau error

```text
error[E0373]: closure may outlive the current function, but it borrows `angka`
```

Tambahkan `move` di depan closure, supaya datanya ikut dibawa ke thread.
