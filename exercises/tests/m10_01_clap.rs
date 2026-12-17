include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m10_01_clap.rs"
));

fn baca(argumen: &[&str]) -> Result<Perintah, clap::Error> {
    <Cli as clap::Parser>::try_parse_from(argumen).map(|cli| cli.perintah)
}

#[test]
fn perintah_lama_tetap_jalan() {
    assert_eq!(
        baca(&["todo", "tambah", "beli susu"]).unwrap(),
        Perintah::Tambah {
            judul: String::from("beli susu")
        }
    );
    assert_eq!(baca(&["todo", "daftar"]).unwrap(), Perintah::Daftar);
}

#[test]
fn perintah_selesai() {
    assert_eq!(
        baca(&["todo", "selesai", "2"]).unwrap(),
        Perintah::Selesai { nomor: 2 }
    );
}

#[test]
fn nomor_harus_angka() {
    assert!(baca(&["todo", "selesai", "dua"]).is_err());
}
