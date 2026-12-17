// # Hitung bersama
//
// `total_paralel` membagi angka menjadi 4 bagian, lalu menjumlahkannya di 4 thread. Hasilnya ditambahkan ke satu total bersama.
//
// Kodenya memakai `Rc`, yang tidak aman untuk thread. Ganti dengan `Arc` (jangan lupa `use`-nya).

use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn total_paralel(angka: Vec<u64>) -> u64 {
    let total = Rc::new(Mutex::new(0u64));
    let ukuran = angka.len().div_ceil(4).max(1);
    let mut pekerja = Vec::new();

    for bagian in angka.chunks(ukuran) {
        let bagian = bagian.to_vec();
        let total = Rc::clone(&total);
        pekerja.push(thread::spawn(move || {
            let jumlah: u64 = bagian.iter().sum();
            *total.lock().unwrap() += jumlah;
        }));
    }

    for p in pekerja {
        p.join().unwrap();
    }
    *total.lock().unwrap()
}
