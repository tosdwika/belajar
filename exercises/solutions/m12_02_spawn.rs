async fn kali_dua_semua(angka: Vec<u64>) -> Vec<u64> {
    let mut tugas = Vec::new();
    for n in angka {
        tugas.push(tokio::spawn(async move { n * 2 }));
    }

    let mut hasil = Vec::new();
    for t in tugas {
        hasil.push(t.await.unwrap());
    }
    hasil
}
