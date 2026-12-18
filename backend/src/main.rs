mod cities;
mod error;
mod handlers;
mod models;
mod transform;
mod weather_api;
mod weather_codes;

use axum::Router;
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
    let app = Router::new()
        .merge(handlers::health::router())
        .merge(handlers::cities::router())
        .merge(handlers::forecast::router())
        .fallback_service(
            ServeDir::new(&frontend).not_found_service(ServeFile::new(frontend.join("404.html"))),
        )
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
