// # Pabrik pengali
//
// `buat_pengali(3)` harus menghasilkan closure yang mengalikan angka dengan 3. Jadi `buat_pengali(3)(5)` hasilnya `15`.
//
// Closure-nya meminjam `n`, padahal `n` dibuang saat fungsi selesai. Ikuti saran `help:` dari compiler.

fn buat_pengali(n: i32) -> impl Fn(i32) -> i32 {
    |x| x * n
}
