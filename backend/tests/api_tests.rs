use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tower::ServiceExt;

const SAMPLE: &str = r#"{
  "current": {"temperature_2m": 21.4, "apparent_temperature": 20.1, "relative_humidity_2m": 54, "weather_code": 1, "pressure_msl": 997.1, "wind_speed_10m": 3.5},
  "daily": {"time": ["2026-12-18","2026-12-19","2026-12-20","2026-12-21","2026-12-22"], "temperature_2m_max": [23.0,22.0,21.0,20.0,19.0], "temperature_2m_min": [14.2,13.0,12.0,11.0,10.0]}
}"#;

struct MockOpenMeteo {
    base_url: String,
    requests: Arc<AtomicUsize>,
}

/// Локальный мок Open-Meteo: отвечает заданным статусом и телом на любой запрос.
async fn start_mock(status: u16, body: &'static str) -> MockOpenMeteo {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else { break; };
            let counter = counter.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 8192];
                let _ = socket.read(&mut buf).await;
                counter.fetch_add(1, Ordering::SeqCst);
                let reason = if status == 200 { "OK" } else { "Error" };
                let head = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(body.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    MockOpenMeteo { base_url: format!("http://{}", addr), requests }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }));
    (status, value)
}

#[tokio::test]
async fn api_scenarios_with_mock_openmeteo() {
    // 1. Успешные сценарии на валидном ответе мока.
    let mock = start_mock(200, SAMPLE).await;
    std::env::set_var("OPEN_METEO_BASE_URL", &mock.base_url);
    let app = weather_backend::app();

    let (status, body) = get(&app, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok" }));

    let (status, body) = get(&app, "/api/cities").await;
    assert_eq!(status, StatusCode::OK);
    let cities = body.as_array().expect("массив городов");
    assert_eq!(cities.len(), 6);
    assert_eq!(cities[0]["id"], "moscow");
    assert_eq!(cities[0]["name"], "Москва");
    assert_eq!(cities[0]["country"], "Россия");
    assert_eq!(cities[0]["temperature"], 21.4);
    assert_eq!(cities[0]["weather_code"], 1);
    assert_eq!(cities[0]["weather_text"], "Преимущественно ясно");
    assert_eq!(cities[0]["weather_icon"], "🌤️");
    assert_eq!(mock.requests.load(Ordering::SeqCst), 6);

    let (status, body) = get(&app, "/api/weather/moscow").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["city"]["name"], "Москва");
    assert_eq!(body["city"]["country"], "Россия");
    assert_eq!(body["current"]["temperature"], 21.4);
    assert_eq!(body["current"]["apparent_temperature"], 20.1);
    assert_eq!(body["current"]["wind_speed"], 3.5);
    assert_eq!(body["current"]["humidity"], 54);
    assert_eq!(body["current"]["pressure_mmhg"], 748);
    let daily = body["daily"].as_array().unwrap();
    assert_eq!(daily.len(), 5);
    assert_eq!(daily[0]["date"], "2026-12-18");
    assert_eq!(daily[0]["temperature_max"], 23.0);
    assert_eq!(daily[0]["temperature_min"], 14.2);

    // 2. Неизвестный город и неизвестный API-маршрут.
    let (status, body) = get(&app, "/api/weather/unknown").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "city_not_found");

    let (status, body) = get(&app, "/api/unknown").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");

    // 3. Мок отвечает 500 → 502 upstream_error.
    let mock_err = start_mock(500, r#"{"error":"boom"}"#).await;
    std::env::set_var("OPEN_METEO_BASE_URL", &mock_err.base_url);
    let (status, body) = get(&app, "/api/weather/moscow").await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["error"]["code"], "upstream_error");

    // 4. Мок отвечает невалидным JSON → 502 upstream_error.
    let mock_bad = start_mock(200, "not-a-json").await;
    std::env::set_var("OPEN_METEO_BASE_URL", &mock_bad.base_url);
    let (status, body) = get(&app, "/api/cities").await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["error"]["code"], "upstream_error");
}
