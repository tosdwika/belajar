use std::sync::{Arc, Mutex};
use std::thread;

fn total_paralel(angka: Vec<u64>) -> u64 {
    let total = Arc::new(Mutex::new(0u64));
    let ukuran = angka.len().div_ceil(4).max(1);
    let mut pekerja = Vec::new();

    for bagian in angka.chunks(ukuran) {
        let bagian = bagian.to_vec();
        let total = Arc::clone(&total);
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
