use axum::{extract::Path, http::StatusCode, routing::get, Router};

pub fn router() -> Router {
    Router::new().route("/api/weather/:id", get(get_forecast))
}

// Заглушка: реализация в Issue #10.
async fn get_forecast(Path(_id): Path<String>) -> (StatusCode, &'static str) {
    (StatusCode::NOT_IMPLEMENTED, "Not Implemented")
}
