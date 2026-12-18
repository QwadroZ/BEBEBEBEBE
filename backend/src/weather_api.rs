use crate::error::AppError;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

pub const DEFAULT_BASE_URL: &str = "https://api.open-meteo.com";

#[derive(Debug, Clone, Deserialize)]
pub struct OpenMeteoResponse {
    pub current: Option<CurrentData>,
    pub daily: Option<DailyData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CurrentData {
    pub temperature_2m: Option<f64>,
    pub apparent_temperature: Option<f64>,
    pub relative_humidity_2m: Option<f64>,
    pub weather_code: Option<i64>,
    pub pressure_msl: Option<f64>,
    pub wind_speed_10m: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DailyData {
    #[serde(default)]
    pub time: Vec<String>,
    #[serde(default)]
    pub temperature_2m_max: Vec<Option<f64>>,
    #[serde(default)]
    pub temperature_2m_min: Vec<Option<f64>>,
}

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("не удалось создать HTTP-клиент")
});

/// Базовый URL Open-Meteo; можно переопределить через `OPEN_METEO_BASE_URL` (для тестов).
pub fn base_url() -> String {
    std::env::var("OPEN_METEO_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string())
}

/// URL запроса прогноза: ветер в м/с (`wind_speed_unit=ms`), 5 дней, часовой пояс города.
pub fn build_url(lat: f64, lon: f64) -> String {
    format!(
        "{}/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,pressure_msl,wind_speed_10m&daily=temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto&wind_speed_unit=ms",
        base_url().trim_end_matches('/')
    )
}

/// Проверка HTTP-статуса ответа Open-Meteo.
pub fn ensure_success(status: reqwest::StatusCode) -> Result<(), AppError> {
    if status.is_success() {
        Ok(())
    } else {
        Err(AppError::Upstream(format!("Open-Meteo вернул HTTP {status}")))
    }
}

/// Разбор тела ответа Open-Meteo; невалидный JSON превращается в `upstream_error`.
pub fn parse_forecast(bytes: &[u8]) -> Result<OpenMeteoResponse, AppError> {
    serde_json::from_slice(bytes)
        .map_err(|e| AppError::Upstream(format!("Некорректный JSON от Open-Meteo: {e}")))
}

pub async fn fetch_weather(lat: f64, lon: f64) -> Result<OpenMeteoResponse, AppError> {
    let resp = CLIENT
        .get(build_url(lat, lon))
        .send()
        .await
        .map_err(|e| {
            tracing::error!(lat, lon, error = %e, "ошибка сети при запросе к Open-Meteo");
            AppError::from(e)
        })?;
    let status = resp.status();
    if let Err(err) = ensure_success(status) {
        tracing::error!(lat, lon, %status, "Open-Meteo вернул неуспешный статус");
        return Err(err);
    }
    let bytes = resp.bytes().await.map_err(|e| {
        tracing::error!(lat, lon, error = %e, "не удалось прочитать тело ответа Open-Meteo");
        AppError::from(e)
    })?;
    parse_forecast(&bytes).map_err(|err| {
        tracing::error!(lat, lon, "некорректный JSON от Open-Meteo");
        err
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_contains_required_params() {
        let url = build_url(55.7558, 37.6173);
        for part in [
            "/v1/forecast",
            "latitude=55.7558",
            "longitude=37.6173",
            "current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,pressure_msl,wind_speed_10m",
            "daily=temperature_2m_max,temperature_2m_min",
            "forecast_days=5",
            "timezone=auto",
            "wind_speed_unit=ms",
        ] {
            assert!(url.contains(part), "в URL нет {part}: {url}");
        }
    }

    #[test]
    fn parses_sample_response() {
        let sample = r#"{
            "current": {"temperature_2m": 21.4, "apparent_temperature": 20.1, "relative_humidity_2m": 54, "weather_code": 1, "pressure_msl": 997.1, "wind_speed_10m": 3.5},
            "daily": {"time": ["2026-12-16","2026-12-17","2026-12-18","2026-12-19","2026-12-20"], "temperature_2m_max": [23.0,22.0,21.0,20.0,19.0], "temperature_2m_min": [14.2,13.0,12.0,11.0,10.0]}
        }"#;
        let raw: OpenMeteoResponse = serde_json::from_str(sample).unwrap();
        let cur = raw.current.expect("current");
        assert_eq!(cur.weather_code, Some(1));
        assert_eq!(cur.wind_speed_10m, Some(3.5));
        let daily = raw.daily.expect("daily");
        assert_eq!(daily.time.len(), 5);
        assert_eq!(daily.temperature_2m_max.len(), 5);
        assert_eq!(daily.temperature_2m_min.len(), 5);
    }

    #[test]
    fn non_success_status_is_upstream_error() {
        assert!(ensure_success(reqwest::StatusCode::OK).is_ok());
        for code in [400u16, 429, 500, 503] {
            let err = ensure_success(reqwest::StatusCode::from_u16(code).unwrap()).unwrap_err();
            assert!(matches!(err, AppError::Upstream(_)), "статус {code}");
        }
    }

    #[test]
    fn invalid_json_is_upstream_error() {
        let err = parse_forecast(b"not a json").unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
        let err2 = parse_forecast(b"{\"current\": ").unwrap_err();
        assert!(matches!(err2, AppError::Upstream(_)));
    }
}
