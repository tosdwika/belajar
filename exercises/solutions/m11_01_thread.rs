use std::thread;

fn jumlah_di_thread(angka: Vec<u64>) -> u64 {
    let pekerja = thread::spawn(move || angka.iter().sum::<u64>());
    pekerja.join().unwrap()
}
