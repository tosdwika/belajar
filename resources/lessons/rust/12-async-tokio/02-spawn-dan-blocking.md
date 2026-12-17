# tokio::spawn dan spawn_blocking

**Intinya:** `tokio::spawn` menjalankan pekerjaan async di latar belakang. `spawn_blocking` memindahkan pekerjaan berat yang memblok ke thread khusus, supaya pekerjaan async lain tidak ikut macet.

**Analogi:** `spawn` itu memberi tugas ke pelayan lain dan menerima struk pengambilan (`JoinHandle`). `spawn_blocking` itu menyerahkan pekerjaan berat, seperti mencuci tumpukan piring, ke ruang belakang supaya pelayan tetap bebas melayani tamu.

```rust
#[tokio::main]
async fn main() {
    let mut tugas = Vec::new();
    for nomor in 1..=3 {
        // spawn mengembalikan JoinHandle: struk untuk mengambil hasilnya nanti
        tugas.push(tokio::spawn(async move { nomor * 10 }));
    }

    for t in tugas {
        let hasil = t.await.unwrap(); // tunggu, lalu ambil hasilnya
        println!("{hasil}");
    }

    // Pekerjaan berat yang memblok (hitungan panjang, kompres file, hash password)
    let hash = tokio::task::spawn_blocking(|| {
        (1..=1_000_000u64).sum::<u64>()
    })
    .await
    .unwrap();
    println!("{hash}");
}
```

- `.await` pada `JoinHandle` menghasilkan `Result`. Hasilnya `Err` kalau tugasnya panik.
- `async move` membawa variabel dari luar masuk ke tugas, sama seperti `thread::spawn(move || ...)`.

## tokio::select! (sekilas)

`select!` menunggu beberapa pekerjaan, lalu memakai yang **pertama** selesai. Biasanya dipakai untuk batas waktu:

```rust
tokio::select! {
    hasil = ambil_data() => println!("dapat {hasil}"),
    _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => println!("kelamaan"),
}
```

Aplikasi Sinau memakai ide yang sama saat menjalankan latihanmu: kalau test lebih dari 10 detik, prosesnya dihentikan (lihat `tokio::time::timeout` di `src/app/services/exercise_runner.rs`).

## Di Laravel ini seperti...

`tokio::spawn` mirip `dispatch(new KirimEmail(...))`: pekerjaan dijalankan terpisah dan request tidak menunggu. Bedanya, tugas Tokio berjalan di dalam proses yang sama, bukan lewat antrian dan worker terpisah.

## Coba sendiri

[Latihan: Kumpulkan hasil tugas](/exercises/m12_02_spawn)

## Kalau error

```text
error[E0308]: mismatched types
expected `Vec<u64>`, found `Vec<JoinHandle<u64>>`
```

Isinya masih struk pengambilan (`JoinHandle`), bukan hasilnya. Ambil hasilnya dengan `.await`, lalu `.unwrap()`.
