fn ambil_genap(angka: &[i32]) -> Vec<i32> {
    let mut hasil = Vec::new();
    for n in angka {
        if n % 2 == 0 {
            hasil.push(*n);
        }
    }
    hasil
}
