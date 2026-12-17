// # Kumpulkan hasil tugas
//
// `kali_dua_semua` menjalankan satu tugas Tokio untuk setiap angka. Setiap tugas mengalikan angkanya dengan 2.
//
// Masalahnya, yang dimasukkan ke `hasil` masih "struk pengambilan" (`JoinHandle`), bukan angkanya. Ambil hasil setiap tugas dengan `.await.unwrap()`.

async fn kali_dua_semua(angka: Vec<u64>) -> Vec<u64> {
    let mut tugas = Vec::new();
    for n in angka {
        tugas.push(tokio::spawn(async move { n * 2 }));
    }

    let mut hasil = Vec::new();
    for t in tugas {
        hasil.push(t);
    }
    hasil
}
