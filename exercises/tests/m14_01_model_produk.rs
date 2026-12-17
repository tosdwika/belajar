include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m14_01_model_produk.rs"
));

async fn db_baru() -> sqlx::SqlitePool {
    // Satu koneksi saja: setiap koneksi :memory: punya database sendiri.
    let db = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::query(
        "CREATE TABLE products (id INTEGER PRIMARY KEY AUTOINCREMENT, nama TEXT NOT NULL, harga INTEGER NOT NULL)",
    )
    .execute(&db)
    .await
    .unwrap();
    db
}

#[tokio::test]
async fn find_produk_yang_ada_dan_tidak_ada() {
    let db = db_baru().await;
    let id = Produk::create(&db, "Kopi", 18_000).await.unwrap();

    assert_eq!(
        Produk::find(&db, id).await.unwrap(),
        Some(Produk {
            id,
            nama: String::from("Kopi"),
            harga: 18_000
        })
    );
    assert_eq!(Produk::find(&db, 999).await.unwrap(), None);
}

#[tokio::test]
async fn delete_hanya_sekali() {
    let db = db_baru().await;
    let kopi = Produk::create(&db, "Kopi", 18_000).await.unwrap();
    Produk::create(&db, "Teh", 8_000).await.unwrap();

    assert!(Produk::delete(&db, kopi).await.unwrap());
    assert!(!Produk::delete(&db, kopi).await.unwrap());

    let sisa = Produk::all(&db).await.unwrap();
    assert_eq!(sisa.len(), 1);
    assert_eq!(sisa[0].nama, "Teh");
}
