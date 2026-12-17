include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/",
    env!("JAWABAN_DIR"),
    "/m15_02_not_found.rs"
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
async fn produk_ada() {
    let (status, body) = kirim(minta_get("/products/2")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, r#"{"id":2,"nama":"Teh"}"#);
}

#[tokio::test]
async fn produk_tidak_ada_404() {
    let (status, _) = kirim(minta_get("/products/99")).await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
}
