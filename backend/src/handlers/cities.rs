use crate::cities;
use crate::error::AppError;
use crate::models::CityWeather;
use crate::transform;
use crate::weather_api;
use axum::{routing::get, Json, Router};

pub fn router() -> Router {
    Router::new().route("/api/cities", get(list_cities))
}

/// `GET /api/cities` — текущая погода по всем городам каталога.
/// Запросы к Open-Meteo выполняются параллельно, порядок городов сохраняется.
async fn list_cities() -> Result<Json<Vec<CityWeather>>, AppError> {
    let mut set = tokio::task::JoinSet::new();
    for (idx, city) in cities::all().iter().enumerate() {
        let city = *city;
        set.spawn(async move {
            let raw = weather_api::fetch_weather(city.latitude, city.longitude).await?;
            let item = transform::to_city_weather(&city, &raw)?;
            Ok::<(usize, CityWeather), AppError>((idx, item))
        });
    }

    let mut items: Vec<(usize, CityWeather)> = Vec::with_capacity(cities::all().len());
    while let Some(joined) = set.join_next().await {
        let pair = joined.map_err(|e| AppError::Internal(format!("Ошибка фоновой задачи: {e}")))??;
        items.push(pair);
    }
    items.sort_by_key(|(idx, _)| *idx);
    Ok(Json(items.into_iter().map(|(_, item)| item).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CityWeather;

    #[test]
    fn city_weather_serializes_to_contract_fields() {
        let item = CityWeather {
            id: "moscow".into(),
            name: "Москва".into(),
            country: "Россия".into(),
            temperature: 21.4,
            weather_code: 1,
            weather_text: "Преимущественно ясно".into(),
            weather_icon: "🌤️".into(),
        };
        let v = serde_json::to_value(&item).unwrap();
        let obj = v.as_object().unwrap();
        for key in ["id", "name", "country", "temperature", "weather_code", "weather_text", "weather_icon"] {
            assert!(obj.contains_key(key), "нет поля {key}");
        }
        assert_eq!(obj.len(), 7);
        assert_eq!(v["weather_code"], 1);
    }
}
