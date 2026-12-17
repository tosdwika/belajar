// # Ambil angka genap
//
// `ambil_genap` harus mengembalikan `Vec` baru berisi angka genap saja, urutannya tetap.
//
// Contoh: `[1, 2, 3, 4, 6]` menjadi `[2, 4, 6]`.
//
// Ada dua error. Perbaiki satu per satu, lalu cek lagi.

fn ambil_genap(angka: &[i32]) -> Vec<i32> {
    let hasil = Vec::new();
    for n in angka {
        if n % 2 == 0 {
            hasil.push(n);
        }
    }
    hasil
}
