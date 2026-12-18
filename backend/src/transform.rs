use crate::cities::City;
use crate::error::AppError;
use crate::models::{CityForecast, CityInfo, CityWeather, CurrentWeather, DailyForecast};
use crate::weather_api::{CurrentData, OpenMeteoResponse};
use crate::weather_codes;

/// Коэффициент перевода гПа в мм рт. ст.
pub const HPA_TO_MMHG: f64 = 0.750062;

pub fn hpa_to_mmhg(hpa: f64) -> i64 {
    (hpa * HPA_TO_MMHG).round() as i64
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn current_block(raw: &OpenMeteoResponse) -> Result<&CurrentData, AppError> {
    raw.current
        .as_ref()
        .ok_or_else(|| AppError::Upstream("В ответе Open-Meteo нет блока current".into()))
}

fn need_f64(value: Option<f64>, field: &str) -> Result<f64, AppError> {
    value.ok_or_else(|| AppError::Upstream(format!("В ответе Open-Meteo отсутствует поле {field}")))
}

fn need_i64(value: Option<i64>, field: &str) -> Result<i64, AppError> {
    value.ok_or_else(|| AppError::Upstream(format!("В ответе Open-Meteo отсутствует поле {field}")))
}

/// Преобразование сырого ответа Open-Meteo в элемент списка городов.
pub fn to_city_weather(city: &City, raw: &OpenMeteoResponse) -> Result<CityWeather, AppError> {
    let cur = current_block(raw)?;
    let code = need_i64(cur.weather_code, "weather_code")?;
    let desc = weather_codes::describe(code);
    Ok(CityWeather {
        id: city.id.to_string(),
        name: city.name.to_string(),
        country: city.country.to_string(),
        temperature: round1(need_f64(cur.temperature_2m, "temperature_2m")?),
        weather_code: code,
        weather_text: desc.text.to_string(),
        weather_icon: desc.icon.to_string(),
    })
}

/// Преобразование сырого ответа Open-Meteo в подробный прогноз по городу.
pub fn to_city_forecast(city: &City, raw: &OpenMeteoResponse) -> Result<CityForecast, AppError> {
    let cur = current_block(raw)?;
    let code = need_i64(cur.weather_code, "weather_code")?;
    let desc = weather_codes::describe(code);

    let current = CurrentWeather {
        temperature: round1(need_f64(cur.temperature_2m, "temperature_2m")?),
        apparent_temperature: round1(need_f64(cur.apparent_temperature, "apparent_temperature")?),
        weather_code: code,
        weather_text: desc.text.to_string(),
        weather_icon: desc.icon.to_string(),
        wind_speed: round1(need_f64(cur.wind_speed_10m, "wind_speed_10m")?),
        humidity: need_f64(cur.relative_humidity_2m, "relative_humidity_2m")?.round() as i64,
        pressure_mmhg: hpa_to_mmhg(need_f64(cur.pressure_msl, "pressure_msl")?),
    };

    let daily_raw = raw
        .daily
        .as_ref()
        .ok_or_else(|| AppError::Upstream("В ответе Open-Meteo нет блока daily".into()))?;
    let days = daily_raw.time.len();
    if days != daily_raw.temperature_2m_max.len() || days != daily_raw.temperature_2m_min.len() {
        return Err(AppError::Upstream(
            "В ответе Open-Meteo не совпадают длины массивов daily".into(),
        ));
    }
    if days < 3 {
        return Err(AppError::Upstream(format!(
            "В прогнозе Open-Meteo недостаточно дней: {days} (ожидается 3–5)"
        )));
    }
    let mut daily = Vec::with_capacity(days);
    for i in 0..days {
        let max = daily_raw.temperature_2m_max[i]
            .ok_or_else(|| AppError::Upstream("Пустое значение temperature_2m_max".into()))?;
        let min = daily_raw.temperature_2m_min[i]
            .ok_or_else(|| AppError::Upstream("Пустое значение temperature_2m_min".into()))?;
        daily.push(DailyForecast {
            date: daily_raw.time[i].clone(),
            temperature_max: round1(max),
            temperature_min: round1(min),
        });
    }

    Ok(CityForecast {
        city: CityInfo {
            id: city.id.to_string(),
            name: city.name.to_string(),
            country: city.country.to_string(),
        },
        current,
        daily,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cities::find_by_id;
    use crate::weather_api::{CurrentData, DailyData};

    fn sample_raw() -> OpenMeteoResponse {
        OpenMeteoResponse {
            current: Some(CurrentData {
                temperature_2m: Some(21.44),
                apparent_temperature: Some(20.06),
                relative_humidity_2m: Some(54.4),
                weather_code: Some(1),
                pressure_msl: Some(1013.2),
                wind_speed_10m: Some(3.46),
            }),
            daily: Some(DailyData {
                time: vec!["2026-12-16".into(), "2026-12-17".into(), "2026-12-18".into(), "2026-12-19".into(), "2026-12-20".into()],
                temperature_2m_max: vec![Some(23.04), Some(22.0), Some(21.0), Some(20.0), Some(19.0)],
                temperature_2m_min: vec![Some(14.24), Some(13.0), Some(12.0), Some(11.0), Some(10.0)],
            }),
        }
    }

    #[test]
    fn pressure_conversion() {
        assert_eq!(hpa_to_mmhg(1013.2), 760);
        assert_eq!(hpa_to_mmhg(1000.0), 750);
        assert_eq!(hpa_to_mmhg(997.1), 748);
    }

    #[test]
    fn city_weather_fields() {
        let city = find_by_id("moscow").unwrap();
        let w = to_city_weather(city, &sample_raw()).unwrap();
        assert_eq!(w.id, "moscow");
        assert_eq!(w.name, "Москва");
        assert_eq!(w.country, "Россия");
        assert_eq!(w.temperature, 21.4);
        assert_eq!(w.weather_code, 1);
        assert_eq!(w.weather_text, "Преимущественно ясно");
        assert_eq!(w.weather_icon, "🌤️");
    }

    #[test]
    fn forecast_units_and_days() {
        let city = find_by_id("moscow").unwrap();
        let f = to_city_forecast(city, &sample_raw()).unwrap();
        assert_eq!(f.current.temperature, 21.4);
        assert_eq!(f.current.apparent_temperature, 20.1);
        assert_eq!(f.current.wind_speed, 3.5);
        assert_eq!(f.current.humidity, 54);
        assert_eq!(f.current.pressure_mmhg, 760);
        assert_eq!(f.daily.len(), 5);
        assert_eq!(f.daily[0].date, "2026-12-16");
        assert_eq!(f.daily[0].temperature_max, 23.0);
        assert_eq!(f.daily[0].temperature_min, 14.2);
    }

    #[test]
    fn missing_current_is_upstream_error() {
        let raw = OpenMeteoResponse { current: None, daily: sample_raw().daily };
        let err = to_city_weather(find_by_id("moscow").unwrap(), &raw).unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
    }

    #[test]
    fn null_field_is_upstream_error() {
        let mut raw = sample_raw();
        raw.current.as_mut().unwrap().pressure_msl = None;
        let err = to_city_forecast(find_by_id("moscow").unwrap(), &raw).unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
    }

    #[test]
    fn empty_daily_is_upstream_error() {
        let mut raw = sample_raw();
        let d = raw.daily.as_mut().unwrap();
        d.time.clear();
        d.temperature_2m_max.clear();
        d.temperature_2m_min.clear();
        let err = to_city_forecast(find_by_id("moscow").unwrap(), &raw).unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
    }

    #[test]
    fn mismatched_daily_lengths_is_upstream_error() {
        let mut raw = sample_raw();
        raw.daily.as_mut().unwrap().temperature_2m_max.pop();
        let err = to_city_forecast(find_by_id("moscow").unwrap(), &raw).unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
    }

    #[test]
    fn too_few_days_is_upstream_error() {
        let mut raw = sample_raw();
        raw.daily.as_mut().unwrap().time.truncate(2);
        let err = to_city_forecast(find_by_id("moscow").unwrap(), &raw).unwrap_err();
        assert!(matches!(err, AppError::Upstream(_)));
    }
}
