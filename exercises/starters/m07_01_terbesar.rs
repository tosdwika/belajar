// # Nilai terbesar
//
// `terbesar` harus mencari nilai paling besar di dalam daftar, untuk tipe apa saja: angka bulat, angka desimal, atau huruf.
//
// Kodenya belum bisa di-compile karena `T` belum punya syarat. Baca saran `help:` di output, lalu tambahkan syaratnya. Mungkin ada dua syarat yang dibutuhkan.

fn terbesar<T>(daftar: &[T]) -> T {
    let mut paling = daftar[0];
    for &item in daftar {
        if item > paling {
            paling = item;
        }
    }
    paling
}
