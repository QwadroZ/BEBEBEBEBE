use crate::cities;
use crate::error::AppError;
use crate::models::CityForecast;
use crate::transform;
use crate::weather_api;
use axum::extract::Path;
use axum::routing::get;
use axum::{Json, Router};

pub fn router() -> Router {
    Router::new().route("/api/weather/:id", get(get_forecast))
}

/// `GET /api/weather/{id}` — подробный прогноз по городу из каталога.
async fn get_forecast(Path(id): Path<String>) -> Result<Json<CityForecast>, AppError> {
    let city = cities::find_by_id(&id).ok_or_else(|| {
        tracing::warn!(city = %id, "запрошен неизвестный город");
        AppError::NotFound("Город не найден".to_string())
    })?;
    let raw = weather_api::fetch_weather(city.latitude, city.longitude)
        .await
        .map_err(|e| {
            tracing::error!(city = city.id, lat = city.latitude, lon = city.longitude, error = %e, "ошибка получения прогноза");
            e
        })?;
    let forecast = transform::to_city_forecast(city, &raw)?;
    Ok(Json(forecast))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CityInfo, CurrentWeather, DailyForecast};

    #[tokio::test]
    async fn unknown_city_returns_not_found() {
        let err = get_forecast(Path("unknown".into())).await.unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
        assert_eq!(err.status(), axum::http::StatusCode::NOT_FOUND);
        assert_eq!(err.code(), "city_not_found");
    }

    #[test]
    fn forecast_serializes_to_contract_shape() {
        let forecast = CityForecast {
            city: CityInfo { id: "moscow".into(), name: "Москва".into(), country: "Россия".into() },
            current: CurrentWeather {
                temperature: 21.4,
                apparent_temperature: 20.1,
                weather_code: 1,
                weather_text: "Преимущественно ясно".into(),
                weather_icon: "🌤️".into(),
                wind_speed: 3.5,
                humidity: 54,
                pressure_mmhg: 748,
            },
            daily: vec![DailyForecast { date: "2026-12-16".into(), temperature_max: 23.0, temperature_min: 14.2 }],
        };
        let v = serde_json::to_value(&forecast).unwrap();
        assert_eq!(v["city"]["name"], "Москва");
        assert_eq!(v["current"]["pressure_mmhg"], 748);
        assert_eq!(v["current"]["wind_speed"], 3.5);
        assert_eq!(v["daily"][0]["temperature_max"], 23.0);
        let cur = v["current"].as_object().unwrap();
        for key in ["temperature", "apparent_temperature", "weather_code", "weather_text", "weather_icon", "wind_speed", "humidity", "pressure_mmhg"] {
            assert!(cur.contains_key(key), "нет поля current.{key}");
        }
    }
}
