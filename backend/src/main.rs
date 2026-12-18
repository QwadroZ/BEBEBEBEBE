mod cities;
mod error;
mod handlers;
mod models;
mod transform;
mod weather_api;
mod weather_codes;

use axum::http::{StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::any;
use axum::{Json, Router};
use serde_json::json;
use std::net::SocketAddr;
use std::path::PathBuf;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer};
use tower_http::LatencyUnit;
use tracing::Level;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let frontend = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend");
    let not_found = Router::new().fallback(page_not_found);
    let app = Router::new()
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
        );

    let addr: SocketAddr = "127.0.0.1:3000".parse().expect("valid socket address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("не удалось занять 127.0.0.1:3000");
    tracing::info!("сервер запущен на http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("ошибка сервера");
}

/// Неизвестный маршрут `/api/*` — JSON-ответ 404 в едином формате ошибок.
async fn api_not_found(uri: Uri) -> Response {
    tracing::warn!(path = %uri.path(), "неизвестный API-маршрут");
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": { "code": "not_found", "message": "Маршрут не найден" } })),
    )
        .into_response()
}

/// Неизвестный путь вне `/api` — HTML-страница 404.
async fn page_not_found() -> Response {
    (StatusCode::NOT_FOUND, Html(include_str!("../../frontend/404.html"))).into_response()
}
