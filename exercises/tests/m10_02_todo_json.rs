include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m10_02_todo_json.rs"
));

fn tugas(judul: &str, selesai: bool) -> Tugas {
    Tugas {
        judul: judul.to_string(),
        selesai,
    }
}

#[test]
fn simpan_lalu_muat_hasilnya_sama() {
    let daftar = vec![tugas("beli susu", false), tugas("bayar listrik", true)];
    let json = simpan(&daftar).unwrap();
    assert_eq!(muat(&json).unwrap(), daftar);
}

#[test]
fn json_rusak_jadi_error() {
    assert!(muat("bukan json").is_err());
    assert!(muat(r#"[{"judul": "tanpa kolom selesai"}]"#).is_err());
}

#[test]
fn hapus_nomor_mulai_dari_satu() {
    let mut daftar = vec![tugas("a", false), tugas("b", false), tugas("c", false)];
    assert_eq!(hapus(&mut daftar, 2), Some(tugas("b", false)));
    assert_eq!(daftar, vec![tugas("a", false), tugas("c", false)]);
}

#[test]
fn nomor_yang_tidak_ada() {
    let mut daftar = vec![tugas("a", false)];
    assert_eq!(hapus(&mut daftar, 0), None);
    assert_eq!(hapus(&mut daftar, 5), None);
    assert_eq!(daftar.len(), 1);
}
