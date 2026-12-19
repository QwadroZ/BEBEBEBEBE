pub mod cities;
pub mod error;
pub mod handlers;
pub mod models;
pub mod transform;
pub mod weather_api;
pub mod weather_codes;

use crate::error::AppError;
use axum::http::{StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use std::path::PathBuf;
use tower_http::services::ServeDir;
use tower_http::trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer};
use tower_http::LatencyUnit;
use tracing::Level;

pub fn frontend_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend")
}

/// Сборка приложения: API-роутеры, JSON 404 для `/api/*`, статика и HTML 404.
pub fn app() -> Router {
    let frontend = frontend_dir();
    let not_found = Router::new().fallback(page_not_found);
    Router::new()
        .merge(handlers::health::router())
        .merge(handlers::cities::router())
        .merge(handlers::forecast::router())
        .route("/api/*rest", any(api_not_found))
        .fallback_service(ServeDir::new(&frontend).not_found_service(not_found))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(
                    DefaultOnResponse::new()
                        .level(Level::INFO)
                        .latency_unit(LatencyUnit::Millis),
                ),
        )
}

/// Неизвестный маршрут `/api/*` — JSON-ответ 404 в едином формате ошибок.
async fn api_not_found(uri: Uri) -> Response {
    tracing::warn!(path = %uri.path(), "неизвестный API-маршрут");
    AppError::RouteNotFound("Маршрут не найден".to_string()).into_response()
}

/// Неизвестный путь вне `/api` — HTML-страница 404.
async fn page_not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        Html(include_str!("../../frontend/404.html")),
    )
        .into_response()
}
