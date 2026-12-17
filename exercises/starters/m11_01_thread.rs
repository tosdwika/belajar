// # Bawa data ke thread
//
// `jumlah_di_thread` menghitung jumlah angka di thread lain, tapi ditolak compiler.
//
// Thread bisa hidup lebih lama dari fungsinya, jadi datanya harus ikut dibawa. Ikuti saran `help:` di output.

use std::thread;

fn jumlah_di_thread(angka: Vec<u64>) -> u64 {
    let pekerja = thread::spawn(|| angka.iter().sum::<u64>());
    pekerja.join().unwrap()
}
