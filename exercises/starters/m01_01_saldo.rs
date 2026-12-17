// # Saldo yang bisa bertambah
//
// Fungsi `saldo_akhir` mengubah saldo dua kali, tapi kodenya belum bisa di-compile.
// Klik **Cek jawaban**, baca errornya, lalu perbaiki dengan satu kata.
//
// Hasil akhirnya harus `1300`.

fn saldo_akhir() -> i32 {
    let saldo = 1000;
    saldo = saldo + 500;
    saldo = saldo - 200;
    saldo
}
