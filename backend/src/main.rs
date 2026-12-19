use tracing_subscriber::EnvFilter;
use weather_backend::app;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("не удалось занять 127.0.0.1:3000");
    tracing::info!("сервер запущен на http://127.0.0.1:3000");
    axum::serve(listener, app()).await.expect("ошибка сервера");
}
