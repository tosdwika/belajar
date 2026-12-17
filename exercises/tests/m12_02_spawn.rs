include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m12_02_spawn.rs"
));

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn urutan_hasil_tetap() {
    assert_eq!(kali_dua_semua(vec![1, 2, 3, 10]).await, vec![2, 4, 6, 20]);
    assert_eq!(kali_dua_semua(Vec::new()).await, Vec::<u64>::new());
}
