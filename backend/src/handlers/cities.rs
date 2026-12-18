use axum::{http::StatusCode, routing::get, Router};

pub fn router() -> Router {
    Router::new().route("/api/cities", get(list_cities))
}

// Заглушка: реализация в Issue #9.
async fn list_cities() -> (StatusCode, &'static str) {
    (StatusCode::NOT_IMPLEMENTED, "Not Implemented")
}
