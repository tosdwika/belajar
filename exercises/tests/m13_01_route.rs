include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m13_01_route.rs"
));

use http_body_util::BodyExt as _;
use tower::ServiceExt as _;

async fn kirim(request: axum::http::Request<axum::body::Body>) -> (axum::http::StatusCode, String) {
    let response = routes().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn minta_get(uri: &str) -> axum::http::Request<axum::body::Body> {
    axum::http::Request::get(uri)
        .body(axum::body::Body::empty())
        .unwrap()
}

#[tokio::test]
async fn daftar_produk() {
    let (status, body) = kirim(minta_get("/products")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, "daftar produk");
}

#[tokio::test]
async fn detail_produk() {
    let (status, body) = kirim(minta_get("/products/7")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, r#"{"id":7,"nama":"Produk 7"}"#);
}

#[tokio::test]
async fn id_bukan_angka_ditolak() {
    let (status, _) = kirim(minta_get("/products/abc")).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
}
