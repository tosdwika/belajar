include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m03_02_status.rs"
));

#[test]
fn semua_status_punya_keterangan() {
    assert_eq!(keterangan(&StatusPesanan::Baru), "Menunggu diproses");
    assert_eq!(
        keterangan(&StatusPesanan::Dikirim {
            kurir: String::from("JNE")
        }),
        "Dalam perjalanan bersama JNE"
    );
    assert_eq!(keterangan(&StatusPesanan::Selesai), "Sudah diterima");
    assert_eq!(
        keterangan(&StatusPesanan::Batal(String::from("stok habis"))),
        "Dibatalkan: stok habis"
    );
}
