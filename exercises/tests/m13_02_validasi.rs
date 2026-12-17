include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m13_02_validasi.rs"
));

use http_body_util::BodyExt as _;
use tower::ServiceExt as _;

async fn kirim(request: axum::http::Request<axum::body::Body>) -> (axum::http::StatusCode, String) {
    let response = routes().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn minta_post_json(uri: &str, json: &str) -> axum::http::Request<axum::body::Body> {
    axum::http::Request::post(uri)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(json.to_string()))
        .unwrap()
}

#[tokio::test]
async fn data_benar_dibuat() {
    let (status, body) = kirim(minta_post_json(
        "/products",
        r#"{"nama":"Kopi","harga":18000}"#,
    ))
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    assert_eq!(body, r#"{"id":1,"nama":"Kopi","harga":18000}"#);
}

#[tokio::test]
async fn nama_kosong_ditolak() {
    let (status, body) = kirim(minta_post_json(
        "/products",
        r#"{"nama":"   ","harga":18000}"#,
    ))
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, "nama wajib diisi");
}

#[tokio::test]
async fn harga_nol_ditolak() {
    let (status, body) = kirim(minta_post_json("/products", r#"{"nama":"Kopi","harga":0}"#)).await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, "harga harus lebih dari 0");
}

#[tokio::test]
async fn kolom_kurang_ditolak_axum() {
    let (status, _) = kirim(minta_post_json("/products", r#"{"nama":"Kopi"}"#)).await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
}
